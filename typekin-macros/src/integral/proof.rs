use std::cell::RefCell;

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

use crate::domain::closure::{
    Closure,
    ClosureOp,
    Policy,
    Rhs,
};
use crate::domain::int::ResolvedDomain;
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::Maker;
use crate::integral::profile::{
    Arithmetic,
    RhsKind,
    Slot,
};
use crate::zmachinery::zz_forward::{
    CoreFwd,
    Structural,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
};
use crate::zmachinery::zz_lib::{
    Konsts,
    Named as _,
    ValidationCfg,
    panic_with,
};
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    FnName,
    N,
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
};

/// The closure proofs a `Maker` already ran, each with its answer.
pub(crate) type ProofMemo =
    RefCell<Vec<((Proving, ClosureOp, Rhs, Policy), bool)>>;

/// The domain closure proofs read (ADR 0006). Proofs that remove checks
/// or choose `_proven` read the accepted domain; the "Cannot fail
/// validation" doc lines and `prove` also ask the API domain, which
/// `Maker::on_api` selects while it asks.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Proving {
    /// `refine`, else `domain`: what validation checks.
    #[default]
    Accepted,
    /// `domain`: what other types see.
    Api,
}

/// The operand part pairs a closure proof may evaluate at each width by
/// default (ADR 0005): the pairs of 8 parts. A domain with more parts is
/// widened to fit (`domain::closure`, E27), never refused.
pub(crate) const DEFAULT_WORK: usize = 64;

/// The operand part pairs a closure proof may evaluate where the user opts
/// in (`with = max_proof_budget`, `prove = [...]`): the pairs of 16 parts.
pub(crate) const MAX_WORK: usize = 256;

/// A `prove` entry rustc proves by enumeration (ADR 0005): on an 8-bit
/// type whose `valid` callbacks, opaque to typekin's proofs, run in
/// constants, a constant checks the result of every valid operand
/// (`Maker::make_closure_proofs`).
pub(crate) struct Enumeration {
    op: ClosureOp,
    rhs: Rhs,
    policy: Policy,
    /// The operation as messages name it: `Even + Even`.
    expression: String,
    /// A counterexample's text before the left operand, between the
    /// operands, and after the right one: `1 + 3`, `-1`, `midpoint(1, 3)`.
    shape: [String; 3],
}

impl Enumeration {
    /// Whether the enumerated results hold every result of `op` for `rhs`
    /// under `policy`: every raw right-hand side holds the same-type ones,
    /// and the wrapped results hold the checked ones, the exact results
    /// inside the type.
    fn covers(
        &self,
        op: ClosureOp,
        rhs: Rhs,
        policy: Policy,
    ) -> bool {
        let rhs = self.rhs == rhs
            || (self.rhs == Rhs::Full && rhs == Rhs::SameDomain);
        let policy = self.policy == policy
            || (self.policy == Policy::Wrapping && policy == Policy::Checked);
        return self.op == op && rhs && policy;
    }
}

impl Maker {
    /// The validation proofs read: the accepted domain's, or the API
    /// domain's while `on_api` asks.
    pub(crate) fn proof_validation(&self) -> &ValidationCfg {
        let validation = &self.ctx.cfg.validation;
        return match self.proving.get() {
            Proving::Accepted => validation,
            Proving::Api => validation.api_view(),
        };
    }

    /// `ask`, with every proof it runs reading the API domain.
    pub(crate) fn on_api<T>(
        &self,
        ask: impl FnOnce() -> T,
    ) -> T {
        let before = self.proving.replace(Proving::Api);
        let answer = ask();
        self.proving.set(before);
        return answer;
    }

    /// A unary operator of a valid value is always valid: by a closure
    /// proof under the profile's arithmetic, and `-x` also by the domain's
    /// symmetry.
    pub(crate) fn unary_proven(
        &self,
        operator: &OpSpec,
    ) -> bool {
        let Some((op, policy, _)) =
            op_closure(operator, self.arithmetic_policy())
        else {
            return false;
        };
        let structural =
            operator.op == Op::Neg && self.proof_validation().neg_closed();
        return self.validated_closed(structural, op, policy);
    }

