use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::domain::closure::Rhs;
use crate::domain::within::Opaque;
use crate::integral::cfg::{
    Enforcement,
    IntegralFlag,
    PanicAt,
    Translation,
};
use crate::integral::maker::Maker;
use crate::integral::profile::{
    Arithmetic,
    ProfileKind,
    Slot,
};
use crate::zz_forward::{
    CoreFwd,
    Panics,
    Relief,
    Ret,
};
use crate::zz_lib::{
    Failure,
    Konsts,
    Named as _,
    fail_on_none,
    panic_with,
};
use crate::zz_runner::MkErr;
use crate::zz_values::{
    Int,
    IntTy,
    Num,
    Op,
    OpKind,
    OpSpec,
    Width,
};

/// The operation `Maker::compute` writes.
#[derive(Clone, Copy)]
pub(crate) enum OpRef<'a> {
    /// An operator's row of `OPS`, for the right-hand side `slot`. `konst`:
    /// the body must be const-callable, which the operators of `Wrapping`
    /// are not.
    Operator {
        spec: &'a OpSpec,
        slot: &'a Slot,
        konst: bool,
    },
    /// A forward's row of `flag`'s table: the call of the primitive
    /// function of its name, on the forward's receiver and parameters.
    Forward {
        row: &'a CoreFwd,
        flag: IntegralFlag,
    },
    /// The checked form of an operator's row for `slot`: the raw result
    /// as an `Option`, `None` wherever the regular form fails or panics
    /// before it validates.
    Checked {
        spec: &'a OpSpec,
        slot: &'a Slot,
        konst: bool,
    },
    /// The generated `checked_{name}` form of a forward's row: its call
    /// as an `Option`, `None` where the primitive function would panic.
    CheckedForward {
        row: &'a CoreFwd,
        flag: IntegralFlag,
    },
    /// `Sum` or `Product` as `core` folds the raw type: the `core::iter`
    /// method of this name on `items`, an iterator of raw values.
    Fold {
        method: &'a Ident,
        items: &'a TokenStream,
    },
    /// One step of that fold: `spec` (`+` or `*`) on the raw values of
    /// `folded`, the fold so far, and of `item`, both wrapper values named
    /// outside an impl of the target.
    FoldStep {
        spec: &'a OpSpec,
        item: &'a TokenStream,
    },
    /// The `core::iter::Step` method of this name: the raw `start` stepped
    /// by `count`.
    Step(&'a Ident),
    /// `Step::forward` or `Step::backward`, by this name: the raw `start`
    /// stepped by `count`, overflowing as the profile's arithmetic does.
    /// `int` follows the primitive's own (a panic under `overflow-checks`,
    /// a wrap otherwise), the wrapping profiles wrap, `sequential` panics
    /// with its `overflow` message, and `saturating` stops at the raw
    /// type's end (`forward`: its maximum). Where `panic_at` would report
    /// that overflow, `range` is rejected (`Cfg::settle`).
    StepOrPanic { direction: &'a Ident, forward: bool },
    /// `next`, or `saturating_next`, which keeps `self` where `next`
    /// fails: the raw `lhs` plus `rhs`, which the form binds to one.
    Next { saturating: bool },
}

/// An operation on the raw values.
pub(crate) struct Body {
    /// The raw result, an expression of the raw operands (`lhs` and `rhs`;
    /// a step's `start` and `count`; those its `OpRef` names). Below
    /// `panic_at = anything` an operator's is an `Option` of that result:
    /// `None` where there is none.
    pub(crate) tokens: TokenStream,
    /// Whether the result can fail: it may be invalid, or there may be none.
    pub(crate) fails: bool,
    /// Whether the computation itself can panic: rustc's overflow and
    /// shift checks, division, `sequential`'s overflow panic, the
    /// primitive function a forward calls.
    pub(crate) panics: bool,
}

impl Maker {
    /// What `row` computes, whether that can fail and whether it can
    /// panic. An operator follows its slot's arithmetic. At `panic_at =
    /// anything` it panics as that arithmetic does, and its result fails
    /// unless the type is unvalidated, a proof shows the result valid, or
    /// the slot produces its output from the raw result, which no `Self`
    /// validates. Below it every operator reports through `_or_err` (a raw
    /// `produce`: its missing result), so each counts as failing. A
    /// forward's failure is `forward_fails`, and it panics
    /// as its row says. A fold is a float's: it never panics and no proof
    /// covers it. A step is the raw type's own checked or overflowing one,
    /// whatever the arithmetic; only validation could reject it. `next` is
    /// `+ 1` with checked arithmetic, whatever the profile's, panicking or
    /// reporting overflow as `sequential` does; `saturating_next`'s sum is
    /// an `Option` at every level, and only validation can reject it.
    pub(crate) fn compute(
        &self,
        row: OpRef,
    ) -> Body {
        let validated = self.ctx.cfg.validation.has_validation();
        let level = self.ctx.cfg.wide.panic_at;
        let el = &self.el;
        return match row {
            OpRef::Operator { spec, slot, konst } => {
                if slot.arithmetic == Arithmetic::Saturating {
                    return self.saturated(spec, Self::slot_rhs(spec, slot));
                }
                let proven = self.slot_proven(spec, slot);
                let validates = validated && slot.produce.is_self();
                let (tokens, panics) = self.operator(
                    spec,
                    slot.arithmetic,
                    konst,
                    level,
                    Some(Self::slot_rhs(spec, slot)),
                );
                Body {
                    tokens,
                    fails: level.fallible() || (validates && !proven),
                    panics,
                }
            }
            OpRef::Forward { row, flag } => Body {
                tokens: self.forward_call(row, flag),
                fails: self.forward_fails(row, level),
                panics: row.panics != Panics::Never,
            },
            OpRef::Checked { spec, slot, konst } => {
                let proven = self.checked_slot_proven(spec, slot);
                let validates = validated && slot.produce.is_self();
                let (tokens, _) = self.operator(
                    spec,
                    slot.arithmetic,
                    konst,
                    PanicAt::Nothing,
                    None,
                );
                Body {
                    tokens,
                    fails: validates && !proven,
                    panics: false,
                }
            }
            OpRef::CheckedForward { row, flag } => Body {
                tokens: self.checked_forward_call(row, flag),
                fails: validated && !self.core_fwd_closed(row),
                panics: false,
            },
            OpRef::Fold { method, items } => Body {
                tokens: quote! { #items.#method::<#el>() },
                fails: level.fallible() || validated,
                panics: false,
            },
            OpRef::FoldStep { spec, item } => {
                // `Self` is not the target where a fold takes steps.
                let get_raw = self.target.qualify_path(&self.ctx.get_raw);
                let symbol = spec.token();
                Body {
                    tokens: quote! {
                        #get_raw(folded) #symbol #get_raw(#item)
                    },
                    fails: level.fallible() || validated,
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
                    panics: false,
                }
            }
            OpRef::StepOrPanic { direction, forward } => {
                let (tokens, panics) = self.step_or_panic(direction, forward);
                Body {
                    tokens,
                    fails: validated,
                    panics,
                }
            }
            OpRef::Next { saturating } => {
                let spec = Op::Add.spec();
                let proven = self.next_proven();
                let reports = saturating || level.fallible();
                let tokens = match reports {
                    true => checked(spec),
                    false => self.panicking(Arithmetic::Checked, spec, None),
                };
                Body {
                    tokens,
                    fails: (level.fallible() && !saturating)
                        || (validated && !proven),
                    panics: !reports,
                }
            }
        };
    }

    /// Whether a form can panic that computes a body which `computes` says
    /// can and builds `Self` from the result as `translation` says: in the
    /// computation, on an invalid value (`Unwrap`), or in the storage's
    /// write test, which `_or_err` (a body that `fails`, passed on) can
    /// join to its rejection. A proof's `debug_assert!` does not count.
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

    /// Whether a forward's result can fail. A raw result is never invalid;
    /// there is none where the primitive function panics (`ilog*`) and
    /// `level` checks such input. A validated `Self` (also in an `Option`
    /// or a tuple) fails like an operator's result: below `panic_at =
    /// anything` always, else unless the type is unvalidated or the row is
    /// closed.
    fn forward_fails(
        &self,
        row: &CoreFwd,
        level: PanicAt,
    ) -> bool {
        return match row.ret {
            Ret::Raw(_) => {
                row.panics != Panics::Never && level.checks_division()
            }
            Ret::Wrap | Ret::Opt | Ret::Pair(..) => {
                level.fallible()
                    || (self.ctx.cfg.validation.has_validation()
                        && !self.core_fwd_closed(row))
            }
        };
    }

    /// `spec` on the raw `lhs` (and `rhs`), and whether that can panic. Bit
    /// operators cannot fail and floats never panic: both are the raw
    /// operator at every level. A unary operator and a const body use the
    /// primitive's `wrapping_*` methods where the arithmetic is
    /// `Wrapping`'s. `rhs`: what a proof about the right-hand side ranges
    /// over, where one may remove a check.
    fn operator(
        &self,
        spec: &OpSpec,
        arithmetic: Arithmetic,
        konst: bool,
        level: PanicAt,
        rhs: Option<Rhs>,
    ) -> (TokenStream, bool) {
        let plain =
            spec.family == Konsts::Bit || matches!(self.num, Num::Float(_));
        if plain {
            let value = raw_operator(spec);
            return match level.fallible() {
                true => (some(value), false),
                false => (value, false),
            };
        }
        let arithmetic = match konst || spec.kind == OpKind::Unary {
            true => arithmetic.konst(),
            false => arithmetic,
        };
        return match level.fallible() {
            false => (
                self.panicking(arithmetic, spec, rhs),
                arithmetic_panics(arithmetic, spec),
            ),
            true => self.reported(arithmetic, spec, level),
        };
    }

    /// `spec` saturating at the accepted domain's bounds (ADR 0055): the
    /// primitive's `saturating_*`, then clamped to the domain's hull, so
    /// every result is valid at every `panic_at` level. Only a division
    /// can fail, on a zero divisor the domain does not exclude for `rhs`:
    /// it panics as division does (`strict` tests first), or reports no
    /// result where the level checks division. Signed `MIN / -1` is
    /// `saturating_div`'s.
    fn saturated(
        &self,
        spec: &OpSpec,
        rhs: Rhs,
    ) -> Body {
        let method = format_ident!("saturating_{}", spec.method);
        let operand = method_rhs(spec);
        let value = self.clamped_to_domain(quote! { lhs.#method(#operand) });
        let zero = Int::NonNegative(0);
        let zero_free = rhs == Rhs::SameDomain
            && !self.ctx.cfg.visible_value
            && self.saturation.is_some_and(|hulls| {
                return hulls.iter().all(|&(lo, hi)| zero < lo || hi < zero);
            });
        if spec.op != Op::Div || zero_free {
            return Body {
                tokens: value,
                fails: false,
                panics: false,
            };
        }
        if self.ctx.cfg.wide.panic_at.checks_division() {
            return Body {
                tokens: quote! {
                    if rhs == 0 {
                        ::core::option::Option::None
                    }
                    else {
                        ::core::option::Option::Some(#value)
                    }
                },
                fails: true,
                panics: false,
            };
        }
        let tokens = match self.strict() {
            true => {
                let panic = panic_with(&self.message(Failure::Arithmetic));
                quote! {
                    if rhs == 0 {
                        #panic
                    }
                    else {
                        #value
                    }
                }
            }
            false => value,
        };
        return Body {
            tokens,
            fails: false,
            panics: true,
        };
    }

    /// The hull of the accepted domain at each pointer width that
    /// saturating arithmetic clamps into (ADR 0055); `None` where no slot
    /// saturates or there is no domain. The domain must be one interval at
    /// every width, without `valid` callbacks: else an error at the first
    /// callback, or at the domain.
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
        let message = format!(
            "`{}` clamps into the domain, but {cause}",
            ProfileKind::Saturating.name(),
        );
        if let Some(callback) = validation.callbacks.first() {
            return callback.fail(message);
        }
        return match validation.accepted_domain() {
            Some(domain) => domain.span.fail(message),
            None => Span::call_site().fail(message),
        };
    }

    /// `spec` on the raw operands under `arithmetic`, panicking where that
    /// arithmetic does; `enforcement` decides who checks. rustc checks the
    /// raw and wrapping operators, unless `strict` checks first: `int`'s
    /// `checked_*`, a wrapping division's zero divisor, each failing with
    /// `Arithmetic`. `sequential` checks with its own `checked_*`, failing
    /// with `Overflow`; under `lax` only with debug assertions, leaving the
    /// raw operator to rustc otherwise. A check typekin adds goes where a
    /// proof over `rhs` shows it never fails (`check_free`).
    fn panicking(
        &self,
        arithmetic: Arithmetic,
        spec: &OpSpec,
        rhs: Option<Rhs>,
    ) -> TokenStream {
        let value = computed(arithmetic, spec);
        let first =
            |failure| fail_on_none(checked(spec), &self.message(failure));
        let strict = self.strict();
        let checks_first = arithmetic == Arithmetic::Checked
            || (arithmetic == Arithmetic::Primitive && strict);
        let free = match (checks_first, rhs) {
            (true, Some(rhs)) => self.check_free(arithmetic, spec, rhs),
            _ => None,
        };
        if let Some(free) = free {
            return free;
        }
        return match (arithmetic, self.ctx.cfg.wide.enforcement()) {
            (Arithmetic::Checked, Enforcement::Lax) => {
                let checked = first(Failure::Overflow);
                quote! {
                    if ::core::cfg!(debug_assertions) {
                        #checked
                    }
                    else {
                        #value
                    }
                }
            }
            (Arithmetic::Checked, _) => first(Failure::Overflow),
            (Arithmetic::Primitive, _) if strict => first(Failure::Arithmetic),
            (
                Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping,
                _,
            ) if strict && is_division(spec) => {
                let panic = panic_with(&self.message(Failure::Arithmetic));
                quote! {
                    if rhs == 0 {
                        #panic
                    }
                    else {
                        #value
                    }
                }
            }
            _ => value,
        };
    }

    /// `spec` without the check typekin would add first (`strict`'s,
    /// `sequential`'s), where an obligation (ADR 0003 E13) shows it
    /// cannot fail on valid operands, `rhs` ranging as a proof says: the
    /// wrapping operation then computes the exact result (ADR 0003 E13,
    /// E14). A division whose divisor may still be 0 keeps that one test.
    /// Under `unsafe_code = allow`, the proven operation tells LLVM so
    /// (`unproven`). `None` without such a proof.
    fn check_free(
        &self,
        arithmetic: Arithmetic,
        spec: &OpSpec,
        rhs: Rhs,
    ) -> Option<TokenStream> {
        let wrapping = computed(Arithmetic::PrimitiveWrapping, spec);
        let same = rhs == Rhs::SameDomain;
        let signed = matches!(self.num, Num::Int(it) if it.is_signed());
        let zero = |_| Int::NonNegative(0);
        let minus_one = |_| Int::Negative(1);
        return match spec.op {
            Op::Add | Op::Sub | Op::Mul => {
                let op = spec.closure?;
                self.obligation(|it| it.fits(op, rhs))
                    .then(|| self.unproven(spec).unwrap_or(wrapping))
            }
            Op::Neg => self
                .obligation(|it| signed && it.excludes_in(|ty| ty.min))
                .then_some(wrapping),
            Op::Div | Op::Rem => {
                let no_overflow = self.obligation(|it| {
                    return !signed
                        || it.excludes_in(|ty| ty.min)
                        || (same && it.excludes_in(minus_one));
                });
                if !no_overflow {
                    return None;
                }
                if same && self.obligation(|it| it.excludes_in(zero)) {
                    return Some(self.unproven(spec).unwrap_or(wrapping));
                }
                let failure = match arithmetic {
                    Arithmetic::Checked => Failure::Overflow,
                    _ => Failure::Arithmetic,
                };
                let panic = panic_with(&self.message(failure));
                Some(quote! {
                    if rhs == 0 {
                        #panic
                    }
                    else {
                        #wrapping
                    }
                })
            }
            _ => None,
        };
    }

    /// A proven `spec` (no overflow; a divisor neither 0 nor, beside
    /// `MIN`, -1) in the form that tells LLVM so, under `unsafe_code =
    /// allow`: `unchecked_add`/`sub`/`mul` (U3), or the primitive `/` and
    /// `%` after assuming the divisor (U4). Debug builds test the fact
    /// first. `None` under `deny`, or for an operation without such a form.
    fn unproven(
        &self,
        spec: &OpSpec,
    ) -> Option<TokenStream> {
        if !self.ctx.cfg.generates_unsafe(self.num) {
            return None;
        }
        let checked = format_ident!("{}", spec.checked.name());
        let fact = quote! { lhs.#checked(rhs).is_some() };
        let form = match spec.op {
            Op::Add | Op::Sub | Op::Mul => {
                let unchecked = format_ident!("unchecked_{}", spec.method);
                quote! {
                    // SAFETY: a proof (ADR 0003 E13) shows the result fits.
                    unsafe { lhs.#unchecked(rhs) }
                }
            }
            Op::Div | Op::Rem => {
                let operator = spec.token();
                quote! {
                    // SAFETY: a proof (ADR 0003 E14) shows the divisor is
                    // neither 0 nor, beside `MIN`, -1.
                    unsafe { ::core::hint::assert_unchecked(#fact) };
                    lhs #operator rhs
                }
            }
            _ => return None,
        };
        return Some(quote! {
            {
                ::core::debug_assert!(#fact, "typekin proof violated");
                #form
            }
        });
    }

    /// `spec` on the raw operands as an `Option` of the raw result: `None`
    /// where `level` reports a failure instead of panicking; and whether the
    /// expression can still panic. `sequential` always checks; `int` checks
    /// division (zero and `MIN / -1`) from `overflow` and everything at
    /// `nothing`; the wrapping profiles only have division by zero to check.
    /// A failure `level` leaves to panic is `panicking`'s.
    fn reported(
        &self,
        arithmetic: Arithmetic,
        spec: &OpSpec,
        level: PanicAt,
    ) -> (TokenStream, bool) {
        let division = is_division(spec);
        let is_checked = match arithmetic {
            Arithmetic::Checked | Arithmetic::Saturating => true,
            Arithmetic::Primitive => match division {
                true => level.checks_division(),
                false => level.checks_overflow(),
            },
            Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping => {
                false
            }
        };
        if is_checked {
            return (checked(spec), false);
        }
        if division && level.checks_division() {
            let value = some(computed(arithmetic, spec));
            let guarded = quote! {
                if rhs == 0 {
                    ::core::option::Option::None
                }
                else {
                    #value
                }
            };
            return (guarded, false);
        }
        return (
            some(self.panicking(arithmetic, spec, None)),
            arithmetic_panics(arithmetic, spec),
        );
    }

    /// `Step::forward` or `Step::backward` (`direction`; `forward` says
    /// which) on the raw `start` and `count`, as the root profile's
    /// arithmetic overflows, and whether that can panic: `strict` checks
    /// `int`'s first, `lax` checks `sequential`'s only with debug
    /// assertions, and `saturating` stops at the raw type's end.
    fn step_or_panic(
        &self,
        direction: &Ident,
        forward: bool,
    ) -> (TokenStream, bool) {
        let el = &self.el;
        let start = self.storage.extract(quote! { start.0 });
        let step = quote! { <#el as ::core::iter::Step> };
        let primitive = quote! { #step::#direction(#start, count) };
        let checked = format_ident!("{}_checked", direction);
        let first = |failure| {
            return fail_on_none(
                quote! { #step::#checked(#start, count) },
                &self.message(failure),
            );
        };
        let arithmetic = self.ctx.cfg.profile.arithmetic();
        return match (arithmetic, self.ctx.cfg.wide.enforcement()) {
            (
                Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping,
                _,
            ) => {
                let overflowing = format_ident!("{}_overflowing", direction);
                (quote! { #step::#overflowing(#start, count).0 }, false)
            }
            (Arithmetic::Saturating, _) => {
                let end = match forward {
                    true => quote! { #el::MAX },
                    false => quote! { #el::MIN },
                };
                let tokens = quote! {
                    match #step::#checked(#start, count) {
                        ::core::option::Option::Some(value) => value,
                        ::core::option::Option::None => #end,
                    }
                };
                (tokens, false)
            }
            (Arithmetic::Primitive, Enforcement::Strict) => {
                (first(Failure::Arithmetic), true)
            }
            (Arithmetic::Primitive, _) => (primitive, true),
            (Arithmetic::Checked, Enforcement::Lax) => {
                let checked = first(Failure::Overflow);
                let tokens = quote! {
                    if ::core::cfg!(debug_assertions) {
                        #checked
                    }
                    else {
                        #primitive
                    }
                };
                (tokens, true)
            }
            (Arithmetic::Checked, _) => (first(Failure::Overflow), true),
        };
    }

    /// The call of a forward's primitive function. Where it panics,
    /// `strict` tests first as its row says (`Panics`), failing with
    /// `Arithmetic`: through its checked twin where this wrapper has one, a
    /// zero `rhs`, an amount `n` past the width; unless the domain shows
    /// that valid values never reach the panic (`relieved`).
    fn forward_call(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
    ) -> TokenStream {
        let call = self.core_fwd_call(row, flag);
        if !self.strict() {
            return call;
        }
        if self.relieved(row) {
            return match row.relief {
                Relief::NotMin(wrapping) => {
                    self.core_fwd_call_of(row, flag, wrapping)
                }
                _ => call,
            };
        }
        let message = self.message(Failure::Arithmetic);
        let panic = panic_with(&message);
        let test_first = |test: TokenStream| {
            return quote! {
                if #test {
                    #panic
                }
                else {
                    #call
                }
            };
        };
        return match row.panics {
            Panics::Never | Panics::Unchecked => call,
            Panics::Twin(twin) => match self.has_primitive(twin) {
                true => fail_on_none(
                    self.core_fwd_call_of(row, flag, twin),
                    &message,
                ),
                false => call,
            },
            Panics::RhsZero => {
                let get_raw = &self.ctx.get_raw;
                test_first(quote! { #get_raw(rhs) == 0 })
            }
            Panics::AmountPastBits => {
                let el = &self.el;
                test_first(quote! { n >= #el::BITS })
            }
        };
    }

    /// The domain shows that the primitive function of `row` never panics
    /// on valid values (ADR 0003 E14).
    fn relieved(
        &self,
        row: &CoreFwd,
    ) -> bool {
        let half = |ty: IntTy| Int::NonNegative(1 << (ty.bits - 1));
        return match (row.panics, row.relief) {
            (Panics::RhsZero, _) => {
                self.obligation(|it| it.excludes_in(|_| Int::NonNegative(0)))
            }
            (Panics::Twin(_), Relief::AtLeast(least)) => {
                self.obligation(|it| {
                    let least = Int::NonNegative(u128::from(least));
                    return it.within(|_| least, |ty| ty.max);
                })
            }
            (Panics::Twin(_), Relief::NotMin(_)) => {
                self.obligation(|it| it.excludes_in(|ty| ty.min))
            }
            (Panics::Twin(_), Relief::HalfRange) => {
                self.obligation(|it| it.within(|ty| ty.min, half))
            }
            _ => false,
        };
    }

    /// A forward's call as an `Option` of its raw result, for its
    /// generated checked form: `None` where the primitive function would
    /// panic (a zero `rhs`, an amount `n` past the width), at every
    /// `enforcement`.
    fn checked_forward_call(
        &self,
        row: &CoreFwd,
        flag: IntegralFlag,
    ) -> TokenStream {
        let value = some(self.core_fwd_call(row, flag));
        let none_if = |test: TokenStream| {
            return quote! {
                if #test {
                    ::core::option::Option::None
                }
                else {
                    #value
                }
            };
        };
        return match row.panics {
            Panics::Never => value.clone(),
            Panics::RhsZero => {
                let get_raw = &self.ctx.get_raw;
                none_if(quote! { #get_raw(rhs) == 0 })
            }
            Panics::AmountPastBits => {
                let el = &self.el;
                none_if(quote! { n >= #el::BITS })
            }
            Panics::Twin(_) | Panics::Unchecked => {
                unreachable!(
                    "a twin or an unchecked panic has no generated form"
                )
            }
        };
    }
}

fn some(value: TokenStream) -> TokenStream {
    return quote! { ::core::option::Option::Some(#value) };
}

/// Whether `spec` divides: `/` and `%`, which fail on a zero divisor and
/// on `MIN / -1`.
fn is_division(spec: &OpSpec) -> bool {
    return matches!(spec.op, Op::Div | Op::Rem);
}

/// The right-hand argument of the primitive's `wrapping_*` and `checked_*`
/// methods: a shift amount is a `u32` there, and a unary operator takes
/// none.
fn method_rhs(spec: &OpSpec) -> TokenStream {
    return match spec.kind {
        OpKind::Shift => quote! { rhs as u32 },
        OpKind::Unary => TokenStream::new(),
        OpKind::Arith | OpKind::Bitwise => quote! { rhs },
    };
}

/// The raw operator on the raw operands, as Rust defines it.
fn raw_operator(spec: &OpSpec) -> TokenStream {
    let symbol = spec.token();
    return match spec.kind == OpKind::Unary {
        true => quote! { #symbol lhs },
        false => quote! { lhs #symbol rhs },
    };
}

/// `spec` on the raw operands as `arithmetic` computes it with rustc's
/// checks alone: the raw operator (also `sequential`'s, whose own check is
/// `checked`'s), or a wrapping one.
fn computed(
    arithmetic: Arithmetic,
    spec: &OpSpec,
) -> TokenStream {
    let symbol = spec.token();
    return match arithmetic {
        Arithmetic::Primitive | Arithmetic::Checked => raw_operator(spec),
        Arithmetic::PrimitiveWrapping => {
            let method = format_ident!("wrapping_{}", spec.method);
            let rhs = method_rhs(spec);
            quote! { lhs.#method(#rhs) }
        }
        Arithmetic::Saturating => {
            let method = format_ident!("saturating_{}", spec.method);
            let rhs = method_rhs(spec);
            quote! { lhs.#method(#rhs) }
        }
        Arithmetic::WrapperWrapping => {
            let rhs = match spec.kind == OpKind::Shift {
                true => quote! { rhs },
                false => quote! { ::core::num::Wrapping(rhs) },
            };
            quote! {
                (
                    ::core::num::Wrapping(lhs)
                        #symbol #rhs
                ).0
            }
        }
    };
}

/// Whether `panicking`'s expression can panic for an integer operator that
/// is not a bit operator: rustc checks the raw operator (overflow, a zero
/// divisor, the shift amount), the wrapping arithmetics still divide by
/// zero, and `sequential` panics on overflow itself. `strict` panics in
/// the same places, first.
pub(crate) fn arithmetic_panics(
    arithmetic: Arithmetic,
    spec: &OpSpec,
) -> bool {
    return match arithmetic {
        Arithmetic::Primitive | Arithmetic::Checked => true,
        Arithmetic::PrimitiveWrapping
        | Arithmetic::WrapperWrapping
        | Arithmetic::Saturating => is_division(spec),
    };
}

/// `checked_{method}` of the raw operands; a shift amount past `u32` is
/// `None` rather than truncated.
fn checked(spec: &OpSpec) -> TokenStream {
    let method = format_ident!("checked_{}", spec.method);
    let rhs = method_rhs(spec);
    let call = quote! { lhs.#method(#rhs) };
    return match spec.kind == OpKind::Shift {
        true => quote! {
            if rhs > u32::MAX as usize {
                ::core::option::Option::None
            }
            else {
                #call
            }
        },
        false => call,
    };
}
