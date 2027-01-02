//! Decides whether a result needs a check. With `domain = 0..=100`, dividing
//! two valid values always gives a valid value, so `a / b` needs none.
//!
//! There are two ways to know this. Typekin calculates it from the ranges of the
//! domain. If the domain calls your own functions, typekin can't look into
//! them. Then the generated code asks the compiler to try every value, if there
//! are at most 256 to try: those of an 8-bit type, or those the rest of the
//! domain admits. If some result is not valid, or if there are more values, the
//! result is checked.

use std::cell::{
    OnceCell,
    RefCell,
};

use proc_macro2::{
    Ident,
    Literal,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use testable::testable;
use typekin_proof::v1::internal::closure::{
    IntOp,
    Operand,
    OverflowPolicy,
    Question,
};

use crate::domain::int::ResolvedDomain;
use crate::domain::int_form::Form;
use crate::machinery::lib::{
    FnAttrs,
    Konst,
    Konsts,
    Output,
};
use crate::machinery::names::generated;
use crate::machinery::values::{
    N,
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
    Width,
    by_width,
};
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericName,
};
use crate::typ::numeric::forward::OptionHelpers;
use crate::typ::numeric::friend_proofs::of_sign;
use crate::typ::numeric::maker::Maker;
use crate::typ::numeric::overlay::{
    Arithmetic,
    RhsKind,
    Slot,
};

/// Whether the result of an operation is always valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Closed {
    /// Nothing shows it, so the result is checked.
    Unknown,
    /// Only the compiler can tell, by trying every value. So the generated code
    /// has both: making the value without a check, and with one.
    Asked(Question),
    /// Yes.
    Proven,
}

impl Closed {
    /// What the generated code asks the compiler.
    pub(crate) fn question(self) -> Option<Question> {
        return match self {
            Self::Asked(question) => Some(question),
            Self::Unknown | Self::Proven => None,
        };
    }
}

/// The answers found so far, so that nothing is calculated twice.
#[derive(Default)]
pub(crate) struct ProofMemo {
    answers: RefCell<Vec<(Question, bool)>>,
    enumerable: OnceCell<bool>,
}

/// How many pairs of ranges a proof may look at. 64 is enough for 8 ranges on
/// each side. A domain with more ranges is simplified first, so a proof may
/// then fail although the result is always valid.
#[testable]
const DEFAULT_WORK: usize = 64;

/// The limit with `max_proof_budget`. 256 is enough for 16 ranges on
/// each side.
#[testable]
const MAX_WORK: usize = 256;

/// The most values that the compiler tries, so that it tries at most 65536
/// pairs.
const MAX_ENUMERATED: u128 = 256;

/// Whether a yes to `asked` is also a yes to `other`. If `a + b` is valid for
/// every `b`, then it is also valid for every valid `b`. The same goes for
/// wrapping arithmetic: it has all the results of checked arithmetic, and more.
/// A no says nothing about `other`.
fn covers(
    asked: Question,
    other: Question,
) -> bool {
    let rhs = asked.rhs == other.rhs
        || (asked.rhs == Operand::Every && other.rhs == Operand::Valid);
    let policy = asked.policy == other.policy
        || (asked.policy == OverflowPolicy::Wrapping
            && other.policy == OverflowPolicy::Checked);
    return asked.op == other.op && rhs && policy;
}

