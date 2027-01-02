//! Writes the calculation behind an operator or method: what `a + b` does with
//! the two raw numbers, whether that can fail, and whether it can panic.
//!
//! Making a value of the type from the result, and checking that it is valid,
//! happens elsewhere (`Maker::constructed`).

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use testable::testable;
use typekin_proof::v1::internal::closure::{
    Operand,
    Question,
};

use crate::domain::int_form::Opaque;
use crate::machinery::forward::{
    CoreFwd,
    Panics,
    Ret,
};
use crate::machinery::lib::{
    Failure,
    Konsts,
    Named as _,
    fail_on_none,
    panic_with,
};
use crate::machinery::values::{
    Int,
    Num,
    Op,
    OpKind,
    OpSpec,
    Width,
};
use crate::typ::numeric::cfg::{
    PanicAt,
    Translation,
};
use crate::typ::numeric::flags::NumericFlag;
use crate::typ::numeric::forward::Site;
use crate::typ::numeric::maker::Maker;
use crate::typ::numeric::overlay::{
    Arithmetic,
    OverlayKind,
    Slot,
};
use crate::typ::numeric::proof::Closed;

/// What to calculate.
#[derive(Clone, Copy)]
pub(crate) enum OpRef<'a> {
    /// An operator such as `+`, for one right-hand side.
    Operator { spec: &'a OpSpec, slot: &'a Slot },
    /// A method of the primitive, such as `count_ones`.
    Forward { row: &'a CoreFwd, flag: NumericFlag },
    /// The checked variant of an operator, such as `checked_add`. It gives an
    /// `Option`, which is `None` instead of a panic.
    Checked { spec: &'a OpSpec, slot: &'a Slot },
    /// The checked variant of a method of the primitive. It gives an `Option`,
    /// which is `None` instead of a panic.
    CheckedForward { row: &'a CoreFwd, flag: NumericFlag },
    /// The sum or product of floats. `items` is an iterator of raw values. It
    /// starts with the first item, like the standard library does. Without
    /// items the result is `0.0` or `1.0`, while the standard library's empty
    /// sum is `-0.0`.
    Fold {
        spec: &'a OpSpec,
        items: &'a TokenStream,
    },
    /// One step of that sum or product, for types under `checked`, where every
    /// step is checked. `item` and the result so far are values of the type
    /// here, not raw ones.
    FoldStep {
        spec: &'a OpSpec,
        item: &'a TokenStream,
    },
    /// The method of the standard library's `Step` with this name.
    Step(&'a Ident),
    /// `Step::forward` or `Step::backward`. If the number gets too large, it
    /// does what `+` of the type does: it panics, wraps around, or stops at the
    /// end.
    StepOrPanic { direction: &'a Ident, forward: bool },
    /// `next`, or `saturating_next` and `checked_next` if `saturating` is set.
    /// All of them add 1.
    Next { saturating: bool },
}

/// Where the code of an operator or method is (ADR 0038).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Placement {
    /// In the type's own impls.
    Inline,
    /// In the facet module. The type uses the shared code as it is.
    FacetDefault,
    /// The type uses the facet module's trait, but with its own code. For
    /// example because a proof shows that a check can be skipped.
    FacetOverride,
}

/// Which checks can be skipped for one operator and one right-hand side,
/// because a proof shows that they never fail.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SlotProofs {
    /// Whether the result of the operator is always valid.
    pub(crate) regular: Closed,
    /// Whether the result of the checked variant is always valid. That is
    /// easier to prove, because an overflow gives `None` there.
    checked: Closed,
    /// The calculation never overflows. So `sequential` needs no overflow
    /// check, and `int` can use `unchecked_add`.
    check_free: bool,
}

/// Everything that is decided about one operator and one right-hand side. It is
/// decided once and then used everywhere, so the operator and its variants
/// can't disagree.
#[derive(Clone, Copy)]
pub(crate) struct SlotPlan {
    pub(crate) proofs: SlotProofs,
    pub(crate) placement: Placement,
}

/// The plans made so far. The address of a slot is its key.
pub(crate) type PlanMemo = std::cell::RefCell<Vec<(*const Slot, SlotPlan)>>;

impl Maker {
    /// The plan for `slot`, which is one right-hand side of `operator`.
    pub(crate) fn slot_plan(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> SlotPlan {
        let key: *const Slot = slot;
        let known = self.plans.borrow().iter().find(|it| it.0 == key).copied();
        if let Some((_, plan)) = known {
            return plan;
        }
        let plan = self.plan_slot(operator, slot);
        self.plans.borrow_mut().push((key, plan));
        return plan;
    }

    /// Where `next` and its variants are. They stay on the type itself if they
    /// are `const` there but can't be in the facet module.
    pub(crate) fn counter_placement(
        &self,
        site: Site,
    ) -> Placement {
        let cfg = &self.ctx.cfg;
        if !cfg.facet_counter()
            || (site == Site::Inherent
                && !cfg.konst_for(&[Konsts::Facet])
                && cfg.konst_for(&[Konsts::Value]))
        {
            return Placement::Inline;
        }
        if cfg.validation.has_validation() && self.next_proven() {
            return Placement::FacetOverride;
        }
        return Placement::FacetDefault;
    }

    /// Makes the plan for `slot_plan`.
    fn plan_slot(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> SlotPlan {
        let proofs = SlotProofs {
            regular: self.slot_proven(operator, slot),
            checked: self.checked_slot_proven(operator, slot),
            check_free: self.has_check_free(operator, slot),
        };
        // The type uses its own code if it may skip a check. That includes
        // saturation, whose results are always valid. If the facet module
        // checked them again, the compiler would not always remove that check.
        // The type also uses its own code to return a named error, because
        // going through the facet module's `Option` is slower
        // (`asm_case_error`).
        let named_error =
            self.ctx.error.is_some() && self.ctx.cfg.wide.panic_at.fallible();
        let special = proofs.regular != Closed::Unknown
            || proofs.checked != Closed::Unknown
            || proofs.check_free
            || named_error;
        let placement = match (self.facet_operators(), special) {
            (false, _) => Placement::Inline,
            (true, true) => Placement::FacetOverride,
            (true, false) => Placement::FacetDefault,
        };
        return SlotPlan { proofs, placement };
    }
}

/// A calculation with raw numbers.
pub(crate) struct Body {
    /// The code. It uses the variables that `OpRef` names, normally `lhs` and
    /// `rhs`. For an operator that returns a `Result`, it gives an `Option`,
    /// which is `None` if there is no result.
    pub(crate) tokens: TokenStream,
    /// Whether it can fail: the result may not be valid, or there may be none.
    pub(crate) fails: bool,
    /// What the generated code asks the compiler, to find out whether the
    /// result is always valid after all.
    pub(crate) asked: Option<Question>,
    /// Whether the calculation itself can panic, such as by an overflow or a
    /// division by zero.
    pub(crate) panics: bool,
}

impl Maker {
    /// Writes the calculation `row`.
    ///
    /// Without `checked`, an operator can only fail because its result is not
    /// valid. A proof can rule that out. So can your own `produce` function,
    /// because then no value of the type is made. Under `checked`, every
    /// operator returns a `Result`, so all of them count as able to fail.
    /// Saturating operators are the exception (`saturated`).
    pub(crate) fn compute(
        &self,
        row: OpRef,
    ) -> Body {
        let validated = self.ctx.cfg.validation.has_validation();
        let level = self.ctx.cfg.wide.panic_at;
        let el = &self.el;
        return match row {
            OpRef::Operator { spec, slot } => {
                if slot.arithmetic == Arithmetic::Saturating {
                    return self.saturated(spec, Self::slot_rhs(spec, slot));
                }
                let proofs = self.slot_plan(spec, slot).proofs;
                let validates = validated && slot.produce.is_self();
                let (tokens, panics) = self.operator(
                    spec,
                    slot.arithmetic,
                    level,
                    proofs.check_free,
                );
                Body {
                    tokens,
                    fails: level.fallible()
                        || (validates && proofs.regular != Closed::Proven),
                    asked: proofs.regular.question(),
                    panics,
                }
            }
            OpRef::Forward { row, flag } => Body {
                tokens: self.core_fwd_call(row, flag),
                fails: self.forward_fails(row, level),
                asked: self.core_fwd_closed(row).question(),
                panics: row.panics != Panics::Never,
            },
            OpRef::Checked { spec, slot } => {
                let closed = self.slot_plan(spec, slot).proofs.checked;
                let validates = validated && slot.produce.is_self();
                let (tokens, _) = self.operator(
                    spec,
                    slot.arithmetic,
                    PanicAt::Nothing,
                    false,
                );
                Body {
                    tokens,
                    fails: validates && closed != Closed::Proven,
                    asked: closed.question(),
                    panics: false,
                }
            }
            OpRef::CheckedForward { row, flag } => {
                let closed = self.core_fwd_closed(row);
                Body {
                    tokens: self.checked_forward_call(row, flag),
                    fails: validated && closed != Closed::Proven,
                    asked: closed.question(),
                    panics: false,
                }
            }
            OpRef::Fold { spec, items } => {
                let symbol = spec.token();
                let empty = fold_of_nothing(spec);
                Body {
                    tokens: quote! {
                        {
                            let mut items = #items;
                            match items.next() {
                                ::core::option::Option::Some(first) => items
                                    .fold(first, |folded, it| folded #symbol it),
                                ::core::option::Option::None => #empty,
                            }
                        }
                    },
                    fails: level.fallible() || validated,
                    asked: None,
                    panics: false,
                }
            }
            OpRef::FoldStep { spec, item } => {
                // `Self` is not the target where a fold takes steps.
                let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
                let symbol = spec.token();
                Body {
                    tokens: quote! {
                        #raw_fn(folded) #symbol #raw_fn(#item)
                    },
                    fails: level.fallible() || validated,
                    asked: None,
                    panics: false,
                }
            }
            OpRef::Step(method) => {
                let start = self.storage.extract(quote! { start.0 });
                Body {
                    tokens: quote! {
                        <#el as ::core::iter::Step>::#method(#start, count)
                    },
                    fails: validated,
                    asked: None,
                    panics: false,
                }
            }
            OpRef::StepOrPanic { direction, forward } => {
                let (tokens, panics) = self.step_or_panic(direction, forward);
                Body {
                    tokens,
                    fails: validated && self.saturation.is_none(),
                    asked: None,
                    panics,
                }
            }
            OpRef::Next { saturating } => {
                let spec = Op::Add.spec();
                let proven = self.next_proven();
                let reports = saturating || level.fallible();
                let tokens = match reports {
                    true => checked(spec),
                    false => self.panicking(Arithmetic::Checked, spec, false),
                };
                Body {
                    tokens,
                    fails: (level.fallible() && !saturating)
                        || (validated && !proven),
                    asked: None,
                    panics: !reports,
                }
            }
        };
    }

    /// Whether a finished operator or method can panic: in the calculation
    /// (`computes`), because of an invalid result, or while storing the value.
    pub(crate) fn form_panics(
        &self,
        computes: bool,
        fails: bool,
        translation: Translation,
    ) -> bool {
        let writes = match (translation, fails) {
            (Translation::Unwrap, _) => return true,
            (Translation::Pass, true) => self.rejecting_write_panics(),
            (Translation::Pass, false) => self.storage.write_panics(),
        };
        return computes || writes;
    }

    /// Whether a method of the primitive can fail: its result may not be valid,
    /// or it would panic and `checked` doesn't allow that.
    fn forward_fails(
        &self,
        row: &CoreFwd,
        level: PanicAt,
    ) -> bool {
        let invalid = match row.ret {
            Ret::Raw(_) => false,
            Ret::Wrap | Ret::Opt | Ret::Pair(..) => {
                self.ctx.cfg.validation.has_validation()
                    && self.core_fwd_closed(row) != Closed::Proven
            }
        };
        return invalid || (level.fallible() && row.panics != Panics::Never);
    }

    /// The code of an operator, and whether it can panic. Bit operators and
    /// floats never fail, so for them it is always just the operator of the
    /// primitive.
    fn operator(
        &self,
        spec: &OpSpec,
        arithmetic: Arithmetic,
        level: PanicAt,
        check_free: bool,
    ) -> (TokenStream, bool) {
        let plain =
            spec.family == Konsts::Bit || matches!(self.el, Num::Float(_));
        if plain {
            let value = raw_operator(spec);
            return match level.fallible() {
                true => (some(value), false),
                false => (value, false),
            };
        }
        return match level.fallible() {
            false => (
                self.panicking(arithmetic, spec, check_free),
                arithmetic_panics(arithmetic, spec),
            ),
            true => (reported(arithmetic, spec), false),
        };
    }

    /// A saturating operator (ADR 0016). The result is limited to the domain,
    /// so it is always valid, also under `checked`. Only a division can still
    /// fail, if the divisor can be zero.
    fn saturated(
        &self,
        spec: &OpSpec,
        rhs: Operand,
    ) -> Body {
        let value =
            self.clamped_to_domain(computed(Arithmetic::Saturating, spec));
        let zero = Int::NonNegative(0);
        let zero_free = rhs == Operand::Valid
            && self.ctx.cfg.owns_value()
            && self.saturation.is_some_and(|hulls| {
                return hulls.iter().all(|&(lo, hi)| zero < lo || hi < zero);
            });
        if spec.op != Op::Div || zero_free {
            return Body {
                tokens: value,
                fails: false,
                asked: None,
                panics: false,
            };
        }
        if self.ctx.cfg.wide.panic_at.fallible() {
            return Body {
                tokens: none_if(&quote! { rhs == 0 }, &some(value)),
                fails: true,
                asked: None,
                panics: false,
            };
        }
        return Body {
            tokens: value,
            fails: false,
            asked: None,
            panics: true,
        };
    }

    /// The range that saturating operators limit their results to, at each
    /// pointer width. `None` if there are no such operators, or no domain. The
    /// domain must be a single range, otherwise this stops the build.
    pub(crate) fn plan_saturation(
        &self
    ) -> syn::Result<Option<[(Int, Int); Width::COUNT]>> {
        let validation = &self.ctx.cfg.validation;
        if !self.ctx.cfg.slots.uses(Arithmetic::Saturating)
            || !validation.has_validation()
        {
            return Ok(None);
        }
        let cause = match validation.callbacks.is_empty() {
            true => match self.interval_hulls() {
                Ok(hulls) => return Ok(Some(hulls)),
                Err(cause) => cause,
            },
            false => Opaque::callbacks(&validation.callbacks).cause(),
        };
        return validation.fail_at(format!(
            "`{}` clamps into the domain, but {cause}",
            OverlayKind::Saturating.name(),
        ));
    }

    /// An operator for a type without `checked`: it gives the result directly
    /// and panics on failure. `sequential` checks for an overflow itself, so it
    /// also panics in release builds. With `check_free`, no check is needed.
    fn panicking(
        &self,
        arithmetic: Arithmetic,
        spec: &OpSpec,
        check_free: bool,
    ) -> TokenStream {
        if check_free {
            return self.unchecked_operator(spec).unwrap_or_else(|| {
                computed(Arithmetic::PrimitiveWrapping, spec)
            });
        }
        if arithmetic != Arithmetic::Checked {
            return computed(arithmetic, spec);
        }
        let overflow = self.message(Failure::Overflow);
        if !is_division(spec) {
            return fail_on_none(checked(spec), &overflow);
        }
        let checked = checked(spec);
        let zero = panic_with(&self.message(Failure::DivisionByZero));
        let overflow = panic_with(&overflow);
        return quote! {
            match #checked {
                ::core::option::Option::Some(value) => value,
                ::core::option::Option::None if rhs == 0 => {
                    #zero
                }
                ::core::option::Option::None => {
                    #overflow
                }
            }
        };
    }

    /// Whether a proof shows that the calculation never overflows, and the code
    /// gets better by that. `sequential` can leave out its own check. `int` has
    /// no own check, so it only helps if `unsafe` code is allowed.
    fn has_check_free(
        &self,
        spec: &OpSpec,
        slot: &Slot,
    ) -> bool {
        return match slot.arithmetic {
            Arithmetic::Checked if spec.op == Op::Neg => {
                matches!(self.el, Num::Int(it) if it.is_signed())
                    && self.obligation(|it, _| it.excludes_in(|ty| ty.min))
            }
            Arithmetic::Checked => self.fits(spec, Self::slot_rhs(spec, slot)),
            Arithmetic::Primitive => {
                self.ctx.cfg.generates_unsafe(self.el)
                    && self.fits(spec, Self::slot_rhs(spec, slot))
            }
            Arithmetic::PrimitiveWrapping | Arithmetic::Saturating => false,
        };
    }

    /// Whether a proof shows that `+`, `-` or `*` never overflows for valid
    /// values (ADR 0005 E13).
    fn fits(
        &self,
        spec: &OpSpec,
        rhs: Operand,
    ) -> bool {
        return matches!(spec.op, Op::Add | Op::Sub | Op::Mul)
            && self.obligation(|it, work| it.fits(spec.closure, rhs, work));
    }

    /// `unchecked_add`, `unchecked_sub` or `unchecked_mul`, for an operator
    /// that is proven not to overflow (U3). Debug builds still check it. `None`
    /// if `unsafe` code is not allowed, or if someone else could change the
    /// stored value, because the proof only covers valid values.
    fn unchecked_operator(
        &self,
        spec: &OpSpec,
    ) -> Option<TokenStream> {
        let cfg = &self.ctx.cfg;
        if !matches!(spec.op, Op::Add | Op::Sub | Op::Mul)
            || !cfg.generates_unsafe(self.el)
            || !cfg.owns_value()
        {
            return None;
        }
        let checked = checked(spec);
        let unchecked = format_ident!("unchecked_{}", spec.method);
        let call = crate::machinery::lib::unsafe_block(
            self.target.ident.span(),
            quote! { lhs.#unchecked(rhs) },
        );
        return Some(quote! {
            {
                ::core::debug_assert!(
                    #checked.is_some(),
                    "typekin proof violated"
                );
                // SAFETY: a proof (ADR 0005 E13) shows the result fits.
                #call
            }
        });
    }

    /// The code of `StepOrPanic`, and whether it can panic.
    fn step_or_panic(
        &self,
        direction: &Ident,
        forward: bool,
    ) -> (TokenStream, bool) {
        let el = &self.el;
        let start = self.storage.extract(quote! { start.0 });
        let step = quote! { <#el as ::core::iter::Step> };
        let checked = format_ident!("{}_checked", direction);
        return match self.ctx.cfg.overlay.arithmetic() {
            Arithmetic::PrimitiveWrapping => {
                let overflowing = format_ident!("{}_overflowing", direction);
                (quote! { #step::#overflowing(#start, count).0 }, false)
            }
            Arithmetic::Saturating => {
                let end = match forward {
                    true => quote! { #el::MAX },
                    false => quote! { #el::MIN },
                };
                let tokens = self.clamped_to_domain(quote! {
                    match #step::#checked(#start, count) {
                        ::core::option::Option::Some(value) => value,
                        ::core::option::Option::None => #end,
                    }
                });
                (tokens, false)
            }
            Arithmetic::Primitive => {
                (quote! { #step::#direction(#start, count) }, true)
            }
            Arithmetic::Checked => {
                let tokens = fail_on_none(
                    quote! { #step::#checked(#start, count) },
                    &self.message(Failure::Overflow),
                );
                (tokens, true)
            }
        };
    }

    /// The code of `CheckedForward`. It tests for the input that would panic,
    /// such as a divisor of zero, and gives `None` then.
    fn checked_forward_call(
        &self,
        row: &CoreFwd,
        flag: NumericFlag,
    ) -> TokenStream {
        let value = some(self.core_fwd_call(row, flag));
        let test = match row.panics {
            Panics::Never => return value,
            Panics::RhsZero => {
                let raw_fn = &self.ctx.raw_fn;
                quote! { #raw_fn(rhs) == 0 }
            }
            Panics::AmountPastBits => {
                let el = &self.el;
                quote! { n >= #el::BITS }
            }
            Panics::Unchecked => {
                unreachable!("an unchecked panic has no generated form")
            }
        };
        return none_if(&test, &value);
    }
}

/// The sum or product of no items.
pub(crate) fn fold_of_nothing(spec: &OpSpec) -> TokenStream {
    return match spec.op {
        Op::Add => quote! { 0.0 },
        Op::Mul => quote! { 1.0 },
        _ => unreachable!("only `+` and `*` fold"),
    };
}

/// `Some(value)`.
fn some(value: TokenStream) -> TokenStream {
    return quote! { ::core::option::Option::Some(#value) };
}

/// An operator for a type under `checked`: an `Option` that is `None` instead
/// of a panic. If the type wraps around, only a division by zero can fail.
fn reported(
    arithmetic: Arithmetic,
    spec: &OpSpec,
) -> TokenStream {
    if arithmetic != Arithmetic::PrimitiveWrapping {
        return checked(spec);
    }
    let value = some(computed(arithmetic, spec));
    return match is_division(spec) {
        true => none_if(&quote! { rhs == 0 }, &value),
        false => value,
    };
}

/// `None` if `test` is true, otherwise `value`.
fn none_if(
    test: &TokenStream,
    value: &TokenStream,
) -> TokenStream {
    return quote! {
        if #test {
            ::core::option::Option::None
        }
        else {
            #value
        }
    };
}

/// Whether this is `/` or `%`.
#[testable]
fn is_division(spec: &OpSpec) -> bool {
    return matches!(spec.op, Op::Div | Op::Rem);
}

/// Calls a method of the primitive on the raw values, such as `wrapping_add`
/// for the prefix `wrapping`.
fn method_call(
    prefix: &str,
    spec: &OpSpec,
) -> TokenStream {
    let method = format_ident!("{}_{}", prefix, spec.method);
    return match spec.kind {
        OpKind::Unary => quote! { lhs.#method() },
        OpKind::Arith | OpKind::Bitwise | OpKind::Shift => {
            quote! { lhs.#method(rhs) }
        }
    };
}

/// The operator of the primitive, on the raw values.
#[testable]
fn raw_operator(spec: &OpSpec) -> TokenStream {
    let symbol = spec.token();
    return match spec.kind == OpKind::Unary {
        true => quote! { #symbol lhs },
        false => quote! { lhs #symbol rhs },
    };
}

/// The operator with the given arithmetic, without any check by typekin. For
/// `sequential` that is just the operator, because its check is added by
/// `panicking`.
#[testable]
fn computed(
    arithmetic: Arithmetic,
    spec: &OpSpec,
) -> TokenStream {
    return match arithmetic {
        Arithmetic::Primitive | Arithmetic::Checked => raw_operator(spec),
        Arithmetic::PrimitiveWrapping => method_call("wrapping", spec),
        Arithmetic::Saturating => method_call("saturating", spec),
    };
}

/// Whether an operator can panic with this arithmetic. Not for floats and bit
/// operators, which never do.
pub(crate) fn arithmetic_panics(
    arithmetic: Arithmetic,
    spec: &OpSpec,
) -> bool {
    return match arithmetic {
        Arithmetic::Primitive | Arithmetic::Checked => true,
        Arithmetic::PrimitiveWrapping | Arithmetic::Saturating => {
            is_division(spec)
        }
    };
}

/// `checked_add` and so on, on the raw values.
#[testable]
fn checked(spec: &OpSpec) -> TokenStream {
    return method_call("checked", spec);
}
