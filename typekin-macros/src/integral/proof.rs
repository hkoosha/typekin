use std::cell::RefCell;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens,
    quote,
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
use crate::integral::flags::IntegralFlag;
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
};
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    FnName,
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

/// The intervals per width a domain may have for proofs by default
/// (ADR 0005, Q11).
const DEFAULT_BUDGET: usize = 8;

/// The intervals per width a domain may have for proofs the user opts into;
/// the analysis attempts no more (`domain::closure::MAX_INTERVALS`).
const MAX_BUDGET: usize = 16;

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

    /// Whether the type has `_proven`: where proofs are available, and
    /// where saturating arithmetic clamps results into the domain (ADR
    /// 0055), which holds at with and without `checked`.
    pub(crate) fn has_proven(&self) -> bool {
        return self.proofs_available() || self.saturation.is_some();
    }

    /// `next` of a valid value is valid wherever it does not overflow, by
    /// the domain's shape: one interval up to the type's maximum.
    pub(crate) fn next_proven(&self) -> bool {
        return self.proofs_available()
            && self.proof_validation().successor_closed();
    }

    /// Every result of `op` on valid operands is valid at every width, by a
    /// closure proof the `proven` flag enables. A proof is an analysis of
    /// the domain that several forms ask for, so each is run once.
    pub(crate) fn proven(
        &self,
        op: ClosureOp,
        rhs: Rhs,
        policy: Policy,
    ) -> bool {
        if !self.proofs_available()
            || !self.ctx.cfg.flags.has(IntegralFlag::Proven)
        {
            return false;
        }
        let key = (self.proving.get(), op, rhs, policy);
        let known = self.proofs.borrow().iter().find(|it| it.0 == key).copied();
        if let Some((_, proven)) = known {
            return proven;
        }
        let proven = self.proof_validation().resolved().is_some_and(|it| {
            return self.within_budget(it)
                && it.closure(op, rhs, policy) == Closure::Proven;
        });
        self.proofs.borrow_mut().push((key, proven));
        return proven;
    }

    /// Whether `domain` is small enough for a proof: at most
    /// `DEFAULT_BUDGET` intervals at every width, or `MAX_BUDGET` where the
    /// user opts in (`with = max_proof_budget`, `prove = [...]`). Cost grows
    /// with the interval count, not the value count.
    fn within_budget(
        &self,
        domain: &ResolvedDomain,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        let budget = match !cfg.prove.is_empty()
            || cfg.flags.has(IntegralFlag::MaxProofBudget)
        {
            true => MAX_BUDGET,
            false => DEFAULT_BUDGET,
        };
        return domain.interval_count().is_some_and(|it| it <= budget);
    }

    /// Whether a §4.1 obligation `holds` of the domain, so a check typekin
    /// adds (`sequential`'s) can go: without `checked`, with proofs
    /// on and within budget, over a value field the wrapper owns
    /// (`Cfg::owns_value`). `valid` callbacks only reject more values, so
    /// the domain alone decides.
    pub(crate) fn obligation(
        &self,
        holds: impl FnOnce(&ResolvedDomain) -> bool,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        return matches!(self.num, Num::Int(_))
            && cfg.owns_value()
            && !cfg.wide.panic_at.fallible()
            && cfg.flags.has(IntegralFlag::Proven)
            && cfg
                .validation
                .resolved()
                .is_some_and(|it| self.within_budget(it) && holds(it));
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
            Arithmetic::Primitive
            | Arithmetic::PrimitiveWrapping
            | Arithmetic::WrapperWrapping => Policy::Wrapping,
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
            Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping => {
                Policy::Wrapping
            }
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
        let doc = format!(
            " Cannot fail validation: every result lies in the domain `{}` \
            at every pointer width (proven by typekin at expansion).",
            validation.api_domain_text(),
        );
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
        let over_budget = validation
            .resolved()
            .is_some_and(|it| !self.within_budget(it));
        return match over_budget {
            true => name.fail(format!(
                "cannot prove `{expression}`: the domain has more than \
                {MAX_BUDGET} intervals at some pointer width"
            )),
            false => name.fail(format!(
                "cannot prove `{expression}`: typekin still validates its \
                result"
            )),
        };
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
            let whose = match validation.api_view().callbacks.is_empty() {
                true => "`refine`'s `valid`",
                false => "`valid`",
            };
            return name.fail(format!(
                "`prove` needs an interval domain; {whose} callbacks are \
                opaque to closure proofs",
            ));
        }
        let Some(resolved) = validation.resolved()
        else {
            unreachable!("an integer domain is resolved before `prove`");
        };
        let domain = validation.domain_text();
        let closure = resolved.closure(target.op, rhs, target.policy);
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
    /// `core::ops` method (`add`, `bitand`, `neg`), or a proven `core_int`
    /// method.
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
        let forward = self.core_forward(function)?;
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
}

/// The closure question of `operator` under the profile's `arithmetic`
/// policy, and its right-hand side; none for an operator that is never
/// proven. Shared by the emitters' proofs and `prove`, so both ask the same
/// question. Bit operators cannot overflow and are asked as wrapping.
fn op_closure(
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
    /// A `core_int` forward (`Maker::core_fwd_closed`).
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

/// The operation as `prove` reports it: `-T`, `T >> usize`, `T + rhs` or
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
        (Some(symbol), Rhs::Shift) => format!("{ty} {symbol} usize"),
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
        Closure::Unevidenced => name.fail(format!(
            "cannot prove `{expression}`: typekin has no written evidence \
            for this rule"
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
/// (a raw or friend right-hand side), or a `core_int` method name.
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