impl Maker {
    /// Whether typekin can calculate proofs for this type: an integer with a
    /// domain, without your own functions, and not under `checked`. Nobody else
    /// may change the stored value, because a proof only holds for valid
    /// values.
    pub(crate) fn proofs_available(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.el, Num::Int(_))
            && cfg.owns_value()
            && cfg.validation.has_validation()
            && cfg.validation.callbacks.is_empty()
            && !cfg.wide.panic_at.fallible();
    }

    /// Whether the type gets the function `proven`, which makes a value without
    /// a check. Saturating types need it too, because their results are always
    /// valid (ADR 0016).
    pub(crate) fn has_proven(&self) -> bool {
        return self.proofs_available()
            || self.enumerable()
            || self.saturation.is_some();
    }

    /// Whether the compiler can try every value: only if your functions are
    /// `const`, and there are at most 256 values to try. Without your own
    /// functions there is no need for it, because typekin calculates the proof.
    fn enumerable(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return *self.proofs.enumerable.get_or_init(|| {
            return matches!(self.el, Num::Int(_))
                && cfg.owns_value()
                && !cfg.validation.callbacks.is_empty()
                && !cfg.wide.panic_at.fallible()
                && cfg.flags.has(NumericFlag::Proven)
                && self.validation_konst()
                && self.enumeration_candidates().is_some();
        });
    }

    /// Whether the compiler can try every value with `rhs` on the right. Any
    /// value of the primitive can only be tried for `u8` and `i8`.
    fn enumerates(
        &self,
        rhs: Operand,
    ) -> bool {
        return self.enumerable()
            && (rhs != Operand::Every
                || matches!(self.el, Num::Int(N::U008 | N::I008)));
    }

    /// The values the compiler tries at each pointer width, which include all
    /// valid ones: those the domain admits without your functions, or else
    /// every value of the primitive. `None` if there are more than 256 at some
    /// width.
    fn enumeration_candidates(&self) -> Option<[Form; Width::COUNT]> {
        let subject = self.repr();
        let validation = &self.ctx.cfg.validation;
        let few = |form: &Form| form.has_at_most(MAX_ENUMERATED);
        let forms = Width::ALL.map(|width| {
            return match validation.set_form(subject, width) {
                Ok(form) if few(&form) => Some(form.into_owned()),
                _ => Some(Form::full(subject, width)).filter(few),
            };
        });
        if forms.iter().any(Option::is_none) {
            return None;
        }
        return Some(forms.map(|it| it.expect("every width has candidates")));
    }

    /// The private functions that ask the compiler: `closed`, and for each of
    /// `or_panic`, `result_or_panic` and `make` a variant that checks the value
    /// only if the answer is no. Written only if some operation uses them.
    pub(crate) fn make_asked(
        &self,
        helpers: &OptionHelpers,
    ) -> TokenStream {
        let operators = OPS.iter().any(|operator| {
            return self.ctx.cfg.slots.of(operator.op).iter().any(|slot| {
                let closed = self.slot_plan(operator, slot).proofs.regular;
                return closed.question().is_some();
            });
        });
        let or_panic = self.ctx.names.get(NumericName::OrPanic);
        let variants = [
            operators.then(|| {
                let konst = self.ctx.cfg.helper_konst();
                return self.make_unless_closed(&or_panic, konst, false);
            }),
            helpers.asked_result.then(|| {
                let name = format_ident!("result_or_panic");
                let konst = helpers.result.unwrap_or(false);
                return self.make_unless_closed(&name, konst, false);
            }),
            helpers.asked_make.then(|| {
                let name = format_ident!("make");
                let konst = helpers.make.unwrap_or(false);
                return self.make_unless_closed(&name, konst, true);
            }),
        ];
        if variants.iter().all(Option::is_none) {
            return TokenStream::new();
        }
        let closed = self.make_closed();
        return quote! { #closed #(#variants)* };
    }

    /// The variant of the private function `name` that checks the value only if
    /// the compiler can't show that it is always valid. `optional` says that
    /// it returns an `Option`. Otherwise it panics if the value is not valid.
    fn make_unless_closed(
        &self,
        name: &Ident,
        konst: bool,
        optional: bool,
    ) -> TokenStream {
        let el = &self.el;
        let items = &self.ctx.items;
        let proven = self.ctx.names.get(NumericName::ProvenFn);
        let variant = unless_closed(name);
        let question = generated("__QUESTION");
        let (output, value, panics) = match optional {
            true => (
                quote! { ::core::option::Option<Self> },
                quote! { ::core::option::Option::Some(#items::#proven(value)) },
                self.storage.write_panics(),
            ),
            false => (quote! { Self }, quote! { #items::#proven(value) }, true),
        };
        let konst = Konst::konst(konst);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(panics, Output::Value);
        return quote! {
            #must_use
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #variant<
                const #question: ::core::primitive::u32,
            >(value: #el) -> #output {
                if #items::closed::<#question>() {
                    return #value;
                }
                return #items::#name(value);
            }
        };
    }

    /// `closed`: the compiler's answer to a question, and the values it tries.
    ///
    /// Both are constants inside of generic functions. So the compiler
    /// calculates them only for the operations that a program uses. It would
    /// calculate an ordinary constant always.
    fn make_closed(&self) -> TokenStream {
        let el = &self.el;
        let items = &self.ctx.items;
        let closure = quote! { ::typekin::proof::internal::closure };
        let question = generated("__QUESTION");
        let used = generated("__USED");
        let of_sign = of_sign(self.repr().is_signed());
        let validation = self.validate_call(&quote! { value });
        let candidates = self
            .enumeration_candidates()
            .expect("`enumerable` found the candidates");
        let candidates = by_width(candidates.map(|it| it.borrowed()));
        let candidates = candidates.into_iter().map(|(cfg, pieces)| {
            return quote! {
                #cfg
                let candidates = empty.with_pieces(#pieces);
            };
        });
        return quote! {
            #[inline(always)]
            pub(self) const fn closed<
                const #question: ::core::primitive::u32,
            >() -> ::core::primitive::bool {
                return const {
                    #closure::closed(
                        &#items::valid_values::<true>(),
                        #closure::Question::of_code(#question),
                    )
                };
            }

            pub(self) const fn valid_values<
                const #used: ::core::primitive::bool,
            >() -> #closure::Values {
                return const {
                    let empty = #closure::Values::#of_sign(#el::BITS);
                    #(#candidates)*
                    let mut valid = empty;
                    let mut index = 0;
                    while index < candidates.len() {
                        let raw = candidates.get(index);
                        let value = raw as #el;
                        if #validation {
                            valid.insert(raw);
                        }
                        index += 1;
                    }
                    valid
                };
            }
        };
    }

    /// Whether `next` always gives a valid value, unless it overflows. That is
    /// so if the domain is a single range up to the largest value of the
    /// primitive, such as `1..`.
    pub(crate) fn next_proven(&self) -> bool {
        return self.proofs_available()
            && self.ctx.cfg.validation.successor_closed();
    }

    /// Whether the result of `op` is always valid. `without = proven` turns
    /// this off.
    pub(crate) fn proven(
        &self,
        op: IntOp,
        rhs: Operand,
        policy: OverflowPolicy,
    ) -> Closed {
        let question = Question { op, rhs, policy };
        if self.enumerates(rhs) {
            return Closed::Asked(question);
        }
        let proven = self.ctx.cfg.flags.has(NumericFlag::Proven)
            && self.proofs_available()
            && self.answer(question);
        return match proven {
            true => Closed::Proven,
            false => Closed::Unknown,
        };
    }

    /// The answer to `question`, calculated only once. `false` if there is no
    /// integer domain.
    fn answer(
        &self,
        question: Question,
    ) -> bool {
        let known =
            self.proofs
                .answers
                .borrow()
                .iter()
                .find_map(|(asked, closed)| {
                    let answers = *asked == question
                        || (*closed && covers(*asked, question));
                    return answers.then_some(*closed);
                });
        if let Some(closed) = known {
            return closed;
        }
        let Some(domain) = self.ctx.cfg.validation.resolved()
        else {
            return false;
        };
        let Question { op, rhs, policy } = question;
        let closed = domain.closed(op, rhs, policy, self.proof_work());
        self.proofs.answers.borrow_mut().push((question, closed));
        return closed;
    }

    /// How many pairs of ranges a proof may look at.
    fn proof_work(&self) -> usize {
        return match self.ctx.cfg.flags.has(NumericFlag::MaxProofBudget) {
            true => MAX_WORK,
            false => DEFAULT_WORK,
        };
    }

    /// Whether `holds` is true for the domain, such as that no sum overflows.
    /// Always `false` if proofs are off or can't be used. Your own functions
    /// don't matter here: they only make the domain smaller.
    pub(crate) fn obligation(
        &self,
        holds: impl FnOnce(&ResolvedDomain, usize) -> bool,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.el, Num::Int(_))
            && cfg.owns_value()
            && !cfg.wide.panic_at.fallible()
            && cfg.flags.has(NumericFlag::Proven)
            && cfg
                .validation
                .resolved()
                .is_some_and(|it| holds(it, self.proof_work()));
    }

    /// What can be on the right of `operator`: only valid values if it is the
    /// same type, but any value for a friend or a primitive.
    pub(crate) fn slot_rhs(
        operator: &OpSpec,
        slot: &Slot,
    ) -> Operand {
        return match (operator.kind, &slot.rhs) {
            (OpKind::Unary, _) => Operand::Unary,
            (OpKind::Shift, _) => Operand::ShiftAmount,
            (_, RhsKind::Same) => Operand::Valid,
            _ => Operand::Every,
        };
    }

    /// Whether the result of `operator` is always valid. Not if your own
    /// `produce` function takes the result, because then no value of the type
    /// is made.
    pub(crate) fn slot_proven(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> Closed {
        if !slot.produce.is_self() {
            return Closed::Unknown;
        }
        if slot.arithmetic == Arithmetic::Saturating {
            return match self.saturation.is_some() {
                true => Closed::Proven,
                false => Closed::Unknown,
            };
        }
        let policy = overflow_policy(slot.arithmetic);
        return self.proof_under(operator, slot, policy);
    }

    /// The same for the checked variant, such as `checked_add`. There an
    /// overflow gives `None`, so only the results that fit have to be valid.
    pub(crate) fn checked_slot_proven(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> Closed {
        if !slot.produce.is_self() {
            return Closed::Unknown;
        }
        let policy = match slot.arithmetic {
            Arithmetic::Primitive
            | Arithmetic::Checked
            | Arithmetic::Saturating => OverflowPolicy::Checked,
            Arithmetic::PrimitiveWrapping => OverflowPolicy::Wrapping,
        };
        return self.proof_under(operator, slot, policy);
    }

    /// Whether the result is always valid with this overflow behavior. For two
    /// values of the type, typekin first calculates it for any value on the
    /// right, because that answer can be used for friends too. `-x` is also valid if the domain is
    /// symmetric, such as `-5..=5`.
    fn proof_under(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        policy: OverflowPolicy,
    ) -> Closed {
        let (op, policy, rhs) = op_closure(operator, policy);
        let cfg = &self.ctx.cfg;
        return match operator.kind {
            OpKind::Unary => {
                let symmetric = operator.op == Op::Neg
                    && cfg.validation.has_validation()
                    && cfg.owns_value()
                    && cfg.validation.neg_closed();
                match symmetric {
                    true => Closed::Proven,
                    false => self.proven(op, rhs, policy),
                }
            }
            OpKind::Shift => self.proven(op, rhs, policy),
            OpKind::Arith | OpKind::Bitwise => {
                let same = slot.rhs == RhsKind::Same;
                // The compiler tries only the values that the operator gets.
                if same && self.enumerable() {
                    return self.proven(op, Operand::Valid, policy);
                }
                match self.proven(op, Operand::Every, policy) {
                    Closed::Unknown if same => {
                        self.proven(op, Operand::Valid, policy)
                    }
                    answer => answer,
                }
            }
        };
    }

    /// The doc line for a method whose result is always valid.
    pub(crate) fn proof_doc(
        &self,
        proven: bool,
    ) -> TokenStream {
        if !proven {
            return TokenStream::new();
        }
        let doc = " Cannot fail validation: every result lies in the type's \
                   domain.";
        return quote! { #[doc = #doc] };
    }

    /// The same for an operator.
    pub(crate) fn slot_proof_doc(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> TokenStream {
        let closed = self.slot_plan(operator, slot).proofs.regular;
        return self.proof_doc(closed == Closed::Proven);
    }
}

/// The name of the variant of a private function that checks the value only if
/// the compiler can't show that it is always valid.
pub(crate) fn unless_closed(name: &Ident) -> Ident {
    return format_ident!("{}_unless_closed", name);
}

/// The question as the parameter of these functions. It has one byte each for
/// the policy, the right-hand side and the operation.
pub(crate) fn question_code(question: Question) -> Literal {
    return format!("{:#08x}", question.code())
        .parse()
        .expect("a hexadecimal number is a literal");
}

/// What an overflow means for a proof. A plain `+` panics in debug builds but
/// wraps in release builds. So its wrapped result must be valid too (ADR 0009).
fn overflow_policy(arithmetic: Arithmetic) -> OverflowPolicy {
    return match arithmetic {
        Arithmetic::Checked | Arithmetic::Saturating => OverflowPolicy::Checked,
        Arithmetic::Primitive | Arithmetic::PrimitiveWrapping => {
            OverflowPolicy::Wrapping
        }
    };
}

/// The question to ask about `operator`. Bit operators can't overflow, so they always count as wrapping.
#[testable]
fn op_closure(
    operator: &OpSpec,
    arithmetic: OverflowPolicy,
) -> (IntOp, OverflowPolicy, Operand) {
    let policy = match operator.family == Konsts::Bit {
        true => OverflowPolicy::Wrapping,
        false => arithmetic,
    };
    let rhs = match operator.kind {
        OpKind::Arith | OpKind::Bitwise => Operand::Valid,
        OpKind::Shift => Operand::ShiftAmount,
        OpKind::Unary => Operand::Unary,
    };
    return (operator.closure, policy, rhs);
}
