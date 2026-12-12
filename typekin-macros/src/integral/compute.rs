use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};

use crate::domain::closure::Rhs;
use crate::domain::within::Opaque;
use crate::integral::cfg::{
    PanicAt,
    Translation,
};
use crate::integral::flags::IntegralFlag;
use crate::integral::maker::Maker;
use crate::integral::profile::{
    Arithmetic,
    ProfileKind,
    Slot,
};
use crate::zmachinery::zz_forward::{
    CoreFwd,
    Panics,
    Ret,
};
use crate::zmachinery::zz_lib::{
    Failure,
    Konsts,
    Named as _,
    fail_on_none,
    panic_with,
};
use crate::zmachinery::zz_values::{
    Int,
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
    /// `Sum` or `Product` of `items`, an iterator of raw values: `spec`
    /// (`+` or `*`) folded from the first item, which is what `core`
    /// computes for floats, and `+0.0` or `1.0` for no items (`core`'s
    /// empty float sum is `-0.0`).
    Fold {
        spec: &'a OpSpec,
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
    /// type's end (`forward`: its maximum). Where `checked` would report
    /// that overflow, `range` is rejected (`Cfg::settle`).
    StepOrPanic { direction: &'a Ident, forward: bool },
    /// `next`, or `saturating_next`, which keeps `self` where `next`
    /// fails: the raw `lhs` plus `rhs`, which the form binds to one.
    Next { saturating: bool },
}

/// An operation on the raw values.
pub(crate) struct Body {
    /// The raw result, an expression of the raw operands (`lhs` and `rhs`;
    /// a step's `start` and `count`; those its `OpRef` names). At
    /// `checked` an operator's is an `Option` of that result:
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
    /// panic. An operator follows its slot's arithmetic. Without `checked`
    /// it panics as that arithmetic does, and its result fails unless the
    /// type is unvalidated, a proof shows the result valid, or the slot
    /// produces its output from the raw result, which no `Self` validates.
    /// Under `checked` every operator reports through `_or_err` (a raw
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
                tokens: self.core_fwd_call(row, flag),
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
            OpRef::Fold { spec, items } => {
                let symbol = spec.token();
                let empty = match spec.op {
                    Op::Add => quote! { 0.0 },
                    Op::Mul => quote! { 1.0 },
                    _ => unreachable!("only `+` and `*` fold"),
                };
                Body {
                    tokens: quote! {
                        {
                            let mut __items = #items;
                            match __items.next() {
                                ::core::option::Option::Some(__first) => __items
                                    .fold(__first, |__folded, __it| __folded #symbol __it),
                                ::core::option::Option::None => #empty,
                            }
                        }
                    },
                    fails: level.fallible() || validated,
                    panics: false,
                }
            }
            OpRef::FoldStep { spec, item } => {
                // `Self` is not the target where a fold takes steps.
                let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
                let symbol = spec.token();
                Body {
                    tokens: quote! {
                        #raw_fn(__folded) #symbol #raw_fn(#item)
                    },
                    fails: level.fallible() || validated,
                    panics: false,
                }
            }
            OpRef::Step(method) => {
                let start = self.storage.extract(quote! { __start.0 });
                Body {
                    tokens: quote! {
                        <#el as ::core::iter::Step>::#method(#start, __count)
                    },
                    fails: validated,
                    panics: false,
                }
            }
            OpRef::StepOrPanic { direction, forward } => {
                let (tokens, panics) = self.step_or_panic(direction, forward);
                Body {
                    tokens,
                    fails: validated && self.saturation.is_none(),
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

    /// Whether a forward's result can fail: a validated `Self` (also in an
    /// `Option` or a tuple) unless the row is closed, and, where `level`
    /// checks such input, a row whose primitive function panics (`ilog*`),
    /// which then has no result. A raw result is never invalid, and an
    /// unvalidated `Self` is not either, with or without `checked`.
    fn forward_fails(
        &self,
        row: &CoreFwd,
        level: PanicAt,
    ) -> bool {
        let invalid = match row.ret {
            Ret::Raw(_) => false,
            Ret::Wrap | Ret::Opt | Ret::Pair(..) => {
                self.ctx.cfg.validation.has_validation()
                    && !self.core_fwd_closed(row)
            }
        };
        return invalid || (level.fallible() && row.panics != Panics::Never);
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

    /// `spec` saturating at the accepted domain's bounds (ADR 0016): the
    /// primitive's `saturating_*`, then clamped to the domain's hull, so
    /// every result is valid at with and without `checked`. Only a division
    /// can fail, on a zero divisor the domain does not exclude for `rhs`:
    /// it panics as division does, or reports no result where the level
    /// checks division. Signed `MIN / -1` is `saturating_div`'s.
    fn saturated(
        &self,
        spec: &OpSpec,
        rhs: Rhs,
    ) -> Body {
        let method = format_ident!("saturating_{}", spec.method);
        let operand = method_rhs(spec);
        let value = self.clamped_to_domain(quote! { __lhs.#method(#operand) });
        let zero = Int::NonNegative(0);
        let zero_free = rhs == Rhs::SameDomain
            && self.ctx.cfg.owns_value()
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
        if self.ctx.cfg.wide.panic_at.fallible() {
            return Body {
                tokens: quote! {
                    if __rhs == 0 {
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
        return Body {
            tokens: value,
            fails: false,
            panics: true,
        };
    }

    /// The hull of the accepted domain at each pointer width that
    /// saturating arithmetic clamps into (ADR 0016); `None` where no slot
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
        return validation.fail_at(format!(
            "`{}` clamps into the domain, but {cause}",
            ProfileKind::Saturating.name(),
        ));
    }

    /// `spec` on the raw operands under `arithmetic`, panicking where that
    /// arithmetic does. rustc checks the raw and wrapping operators;
    /// `sequential` checks with its own `checked_*`, failing with
    /// `DivisionByZero` on a zero divisor and `Overflow` otherwise
    /// (`MIN / -1` included), except where a proof over `rhs` shows that
    /// check never fails (`check_free`).
    fn panicking(
        &self,
        arithmetic: Arithmetic,
        spec: &OpSpec,
        rhs: Option<Rhs>,
    ) -> TokenStream {
        if arithmetic != Arithmetic::Checked {
            return computed(arithmetic, spec);
        }
        if let Some(rhs) = rhs
            && let Some(free) = self.check_free(spec, rhs)
        {
            return free;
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
                ::core::option::Option::Some(__value) => __value,
                ::core::option::Option::None if __rhs == 0 => {
                    #zero
                }
                ::core::option::Option::None => {
                    #overflow
                }
            }
        };
    }

    /// Whether `slot`'s operator drops `sequential`'s check by a proof
    /// (`check_free`): its body is then the domain's.
    pub(crate) fn has_check_free(
        &self,
        spec: &OpSpec,
        slot: &Slot,
    ) -> bool {
        return slot.arithmetic == Arithmetic::Checked
            && !self.ctx.cfg.wide.panic_at.fallible()
            && self.check_free(spec, Self::slot_rhs(spec, slot)).is_some();
    }

    /// `spec` without `sequential`'s check, where an obligation (ADR 0005
    /// E13) shows it cannot fail on valid operands, `rhs` ranging as a
    /// proof says: the wrapping operation then computes the exact result.
    /// `sequential` has no division to prove. Under `unsafe_code = allow`,
    /// the proven operation tells LLVM so (`unproven`). `None` without such
    /// a proof.
    fn check_free(
        &self,
        spec: &OpSpec,
        rhs: Rhs,
    ) -> Option<TokenStream> {
        let wrapping = computed(Arithmetic::PrimitiveWrapping, spec);
        let signed = matches!(self.num, Num::Int(it) if it.is_signed());
        return match spec.op {
            Op::Add | Op::Sub | Op::Mul => {
                let op = spec.closure?;
                self.obligation(|it| it.fits(op, rhs))
                    .then(|| self.unproven(spec).unwrap_or(wrapping))
            }
            Op::Neg => self
                .obligation(|it| signed && it.excludes_in(|ty| ty.min))
                .then_some(wrapping),
            _ => None,
        };
    }

    /// A proven `spec` (no overflow) in the form that tells LLVM so, under
    /// `unsafe_code = allow`: `unchecked_add`/`sub`/`mul` (U3). The proof
    /// holds of valid operands only, so the wrapper must own its value field
    /// (`Cfg::owns_value`). Debug builds test the fact first. `None` under
    /// `deny`, for a visible field, or for an operation without such a
    /// form.
    fn unproven(
        &self,
        spec: &OpSpec,
    ) -> Option<TokenStream> {
        let cfg = &self.ctx.cfg;
        if !cfg.generates_unsafe(self.num) || !cfg.owns_value() {
            return None;
        }
        let checked = format_ident!("{}", spec.checked.name());
        let fact = quote! { __lhs.#checked(__rhs).is_some() };
        let form = match spec.op {
            Op::Add | Op::Sub | Op::Mul => {
                let unchecked = format_ident!("unchecked_{}", spec.method);
                let call = crate::zmachinery::zz_lib::unsafe_block(
                    self.target.ident.span(),
                    quote! { __lhs.#unchecked(__rhs) },
                );
                quote! {
                    // SAFETY: a proof (ADR 0005 E13) shows the result fits.
                    #call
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
    /// division (zero and `MIN / -1`) and overflow at `nothing`; the wrapping
    /// profiles only have division by zero to check. A failure `level` leaves
    /// to panic is `panicking`'s.
    fn reported(
        &self,
        arithmetic: Arithmetic,
        spec: &OpSpec,
        level: PanicAt,
    ) -> (TokenStream, bool) {
        let division = is_division(spec);
        let is_checked = match arithmetic {
            Arithmetic::Checked | Arithmetic::Saturating => true,
            Arithmetic::Primitive => level.fallible(),
            Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping => {
                false
            }
        };
        if is_checked {
            return (checked(spec), false);
        }
        if division && level.fallible() {
            let value = some(computed(arithmetic, spec));
            let guarded = quote! {
                if __rhs == 0 {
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
    /// arithmetic overflows, and whether that can panic: `sequential`
    /// checks first, and `saturating` stops at the raw type's end.
    fn step_or_panic(
        &self,
        direction: &Ident,
        forward: bool,
    ) -> (TokenStream, bool) {
        let el = &self.el;
        let start = self.storage.extract(quote! { __start.0 });
        let step = quote! { <#el as ::core::iter::Step> };
        let checked = format_ident!("{}_checked", direction);
        return match self.ctx.cfg.profile.arithmetic() {
            Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping => {
                let overflowing = format_ident!("{}_overflowing", direction);
                (quote! { #step::#overflowing(#start, __count).0 }, false)
            }
            Arithmetic::Saturating => {
                let end = match forward {
                    true => quote! { #el::MAX },
                    false => quote! { #el::MIN },
                };
                let tokens = self.clamped_to_domain(quote! {
                    match #step::#checked(#start, __count) {
                        ::core::option::Option::Some(__value) => __value,
                        ::core::option::Option::None => #end,
                    }
                });
                (tokens, false)
            }
            Arithmetic::Primitive => {
                (quote! { #step::#direction(#start, __count) }, true)
            }
            Arithmetic::Checked => {
                let tokens = fail_on_none(
                    quote! { #step::#checked(#start, __count) },
                    &self.message(Failure::Overflow),
                );
                (tokens, true)
            }
        };
    }

    /// A forward's call as an `Option` of its raw result, for its
    /// generated checked form: `None` where the primitive function would
    /// panic (a zero `rhs`, an amount `n` past the width).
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
                let raw_fn = &self.ctx.raw_fn;
                none_if(quote! { #raw_fn(__rhs) == 0 })
            }
            Panics::AmountPastBits => {
                let el = &self.el;
                none_if(quote! { __n >= #el::BITS })
            }
            Panics::Unchecked => {
                unreachable!("an unchecked panic has no generated form")
            }
        };
    }
}

fn some(value: TokenStream) -> TokenStream {
    return quote! { ::core::option::Option::Some(#value) };
}

/// Whether `spec` divides: `/` and `%`, which fail on a zero divisor and
/// on `MIN / -1`.
pub(crate) fn is_division(spec: &OpSpec) -> bool {
    return matches!(spec.op, Op::Div | Op::Rem);
}

/// The right-hand argument of the primitive's `wrapping_*` and `checked_*`
/// methods: a shift amount is a `u32` there, and a unary operator takes
/// none.
fn method_rhs(spec: &OpSpec) -> TokenStream {
    return match spec.kind {
        OpKind::Shift => quote! { __rhs as ::core::primitive::u32 },
        OpKind::Unary => TokenStream::new(),
        OpKind::Arith | OpKind::Bitwise => quote! { __rhs },
    };
}

/// The raw operator on the raw operands, as Rust defines it.
pub(crate) fn raw_operator(spec: &OpSpec) -> TokenStream {
    let symbol = spec.token();
    return match spec.kind == OpKind::Unary {
        true => quote! { #symbol __lhs },
        false => quote! { __lhs #symbol __rhs },
    };
}

/// `spec` on the raw operands as `arithmetic` computes it with rustc's
/// checks alone: the raw operator (also `sequential`'s, whose own check is
/// `checked`'s), or a wrapping one.
pub(crate) fn computed(
    arithmetic: Arithmetic,
    spec: &OpSpec,
) -> TokenStream {
    let symbol = spec.token();
    return match arithmetic {
        Arithmetic::Primitive | Arithmetic::Checked => raw_operator(spec),
        Arithmetic::PrimitiveWrapping => {
            let method = format_ident!("wrapping_{}", spec.method);
            let rhs = method_rhs(spec);
            quote! { __lhs.#method(#rhs) }
        }
        Arithmetic::Saturating => {
            let method = format_ident!("saturating_{}", spec.method);
            let rhs = method_rhs(spec);
            quote! { __lhs.#method(#rhs) }
        }
        Arithmetic::WrapperWrapping => {
            let rhs = match spec.kind == OpKind::Shift {
                true => quote! { __rhs },
                false => quote! { ::core::num::Wrapping(__rhs) },
            };
            quote! {
                (
                    ::core::num::Wrapping(__lhs)
                        #symbol #rhs
                ).0
            }
        }
    };
}

/// Whether `panicking`'s expression can panic for an integer operator that
/// is not a bit operator: rustc checks the raw operator (overflow, a zero
/// divisor, the shift amount), the wrapping arithmetics still divide by
/// zero, and `sequential` panics on overflow itself.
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
pub(crate) fn checked(spec: &OpSpec) -> TokenStream {
    let method = format_ident!("checked_{}", spec.method);
    let rhs = method_rhs(spec);
    let call = quote! { __lhs.#method(#rhs) };
    return match spec.kind == OpKind::Shift {
        true => quote! {
            if __rhs > ::core::primitive::u32::MAX as ::core::primitive::usize {
                ::core::option::Option::None
            }
            else {
                #call
            }
        },
        false => call,
    };
}
