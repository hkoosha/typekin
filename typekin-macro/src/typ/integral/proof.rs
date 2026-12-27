//! Decides whether a result needs a check. With `domain = 0..=100`, dividing
//! two valid values always gives a valid value, so `a / b` needs none.
//!
//! There are two ways to know this. Typekin calculates it from the ranges of
//! the domain. If the domain calls your own functions, typekin can't look into
//! them. Then the compiler can try every value instead, but only for what you
//! list in `prove = [...]`, and only if there are at most 256 values to try:
//! those of an 8-bit type, or those the rest of the domain admits.

use std::cell::{
    Ref,
    RefCell,
};

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens,
    format_ident,
};
use syn::Path;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use typekin_proof::internal::closure::{
    IntOp,
    Operand,
    OverflowPolicy,
};

use crate::domain::closure::Closure;
use crate::domain::int::ResolvedDomain;
use crate::domain::within::Form;
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::friend_proofs::per_width_const;
use crate::typ::integral::maker::Maker;
use crate::typ::integral::overlay::{
    Arithmetic,
    RhsKind,
    Slot,
};
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::forward::{
    CoreFwd,
    Structural,
};
use crate::zmachinery::friend::{
    Capability,
    Friend,
};
use crate::zmachinery::lib::{
    Konsts,
    Named as _,
    ValidationCfg,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::MkErr;
use crate::zmachinery::values::{
    FnName,
    N,
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
    Width,
};

/// The answers found so far, so that nothing is calculated twice.
#[derive(Default)]
pub(crate) struct ProofMemo(RefCell<Vec<(Question, Closure)>>);

/// How many pairs of ranges a proof may look at. 64 is enough for 8 ranges on
/// each side. A domain with more ranges is simplified first, so a proof may
/// then fail although the result is always valid.
pub(crate) const DEFAULT_WORK: usize = 64;

/// The limit with `max_proof_budget` or `prove`. 256 is enough for 16 ranges on
/// each side.
pub(crate) const MAX_WORK: usize = 256;

/// The most values that enumeration tries, so that it tries at most 65536
/// pairs.
const MAX_ENUMERATED: u128 = 256;

/// An entry of `prove` that the compiler checks by trying every value.
pub(crate) struct Enumeration {
    question: Question,
    /// How error messages name the operation, such as `Even + Even`.
    expression: String,
    /// The text before, between and after the two values in an error message,
    /// such as `midpoint(1, 3)`.
    shape: [String; 3],
}

/// Is the result of `op` always valid, with `rhs` on the right?
#[derive(Clone, Copy, Eq, PartialEq)]
struct Question {
    op: IntOp,
    rhs: Operand,
    policy: OverflowPolicy,
}

impl Question {
    /// Whether a yes to this question is also a yes to `other`. If `a + b` is
    /// valid for every `b`, then it is also valid for every valid `b`. The same
    /// goes for wrapping arithmetic: it has all the results of checked
    /// arithmetic, and more. A no says nothing about `other`.
    fn covers(
        self,
        other: Self,
    ) -> bool {
        let rhs = self.rhs == other.rhs
            || (self.rhs == Operand::Every && other.rhs == Operand::Valid);
        let policy = self.policy == other.policy
            || (self.policy == OverflowPolicy::Wrapping
                && other.policy == OverflowPolicy::Checked);
        return self.op == other.op && rhs && policy;
    }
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
        return self.closure_proofs() || self.saturation.is_some();
    }

    /// Whether there can be a proof at all, by typekin or by the compiler.
    pub(crate) fn closure_proofs(&self) -> bool {
        return self.proofs_available() || !self.enumerations.is_empty();
    }

    /// Whether the compiler can try every value: only if your functions are
    /// `const`, and there are at most 256 values to try. Without your own
    /// functions there is no need for it, because typekin calculates the proof.
    pub(crate) fn enumerable(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.el, Num::Int(_))
            && cfg.owns_value()
            && !cfg.validation.callbacks.is_empty()
            && !cfg.wide.panic_at.fallible()
            && cfg.flags.has(IntegralFlag::Proven)
            && self.validation_konst()
            && self.enumeration_candidates().is_some();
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

    /// The entries of `prove` that the compiler checks. Wrong entries are
    /// skipped here, and `check_prove` reports them.
    pub(crate) fn plan_enumerations(&self) -> Vec<Enumeration> {
        let mut result = Vec::<Enumeration>::new();
        if !self.enumerable() {
            return result;
        }
        for item in &self.ctx.cfg.prove {
            let Some(target) = self.prove_target(&item.name)
            else {
                continue;
            };
            let Ok((rhs, rhs_text, _)) = self.prove_rhs(item, &target)
            else {
                continue;
            };
            let question = Question {
                op: target.op,
                rhs,
                policy: target.policy,
            };
            if !target.enabled
                || !self.enumerates(rhs)
                || result.iter().any(|it| it.question == question)
            {
                continue;
            }
            let name = &item.name;
            let shape = match (target.symbol, rhs) {
                (Some(symbol), Operand::Unary) => [
                    symbol.to_string(),
                    String::new(),
                    String::new(),
                ],
                (Some(symbol), _) => [
                    String::new(),
                    format!(" {symbol} "),
                    String::new(),
                ],
                (None, _) => [
                    format!("{name}("),
                    ", ".to_string(),
                    ")".to_string(),
                ],
            };
            let expression =
                prove_expression(&self.target.ident, name, &target, &rhs_text);
            result.push(Enumeration {
                question,
                expression,
                shape,
            });
        }
        return result;
    }

    /// One constant for each of these entries. It tries every value, and stops
    /// the build at the first result that is not valid.
    pub(crate) fn make_closure_proofs(&self) -> TokenStream {
        if self.enumerations.is_empty() {
            return TokenStream::new();
        }
        let names = &self.ctx.names;
        let items = &self.ctx.items;
        let closure = Facet::internal(self.ctx.cfg.facet.as_ref(), "closure");
        let values = names.get(IntegralName::ClosureValues);
        let verdict = self.ctx.cfg.validation.verdict().unwrap_or_default();
        let proofs = self.enumerations.iter().enumerate().map(|(index, it)| {
            let name = names.get(IntegralName::ClosureProof(index));
            let question = it.question;
            let op = format_ident!("{}", format!("{:?}", question.op));
            let policy = format_ident!("{}", format!("{:?}", question.policy));
            let operand = format_ident!("{}", format!("{:?}", question.rhs));
            let head =
                format!("{} not closed: result {verdict}: ", it.expression);
            let [
                before,
                between,
                after,
            ] = &it.shape;
            return quote! {
                #[doc(hidden)]
                const #name: () = #closure::prove_closed(
                    &#items::#values,
                    #closure::IntOp::#op,
                    #closure::OverflowPolicy::#policy,
                    #closure::Operand::#operand,
                    #head,
                    (#before, #between, #after),
                );
            };
        });
        let proofs = proofs.collect::<TokenStream>();
        let values = self.make_closure_values(&closure, &values);
        return quote! { #values #proofs };
    }

    /// `CLOSURE_VALUES`: the candidates that the validation accepts.
    fn make_closure_values(
        &self,
        closure: &TokenStream,
        name: &Ident,
    ) -> TokenStream {
        let facet = self.ctx.cfg.facet.as_ref();
        let el = &self.el;
        let signed = self.repr().is_signed();
        let validation = self.validate_call(&quote! { __value });
        let candidates = self
            .enumeration_candidates()
            .expect("`enumerable` found the candidates");
        let values = candidates.map(|form| {
            let pieces = form.borrowed(facet);
            return quote! {{
                let __candidates =
                    #closure::Values::of_pieces(#signed, #el::BITS, #pieces);
                let mut __valid = #closure::Values::new(#signed, #el::BITS);
                let mut __index = 0;
                while __index < __candidates.len() {
                    let __raw = __candidates.get(__index);
                    let __value = __raw as #el;
                    if #validation {
                        __valid.insert(__raw);
                    }
                    __index += 1;
                }
                __valid
            }};
        });
        return per_width_const(
            &quote! { #[doc(hidden)] },
            name,
            &quote! { #closure::Values },
            values,
        );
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
    ) -> bool {
        if !self.ctx.cfg.flags.has(IntegralFlag::Proven) {
            return false;
        }
        let question = Question { op, rhs, policy };
        if self
            .enumerations
            .iter()
            .any(|it| it.question.covers(question))
        {
            return true;
        }
        if !self.proofs_available() {
            return false;
        }
        return self
            .verdict(question)
            .is_some_and(|it| *it == Closure::Proven);
    }

    /// The answer to `question`, calculated only once. `None` if there is no
    /// integer domain.
    fn verdict(
        &self,
        question: Question,
    ) -> Option<Ref<'_, Closure>> {
        let mut proofs = self.proofs.0.borrow_mut();
        let known = proofs.iter().rposition(|(asked, result)| {
            return *asked == question
                || (*result == Closure::Proven && asked.covers(question));
        });
        let index = match known {
            Some(index) => index,
            None => {
                let domain = self.ctx.cfg.validation.resolved()?;
                let Question { op, rhs, policy } = question;
                let result = domain.closure(op, rhs, policy, self.proof_work());
                proofs.push((question, result));
                proofs.len() - 1
            }
        };
        drop(proofs);
        return Some(Ref::map(self.proofs.0.borrow(), |it| &it[index].1));
    }

    /// How many pairs of ranges a proof may look at.
    fn proof_work(&self) -> usize {
        let cfg = &self.ctx.cfg;
        return match !cfg.prove.is_empty()
            || cfg.flags.has(IntegralFlag::MaxProofBudget)
        {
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
            && cfg.flags.has(IntegralFlag::Proven)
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
    ) -> bool {
        if !slot.produce.is_self() {
            return false;
        }
        if slot.arithmetic == Arithmetic::Saturating {
            return self.saturation.is_some();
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
    ) -> bool {
        let policy = match slot.arithmetic {
            Arithmetic::Primitive
            | Arithmetic::Checked
            | Arithmetic::Saturating => OverflowPolicy::Checked,
            Arithmetic::PrimitiveWrapping => OverflowPolicy::Wrapping,
        };
        return slot.produce.is_self()
            && self.proof_under(operator, slot, policy);
    }

    /// Whether the result is always valid with this overflow behavior. For two
    /// values of the type, it first tries any value on the right, because that
    /// answer can be used for friends too. `-x` is also valid if the domain is
    /// symmetric, such as `-5..=5`.
    fn proof_under(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        policy: OverflowPolicy,
    ) -> bool {
        let Some((op, policy, rhs)) = op_closure(operator, policy)
        else {
            return false;
        };
        return match operator.kind {
            OpKind::Unary => {
                let cfg = &self.ctx.cfg;
                let symmetric =
                    operator.op == Op::Neg && cfg.validation.neg_closed();
                cfg.validation.has_validation()
                    && cfg.owns_value()
                    && (symmetric || self.proven(op, rhs, policy))
            }
            OpKind::Shift => self.proven(op, rhs, policy),
            OpKind::Arith | OpKind::Bitwise => {
                self.proven(op, Operand::Every, policy)
                    || (slot.rhs == RhsKind::Same
                        && self.proven(op, Operand::Valid, policy))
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
        return self.proof_doc(self.slot_plan(operator, slot).proofs.regular);
    }

    /// Checks `prove = [...]`. If the result of an operation in it is not
    /// always valid, this stops the build and shows an example.
    pub(crate) fn check_prove(&self) -> syn::Result<()> {
        for item in &self.ctx.cfg.prove {
            self.check_prove_item(item)?;
        }
        return Ok(());
    }

    /// Checks one entry of `prove`.
    fn check_prove_item(
        &self,
        item: &ProveItem,
    ) -> syn::Result<()> {
        let name = &item.name;
        if !matches!(self.el, Num::Int(_)) {
            return name
                .fail("closure proofs support integer-backed types only");
        }
        let Some(target) = self.prove_target(name)
        else {
            return name
                .fail(format!("unknown operation `{name}` for `prove`"));
        };
        if !target.enabled {
            return name.fail(format!(
                "`prove` lists `{name}`, which is not generated"
            ));
        }
        let (rhs, rhs_text, slot) = self.prove_rhs(item, &target)?;
        let expression =
            prove_expression(&self.target.ident, name, &target, &rhs_text);
        if !self.ctx.cfg.validation.has_validation() {
            return name.fail("`prove` needs a domain");
        }

        let Some(emitted) = self.prove_emitted(&target, &slot)
        else {
            return name.fail(format!(
                "`prove` lists `{expression}`, which is not generated"
            ));
        };

        // rustc proves these later (`make_closure_proofs`).
        if !self.enumerates(rhs) {
            self.check_prove_closed(item, &target, rhs, &expression)?;
        }
        if emitted {
            return Ok(());
        }
        return name.fail(format!(
            "cannot prove `{expression}`: typekin still validates its result"
        ));
    }

    /// Checks that the result of `target` is always valid.
    fn check_prove_closed(
        &self,
        item: &ProveItem,
        target: &ProveTarget,
        rhs: Operand,
        expression: &str,
    ) -> syn::Result<()> {
        let name = &item.name;
        let validation = &self.ctx.cfg.validation;
        // A saturating operator limits its result to the domain.
        let saturates = self.saturation.is_some()
            && matches!(target.emitter, Emitter::Operator(_));
        if saturates
            || target.structural.is_some_and(|it| it.closed(validation))
        {
            return Ok(());
        }
        if !validation.callbacks.is_empty() {
            let hint = self.enumeration_hint(rhs);
            return name.fail(format!(
                "`prove` needs an interval domain; the functions in \
                `domain` are opaque to closure proofs{hint}",
            ));
        }
        let question = Question {
            op: target.op,
            rhs,
            policy: target.policy,
        };
        let closure = self
            .verdict(question)
            .expect("an integer domain is resolved before `prove`");
        return closure_failure(
            item,
            expression,
            target.symbol,
            validation,
            &closure,
        );
    }

    /// Whether the generated code really has no check for `target`. `None` if
    /// there is no such code.
    fn prove_emitted(
        &self,
        target: &ProveTarget,
        slot: &RhsKind,
    ) -> Option<bool> {
        let operator = match target.emitter {
            Emitter::Forward(row) => {
                return Some(self.core_fwd_closed(row));
            }
            Emitter::Operator(operator) => operator,
        };
        return self
            .ctx
            .cfg
            .slots
            .of(operator.op)
            .iter()
            .filter(|it| it.rhs == *slot)
            .map(|it| self.slot_plan(operator, it).proofs.regular)
            .reduce(|one, other| one && other);
    }

    /// The operation that `name` stands for: an operator such as `add` or
    /// `neg`, or a method of the primitive such as `midpoint`.
    fn prove_target(
        &self,
        name: &Ident,
    ) -> Option<ProveTarget> {
        let text = name.to_string();
        let operator = OPS.iter().find(|it| it.method == text).and_then(|it| {
            let arithmetic = self.ctx.cfg.overlay.arithmetic();
            let question = op_closure(it, overflow_policy(arithmetic))?;
            return Some((IntegralFlag::of_op(it.op), it, question));
        });
        if let Some((flag, operator, (op, policy, rhs))) = operator {
            return Some(ProveTarget {
                op,
                policy,
                rhs,
                enabled: self.ctx.cfg.flags.has(flag),
                symbol: Some(operator.symbol),
                structural: (operator.op == Op::Neg).then_some(Structural::Neg),
                emitter: Emitter::Operator(operator),
            });
        }

        let function = FnName::of(&text)?;
        let (_, forward) = self.core_forward(function)?;
        let (op, policy) = forward.proof?;
        return Some(ProveTarget {
            op,
            policy,
            rhs: forward.rhs(),
            enabled: self.forward_generated(function),
            symbol: None,
            structural: forward.structural,
            emitter: Emitter::Forward(forward),
        });
    }

    /// What is on the right in an entry of `prove`. `add` means the type
    /// itself, and `add(u8)` means a `u8`, which must be a friend.
    fn prove_rhs(
        &self,
        item: &ProveItem,
        target: &ProveTarget,
    ) -> syn::Result<(Operand, String, RhsKind)> {
        let ty = self.target.ident.unraw();
        let Some(path) = &item.rhs
        else {
            let slot = match target.rhs {
                Operand::Unary => RhsKind::Unary,
                Operand::ShiftAmount => RhsKind::ShiftAmount,
                Operand::Valid | Operand::Every => RhsKind::Same,
            };
            return Ok((target.rhs, ty.to_string(), slot));
        };
        let (Operand::Valid, Emitter::Operator(operator)) =
            (target.rhs, target.emitter)
        else {
            return path.fail(format!(
                "`{}` takes no right-hand side type in `prove`",
                item.name,
            ));
        };
        let capability = match operator.family {
            Konsts::Bit => Capability::Bit,
            _ => Capability::Math,
        };
        let slot = RhsKind::Friend(capability);
        let held = self
            .ctx
            .cfg
            .friends
            .get(&Friend::from(path))
            .is_some_and(|it| it.has(capability));
        let taken = self
            .ctx
            .cfg
            .slots
            .of(operator.op)
            .iter()
            .any(|it| it.rhs == slot);
        let text = path.to_token_stream().to_string();
        if !(held && taken) {
            return path.fail(format!(
                "`{text}` is not a `{}` friend of `{ty}`: `{ty} {} {text}` is \
                not generated",
                capability.name(),
                operator.symbol,
            ));
        }
        return Ok((Operand::Every, text, slot));
    }

    /// The end of the error message if the compiler can't try every value: why
    /// not.
    fn enumeration_hint(
        &self,
        rhs: Operand,
    ) -> &'static str {
        if self.enumeration_candidates().is_none() {
            return "; enumeration needs the rest of the domain to admit at \
                    most 256 values";
        }
        if rhs == Operand::Every && !matches!(self.repr(), N::U008 | N::I008) {
            return "; enumeration tries every right-hand side value on `u8` \
                    and `i8` types only";
        }
        if !self.validation_konst() {
            return "; enumeration needs const validation; omit `konst = none`";
        }
        return "";
    }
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

/// The question to ask about `operator`. `None` if there are no proofs for it.
/// Bit operators can't overflow, so they always count as wrapping.
pub(crate) fn op_closure(
    operator: &OpSpec,
    arithmetic: OverflowPolicy,
) -> Option<(IntOp, OverflowPolicy, Operand)> {
    let policy = match operator.family == Konsts::Bit {
        true => OverflowPolicy::Wrapping,
        false => arithmetic,
    };
    let rhs = match operator.kind {
        OpKind::Arith | OpKind::Bitwise => Operand::Valid,
        OpKind::Shift => Operand::ShiftAmount,
        OpKind::Unary => Operand::Unary,
    };
    return Some((operator.closure?, policy, rhs));
}

/// The operation of a `prove` entry.
struct ProveTarget {
    op: IntOp,
    policy: OverflowPolicy,
    rhs: Operand,
    /// Whether the type has this operation.
    enabled: bool,
    /// Only for operators, such as `+`.
    symbol: Option<&'static str>,
    structural: Option<Structural>,
    emitter: Emitter,
}

/// Where the generated code of the operation comes from.
#[derive(Clone, Copy)]
enum Emitter {
    /// An operator.
    Operator(&'static OpSpec),
    /// A method of the primitive.
    Forward(&'static CoreFwd),
}

/// How error messages name the operation: `-T`, `T >> u32`, `T + u8` or
/// `T::midpoint`.
fn prove_expression(
    ty: &Ident,
    name: &Ident,
    target: &ProveTarget,
    rhs: &str,
) -> String {
    let ty = ty.unraw();
    return match (target.symbol, target.rhs) {
        (Some(symbol), Operand::Unary) => format!("{symbol}{ty}"),
        (Some(symbol), Operand::ShiftAmount) => format!("{ty} {symbol} u32"),
        (Some(symbol), Operand::Valid | Operand::Every) => {
            format!("{ty} {symbol} {rhs}")
        }
        (None, _) => format!("{ty}::{name}"),
    };
}

/// The error if the proof failed.
fn closure_failure(
    item: &ProveItem,
    expression: &str,
    symbol: Option<&str>,
    validation: &ValidationCfg,
    closure: &Closure,
) -> syn::Result<()> {
    let name = &item.name;
    return match closure {
        Closure::Proven => Ok(()),
        Closure::Ineligible(atom) => name.fail(format!(
            "`prove` needs an interval domain; `{atom}` is opaque to \
            closure proofs"
        )),
        Closure::Refuted {
            lhs,
            rhs: value,
            result,
            width,
            all_widths,
        } => {
            let example = match (symbol, value) {
                (Some(symbol), None) => format!("{symbol}{lhs}"),
                (Some(symbol), Some(value)) => {
                    format!("{lhs} {symbol} {value}")
                }
                (None, None) => format!("{name}({lhs})"),
                (None, Some(value)) => format!("{name}({lhs}, {value})"),
            };
            let at = match *all_widths {
                true => String::new(),
                false => format!(" at {width}-bit pointer width"),
            };
            let domain = validation.domain_text();
            name.fail(format!(
                "`{expression}` is not closed: {example} = {result} is \
                outside `{domain}`{at}"
            ))
        }
        Closure::Unknown { lo, hi, width: _ } => {
            let domain = validation.domain_text();
            name.fail(format!(
                "cannot prove `{expression}`: results may reach {lo}..={hi}, \
                outside `{domain}`"
            ))
        }
    };
}

/// One entry of `prove`: `add`, `add(u8)`, or the name of a method.
pub(crate) struct ProveItem {
    pub(crate) name: Ident,
    pub(crate) rhs: Option<Path>,
}

impl Parse for ProveItem {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse::<Ident>()?;
        let rhs = match input.peek(syn::token::Paren) {
            true => {
                let content;
                syn::parenthesized!(content in input);
                Some(content.parse::<Path>()?)
            }
            false => None,
        };
        return Ok(Self { name, rhs });
    }
}