    /// A unary `op` of a valid value is valid, by the domain's shape
    /// (`structural`) or by a closure proof, and there is validation for a
    /// proof to skip: a domain, over a value field the wrapper owns
    /// (`Cfg::owns_value`), so the operand is valid.
    pub(crate) fn validated_closed(
        &self,
        structural: bool,
        op: ClosureOp,
        policy: Policy,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        return cfg.validation.has_validation()
            && cfg.owns_value()
            && (structural || self.proven(op, Rhs::Unary, policy));
    }

    /// Integer wrappers validated by their domain alone, owning their value
    /// field (`Cfg::owns_value`: a proof holds of valid operands only), can
    /// construct results that a closure proof (`domain::closure`) shows
    /// valid through `_proven`. Callbacks are opaque to proofs, and
    /// operations that report failure validate every result instead.
    pub(crate) fn proofs_available(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.num, Num::Int(_))
            && cfg.owns_value()
            && cfg.validation.has_validation()
            && cfg.validation.callbacks.is_empty()
            && !cfg.wide.panic_at.fallible();
    }

    /// Whether the type has `_proven`: where some result is proven valid
    /// (`closure_proofs`), and where saturating arithmetic clamps results
    /// into the domain (ADR 0016), which holds at with and without
    /// `checked`.
    pub(crate) fn has_proven(&self) -> bool {
        return self.closure_proofs() || self.saturation.is_some();
    }

    /// Whether some result may be proven valid by a closure proof:
    /// typekin's (`proofs_available`) or an enumeration (`enumerations`).
    pub(crate) fn closure_proofs(&self) -> bool {
        return self.proofs_available() || !self.enumerations.is_empty();
    }

    /// Whether `prove` entries are proven by enumeration: an 8-bit integer
    /// owning its value field (`Cfg::owns_value`), validated with `valid`
    /// callbacks that run in constants (`validation_konst`, so it publishes
    /// `WITHIN_TABLE`), without `refine` or the `checked` profile, with
    /// proofs on. A domain alone is typekin's to prove.
    pub(crate) fn enumerable(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.num, Num::Int(N::U008 | N::I008))
            && cfg.owns_value()
            && !cfg.validation.callbacks.is_empty()
            && !cfg.validation.refined()
            && !cfg.wide.panic_at.fallible()
            && cfg.flags.has(IntegralFlag::Proven)
            && self.validation_konst();
    }

    /// The `prove` entries rustc proves by enumeration where the type is
    /// `enumerable`, one per operation, right-hand side, and policy; an
    /// entry `check_prove` rejects is left out.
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
            let (op, policy) = (target.op, target.policy);
            let known = result.iter().any(|it| {
                return (it.op, it.rhs, it.policy) == (op, rhs, policy);
            });
            if !target.enabled || known {
                continue;
            }
            let name = &item.name;
            let shape = match (target.symbol, rhs) {
                (Some(symbol), Rhs::Unary) => [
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
                op,
                rhs,
                policy,
                expression,
                shape,
            });
        }
        return result;
    }

    /// One constant per enumerated `prove` entry (`enumerations`), which
    /// fails with the first valid operand whose result validation rejects,
    /// read from `WITHIN_TABLE` by the engine's enumeration
    /// (`__typekin_within_closed`). A non-generic type forces them during
    /// `cargo check` (`ekran_within`), a generic one where a constructor is
    /// instantiated (`forced_proofs`).
    pub(crate) fn make_closure_proofs(&self) -> TokenStream {
        if self.enumerations.is_empty() {
            return TokenStream::new();
        }
        let names = &self.ctx.names;
        let table = names.get(IntegralName::WithinTable);
        let signed = self.repr().is_signed();
        let verdict = self.ctx.cfg.validation.verdict().unwrap_or_default();
        let violated = panic_with("typekin closure enumeration violated");
        let proofs = self.enumerations.iter().enumerate().map(|(index, it)| {
            let name = names.get(IntegralName::ClosureProof(index));
            let op = format_ident!("{}", format!("{:?}", it.op));
            let policy = format_ident!("{}", format!("{:?}", it.policy));
            let operand = match it.rhs {
                Rhs::SameDomain => quote! { Valid },
                Rhs::Full => quote! { Every },
                Rhs::Shift => quote! { Amount },
                Rhs::Unary => quote! { Unary },
            };
            let head =
                format!("{} not closed: result {verdict}: ", it.expression);
            let [
                before,
                between,
                after,
            ] = &it.shape;
            return quote! {
                #[doc(hidden)]
                const #name: () = match Self::#table {
                    ::core::option::Option::Some(__table @ _) => {
                        if let ::core::option::Option::Some(__pair @ _) =
                            __typekin_within_closed(
                                &__table,
                                #signed,
                                __TypekinWithinOp::#op,
                                __TypekinWithinPolicy::#policy,
                                __TypekinWithinOperand::#operand,
                            )
                        {
                            __typekin_within_refute_pair(
                                #head,
                                (#before, #between, #after),
                                __pair,
                            );
                        }
                    }
                    ::core::option::Option::None => #violated,
                };
            };
        });
        return proofs.collect();
    }

    /// `next` of a valid value is valid wherever it does not overflow, by
    /// the domain's shape: one interval up to the type's maximum.
    pub(crate) fn next_proven(&self) -> bool {
        return self.proofs_available()
            && self.proof_validation().successor_closed();
    }

    /// Every result of `op` on valid operands is valid at every width, by a
    /// closure proof the `proven` flag enables: typekin's, or rustc's
    /// enumeration of a `prove` entry that covers it. A proof is an
    /// analysis of the domain that several forms ask for, so each is run
    /// once.
    pub(crate) fn proven(
        &self,
        op: ClosureOp,
        rhs: Rhs,
        policy: Policy,
    ) -> bool {
        if !self.ctx.cfg.flags.has(IntegralFlag::Proven) {
            return false;
        }
        if self
            .enumerations
            .iter()
            .any(|it| it.covers(op, rhs, policy))
        {
            return true;
        }
        if !self.proofs_available() {
            return false;
        }
        let key = (self.proving.get(), op, rhs, policy);
        let known = self.proofs.borrow().iter().find(|it| it.0 == key).copied();
        if let Some((_, proven)) = known {
            return proven;
        }
        let proven = self.proof_validation().resolved().is_some_and(|it| {
            return it.closure(op, rhs, policy, self.proof_work())
                == Closure::Proven;
        });
        self.proofs.borrow_mut().push((key, proven));
        return proven;
    }

    /// The work a proof may do: `DEFAULT_WORK`, or `MAX_WORK` where the
    /// user opts in (`with = max_proof_budget`, `prove = [...]`). Cost grows
    /// with the operand parts, not the value count; over it the operands
    /// are widened.
    fn proof_work(&self) -> usize {
        let cfg = &self.ctx.cfg;
        return match !cfg.prove.is_empty()
            || cfg.flags.has(IntegralFlag::MaxProofBudget)
        {
            true => MAX_WORK,
            false => DEFAULT_WORK,
        };
    }

    /// Whether a §4.1 obligation `holds` of the domain within the proof's
    /// work, so a check typekin adds (`sequential`'s) can go: without
    /// `checked`, with proofs on, over a value field the wrapper owns
    /// (`Cfg::owns_value`). `valid` callbacks only reject more values, so
    /// the domain alone decides.
    pub(crate) fn obligation(
        &self,
        holds: impl FnOnce(&ResolvedDomain, usize) -> bool,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.num, Num::Int(_))
            && cfg.owns_value()
            && !cfg.wide.panic_at.fallible()
            && cfg.flags.has(IntegralFlag::Proven)
            && cfg
                .validation
                .resolved()
                .is_some_and(|it| holds(it, self.proof_work()));
    }

    /// The right-hand side a proof about `operator` for `slot` ranges
    /// over: the domain for the same type, every value for a friend or a
    /// raw operand, a shift amount, or none.
    pub(crate) fn slot_rhs(
        operator: &OpSpec,
        slot: &Slot,
    ) -> Rhs {
        return match (operator.kind, &slot.rhs) {
            (OpKind::Unary, _) => Rhs::Unary,
            (OpKind::Shift, _) => Rhs::Shift,
            (_, RhsKind::Same) => Rhs::SameDomain,
            _ => Rhs::Full,
        };
    }

    /// The overflow behavior of an arithmetic policy (ADR 0009). A primitive
    /// operator panics (debug) or wraps (release), and the wrapped results
    /// cover both.
    fn closure_policy(
        &self,
        arithmetic: Arithmetic,
    ) -> Policy {
        return match arithmetic {
            Arithmetic::Checked | Arithmetic::Saturating => Policy::Checked,
            Arithmetic::Primitive | Arithmetic::PrimitiveWrapping => {
                Policy::Wrapping
            }
        };
    }

    /// `closure_policy` of the root profile's arithmetic.
    fn arithmetic_policy(&self) -> Policy {
        return self.closure_policy(self.ctx.cfg.profile.arithmetic());
    }

    /// Whether `operator`'s result for `slot` is proven valid: for every
    /// operand of a friend or an amount, for same-type operands of the
    /// wrapper's own slot, and for a unary operator as `unary_proven` says.
    /// A slot that produces from the raw result never builds `Self`, so
    /// nothing is proven there.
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
        if operator.kind == OpKind::Unary {
            return self.unary_proven(operator);
        }
        let proof = self.operator_proof(operator, slot.arithmetic);
        return proof.covers(slot);
    }

    /// `slot_proven` for `operator`'s checked form. It computes with
    /// checked arithmetic where the slot's overflows (`int`, `sequential`)
    /// and wraps where it wraps, so its results never overflowed.
    pub(crate) fn checked_slot_proven(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> bool {
        if !slot.produce.is_self() {
            return false;
        }
        let policy = match slot.arithmetic {
            Arithmetic::Primitive
            | Arithmetic::Checked
            | Arithmetic::Saturating => Policy::Checked,
            Arithmetic::PrimitiveWrapping => Policy::Wrapping,
        };
        if operator.kind == OpKind::Unary {
            let Some((op, policy, _)) = op_closure(operator, policy)
            else {
                return false;
            };
            let structural =
                operator.op == Op::Neg && self.proof_validation().neg_closed();
            return self.validated_closed(structural, op, policy);
        }
        return self.proof_under(operator, policy).covers(slot);
    }

    /// The proof of a binary operator under `arithmetic`, for a raw, friend
    /// or amount right-hand side and for a same-type one. A shift takes an
    /// amount only, and left shifts are never proven.
    pub(crate) fn operator_proof(
        &self,
        operator: &OpSpec,
        arithmetic: Arithmetic,
    ) -> OperatorProof {
        return self.proof_under(operator, self.closure_policy(arithmetic));
    }

    /// `operator_proof` under the overflow behavior `policy`.
    fn proof_under(
        &self,
        operator: &OpSpec,
        policy: Policy,
    ) -> OperatorProof {
        let Some((op, policy, rhs)) = op_closure(operator, policy)
        else {
            return OperatorProof::default();
        };
        if operator.kind == OpKind::Shift {
            let full = self.proven(op, rhs, policy);
            return OperatorProof { full, same: full };
        }
        let full = self.proven(op, Rhs::Full, policy);
        let same = full || self.proven(op, Rhs::SameDomain, policy);
        return OperatorProof { full, same };
    }

    /// The doc line of a generated item whose result cannot fail
    /// validation: `proven` over the accepted domain, and where `refine`
    /// narrows `domain`, also over the API domain, which `api` asks (a
    /// proof question `on_api` runs). The line promises what dependents
    /// see, so it names the API domain and never follows `refine` alone.
    pub(crate) fn proof_doc(
        &self,
        proven: bool,
        api: impl FnOnce() -> bool,
    ) -> TokenStream {
        let validation = &self.ctx.cfg.validation;
        if !proven || (validation.refined() && !self.on_api(api)) {
            return TokenStream::new();
        }
        let domain = validation.api_domain_text();
        let doc = match self.enumerations.is_empty() {
            true => format!(
                " Cannot fail validation: every result lies in the domain \
                `{domain}` at every pointer width (proven by typekin at \
                expansion)."
            ),
            false => {
                let callbacks = validation
                    .callbacks
                    .iter()
                    .filter_map(|it| it.segments.last())
                    .map(|it| format!("`{}`", it.ident))
                    .collect::<Vec<_>>()
                    .join(", ");
                let valid = match domain.is_empty() {
                    true => format!("is accepted by {callbacks}"),
                    false => format!(
                        "lies in the domain `{domain}` and is accepted by \
                        {callbacks}"
                    ),
                };
                format!(
                    " Cannot fail validation: every result {valid} (proven \
                    by typekin for every valid operand, in a constant that \
                    `cargo check` evaluates)."
                )
            }
        };
        return quote! { #[doc = #doc] };
    }

    /// `proof_doc` of an operator form `slot_proven` decides.
    pub(crate) fn slot_proof_doc(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> TokenStream {
        return self.proof_doc(self.slot_proven(operator, slot), || {
            return self.slot_proven(operator, slot);
        });
    }

    /// `prove = [...]`: every listed operation must be proven closed, or
    /// expansion fails with a counterexample.
    pub(crate) fn check_prove(&self) -> syn::Result<()> {
        for item in &self.ctx.cfg.prove {
            self.check_prove_item(item)?;
        }
        return Ok(());
    }

    /// One `prove` entry: the operation, its right-hand side, the
    /// prerequisites, then its proof over the API domain (the structural
    /// shortcut or the closure proof) and the emitters' decision over the
    /// accepted one.
    fn check_prove_item(
        &self,
        item: &ProveItem,
    ) -> syn::Result<()> {
        let name = &item.name;
        if !matches!(self.num, Num::Int(_)) {
            return name.fail("closure proofs support integer wrappers only");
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
        self.check_prove_prerequisites(item)?;

        let Some(emitted) = self.prove_emitted(&target, &slot)
        else {
            return name.fail(format!(
                "`prove` lists `{expression}`, which is not generated"
            ));
        };

        // Enumerated entries are rustc's to prove (`make_closure_proofs`);
        // typekin checks only that the emitters skip validation.
        if self.enumerable() {
            if emitted {
                return Ok(());
            }
            return name.fail(format!(
                "cannot prove `{expression}`: typekin still validates its \
                result"
            ));
        }
        // `prove` promises what dependents see: the API domain.
        let validation = self.ctx.cfg.validation.api_view();
        self.check_prove_over(item, &target, rhs, &expression, validation)?;
        // And that the operation skips validation: what the emitters decide,
        // over the accepted domain (ADR 0006).
        if emitted {
            return Ok(());
        }
        let validation = &self.ctx.cfg.validation;
        if validation.refined() {
            self.check_prove_over(item, &target, rhs, &expression, validation)?;
        }
        return name.fail(format!(
            "cannot prove `{expression}`: typekin still validates its result"
        ));
    }

    /// The structural shortcut, then the closure proof of `target` over
    /// `validation`: the API domain, or where `refine` narrows it, the
    /// accepted one.
    fn check_prove_over(
        &self,
        item: &ProveItem,
        target: &ProveTarget,
        rhs: Rhs,
        expression: &str,
        validation: &ValidationCfg,
    ) -> syn::Result<()> {
        let name = &item.name;
        if target.structural.is_some_and(|it| it.closed(validation)) {
            return Ok(());
        }
        if !validation.callbacks.is_empty() {
            let (whose, hint) = match validation.api_view().callbacks.is_empty()
            {
                true => ("`refine`'s `valid`", ""),
                false => ("`valid`", self.enumeration_hint()),
            };
            return name.fail(format!(
                "`prove` needs an interval domain; {whose} callbacks are \
                opaque to closure proofs{hint}",
            ));
        }
        let Some(resolved) = validation.resolved()
        else {
            unreachable!("an integer domain is resolved before `prove`");
        };
        let domain = validation.domain_text();
        let closure = resolved.closure(target.op, rhs, target.policy, MAX_WORK);
        return closure_failure(
            item,
            expression,
            target.symbol,
            &domain,
            closure,
        );
    }

    /// Whether the emitters skip validation of `target`'s result:
    /// `slot_proven` for each of its operator's slots taking `slot`'s
    /// right-hand side (`None` where none does), `core_fwd_closed` for a
    /// forward.
    fn prove_emitted(
        &self,
        target: &ProveTarget,
        slot: &RhsKind,
    ) -> Option<bool> {
        let operator = match target.emitter {
            Emitter::Forward(row) => return Some(self.core_fwd_closed(row)),
            Emitter::Operator(operator) => operator,
        };
        let slots = self
            .ctx
            .cfg
            .slots
            .of(operator.op)
            .iter()
            .filter(|it| same_rhs(&it.rhs, slot))
            .collect::<Vec<_>>();
        if slots.is_empty() {
            return None;
        }
        return Some(slots.iter().all(|it| self.slot_proven(operator, it)));
    }

    /// The question `prove` asks for `name`: an operator, named by its
    /// `core::ops` method (`add`, `bitand`, `neg`), or a proven integer
    /// forward (`core_math`, …).
    fn prove_target(
        &self,
        name: &Ident,
    ) -> Option<ProveTarget> {
        let text = name.to_string();
        let operator = OPS.iter().find(|it| it.method == text).and_then(|it| {
            let question = op_closure(it, self.arithmetic_policy())?;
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

    /// The right-hand side `prove` checks, its text, and the slot that
    /// takes it: the wrapper itself (or none), or the type an operator entry
    /// names, a friend holding the capability of the operator's friend
    /// slot (the wrapper's own primitive by default).
    fn prove_rhs(
        &self,
        item: &ProveItem,
        target: &ProveTarget,
    ) -> syn::Result<(Rhs, String, RhsKind)> {
        let ty = self.target.ident.unraw();
        let Some(path) = &item.rhs
        else {
            let slot = match target.rhs {
                Rhs::Unary => RhsKind::Unary,
                Rhs::Shift => RhsKind::Amount,
                Rhs::SameDomain | Rhs::Full => RhsKind::Same,
            };
            return Ok((target.rhs, ty.to_string(), slot));
        };
        let (Rhs::SameDomain, Emitter::Operator(operator)) =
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
            .any(|it| same_rhs(&it.rhs, &slot));
        let text = path.to_token_stream().to_string();
        if !(held && taken) {
            return path.fail(format!(
                "`{text}` is not a `{}` friend of `{ty}`: `{ty} {} {text}` is \
                not generated",
                capability.name(),
                operator.symbol,
            ));
        }
        return Ok((Rhs::Full, text, slot));
    }

    /// A proof skips validation, so `prove` needs a domain.
    fn check_prove_prerequisites(
        &self,
        item: &ProveItem,
    ) -> syn::Result<()> {
        if !self.ctx.cfg.validation.has_validation() {
            return item.name.fail("`prove` needs a domain");
        }
        return Ok(());
    }

    /// Why `prove` does not enumerate an entry over `valid` callbacks, for
    /// its diagnostic: the width or the constness; empty for any other
    /// reason, which the diagnostic names itself.
    fn enumeration_hint(&self) -> &'static str {
        if !matches!(self.num, Num::Int(N::U008 | N::I008)) {
            return "; enumeration proves them on `u8` and `i8` types only";
        }
        if !self.validation_konst() {
            return "; enumeration needs them in constants, under \
                `konst = stable` or `nightly`";
        }
        return "";
    }
}

/// The closure question of `operator` under the profile's `arithmetic`
/// policy, and its right-hand side; none for an operator that is never
/// proven. Shared by the emitters' proofs and `prove`, so both ask the same
/// question; a binary operator's is also asked for a raw or friend
/// right-hand side (`Rhs::Full`). Bit operators cannot overflow and are
/// asked as wrapping.
pub(crate) fn op_closure(
    operator: &OpSpec,
    arithmetic: Policy,
) -> Option<(ClosureOp, Policy, Rhs)> {
    let policy = match operator.family == Konsts::Bit {
        true => Policy::Wrapping,
        false => arithmetic,
    };
    let rhs = match operator.kind {
        OpKind::Arith | OpKind::Bitwise => Rhs::SameDomain,
        OpKind::Shift => Rhs::Shift,
        OpKind::Unary => Rhs::Unary,
    };
    return Some((operator.closure?, policy, rhs));
}

/// What `prove` checks for one entry.
struct ProveTarget {
    op: ClosureOp,
    policy: Policy,
    rhs: Rhs,
    /// The configuration generates the operation.
    enabled: bool,
    /// Operators only.
    symbol: Option<&'static str>,
    structural: Option<Structural>,
    emitter: Emitter,
}

/// What decides whether the generated code skips validation of an entry's
/// result.
#[derive(Clone, Copy)]
enum Emitter {
    /// An operator's slots (`Maker::slot_proven`).
    Operator(&'static OpSpec),
    /// An integer forward (`Maker::core_fwd_closed`).
    Forward(&'static CoreFwd),
}

/// Whether two slots take the same right-hand side.
fn same_rhs(
    one: &RhsKind,
    other: &RhsKind,
) -> bool {
    return match (one, other) {
        (RhsKind::Friend(one), RhsKind::Friend(other)) => one == other,
        _ => ::core::mem::discriminant(one) == ::core::mem::discriminant(other),
    };
}

/// The operation as `prove` reports it: `-T`, `T >> u32`, `T + rhs` or
/// `T::name`.
fn prove_expression(
    ty: &Ident,
    name: &Ident,
    target: &ProveTarget,
    rhs: &str,
) -> String {
    let ty = ty.unraw();
    return match (target.symbol, target.rhs) {
        (Some(symbol), Rhs::Unary) => format!("{symbol}{ty}"),
        (Some(symbol), Rhs::Shift) => format!("{ty} {symbol} u32"),
        (Some(symbol), Rhs::SameDomain | Rhs::Full) => {
            format!("{ty} {symbol} {rhs}")
        }
        (None, _) => format!("{ty}::{name}"),
    };
}

/// `Ok` for a proven `closure`, else the reason `expression` is not proven
/// closed over `domain`.
fn closure_failure(
    item: &ProveItem,
    expression: &str,
    symbol: Option<&str>,
    domain: &str,
    closure: Closure,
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
            let at = match all_widths {
                true => String::new(),
                false => format!(" at {width}-bit pointer width"),
            };
            name.fail(format!(
                "`{expression}` is not closed: {example} = {result} is \
                outside `{domain}`{at}"
            ))
        }
        Closure::Unknown { lo, hi, width: _ } => name.fail(format!(
            "cannot prove `{expression}`: results may reach {lo}..={hi}, \
            outside `{domain}`"
        )),
    };
}

/// A closure proof of one binary operator: `full` for a raw or friend
/// right-hand side (which implies `same`), `same` for a same-type one.
#[derive(Clone, Copy, Default)]
pub(crate) struct OperatorProof {
    pub(crate) full: bool,
    pub(crate) same: bool,
}

impl OperatorProof {
    /// Whether the proof covers `slot`'s right-hand side: the same type, or
    /// any operand of a friend or an amount.
    fn covers(
        self,
        slot: &Slot,
    ) -> bool {
        return match slot.rhs {
            RhsKind::Same => self.same,
            RhsKind::Amount | RhsKind::Friend(_) | RhsKind::Unary => self.full,
        };
    }
}

/// One `prove` entry: `math_div` (same-type right-hand side), `math_div(u8)`
/// (a raw or friend right-hand side), or an integer forward name.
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
