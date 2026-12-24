//! The `core` forwards as rows: every generated function that calls the
//! primitive function of its own name. `integral::forward` builds the
//! functions from the rows; `domain` typing (`domain::int`,
//! `domain::float`) reads which of them an expression may apply.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use typekin_proof::closure::{
    IntOp,
    Operand,
    Policy,
};

use crate::domain::closure::is_shift;
use crate::domain::int::LensKind;
use crate::zmachinery::lib::{
    Konsts,
    ValidationCfg,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::values::{
    F,
    FnName,
    N,
    Num,
};

/// One of the forward tables, by name: rows are compared within a table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Table {
    CoreBits,
    CoreBytes,
    CoreMath,
    CoreWrapping,
    CoreSaturating,
    CoreOverflowing,
    CoreStrict,
    CoreFloat,
    CoreAscii,
    FloatMath,
}

impl Table {
    pub(crate) fn rows(self) -> &'static [CoreFwd] {
        return match self {
            Self::CoreBits => CORE_BITS,
            Self::CoreBytes => CORE_BYTES,
            Self::CoreMath => CORE_MATH,
            Self::CoreWrapping => CORE_WRAPPING,
            Self::CoreSaturating => CORE_SATURATING,
            Self::CoreOverflowing => CORE_OVERFLOWING,
            Self::CoreStrict => CORE_STRICT,
            Self::CoreFloat => CORE_FLOAT,
            Self::CoreAscii => CORE_ASCII,
            Self::FloatMath => FLOAT_MATH,
        };
    }
}

/// A generated function forwarding to the primitive function of the same
/// name.
pub(crate) struct CoreFwd {
    pub(crate) name: FnName,
    pub(crate) recv: Recv,
    /// The parameters after the receiver.
    pub(crate) args: &'static [Arg],
    pub(crate) ret: Ret,
    pub(crate) konst: FwdKonst,
    pub(crate) when: When,
    /// The closure-proof question; `None`: never proven.
    pub(crate) proof: Option<(IntOp, Policy)>,
    /// The domain shape that makes the result valid without a proof.
    pub(crate) structural: Option<Structural>,
    pub(crate) panics: Panics,
    pub(crate) lens: InDomain,
    /// The forward's checked form.
    pub(crate) checked: CheckedForm,
}

impl CoreFwd {
    /// The row of `rows` named `function`.
    pub(crate) fn of(
        rows: &'static [CoreFwd],
        function: FnName,
    ) -> Option<&'static CoreFwd> {
        return rows.iter().find(|it| it.name == function);
    }

    /// The right-hand side of the row's closure question; a row with a
    /// proof takes at most one argument.
    pub(crate) fn rhs(&self) -> Operand {
        let rhs = match self.args {
            [] => Operand::Unary,
            [Arg::Wrapped(_)] => Operand::Valid,
            _ => Operand::Amount,
        };
        // Shifts have evidence for an amount only (`domain::closure`).
        debug_assert!(
            rhs == Operand::Amount
                || self.proof.is_none_or(|(op, _)| !is_shift(op)),
            "a shift row takes an amount",
        );
        return rhs;
    }

    /// The parameters after the receiver, each a name and a type: `Self`,
    /// `&Self`, or a type passed through, as `plain` writes it.
    pub(crate) fn params(
        &self,
        plain: impl Fn(Plain) -> TokenStream,
    ) -> Vec<(Ident, TokenStream)> {
        return self
            .args
            .iter()
            .map(|it| {
                return match *it {
                    Arg::Wrapped(name) => {
                        (format_ident!("{name}"), quote! { Self })
                    }
                    Arg::Ref(name) => {
                        (format_ident!("{name}"), quote! { &Self })
                    }
                    Arg::Plain(name, ty) => {
                        (format_ident!("{name}"), plain(ty))
                    }
                };
            })
            .collect();
    }
}

/// The functions of `rows` a `domain` applies as lenses, or those it tests
/// as predicates, in table order: domain diagnostics list them so.
pub(crate) fn domain_functions(
    rows: &[CoreFwd],
    predicates: bool,
) -> Vec<FnName> {
    return rows
        .iter()
        .filter(|it| match it.lens {
            InDomain::No => false,
            InDomain::Int(_) | InDomain::Float => !predicates,
            InDomain::Predicate => predicates,
        })
        .map(|it| it.name)
        .collect();
}

/// What a forward is called on.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Recv {
    /// `self`.
    Value,
    /// `&self`.
    Ref,
    /// Nothing: an associated function, calling the primitive's.
    Assoc,
}

impl Recv {
    /// The receiver as a signature declares it; none for `Assoc`.
    pub(crate) fn receiver(self) -> Option<TokenStream> {
        return match self {
            Self::Value => Some(quote! { self }),
            Self::Ref => Some(quote! { &self }),
            Self::Assoc => None,
        };
    }
}

/// A parameter after the receiver.
#[derive(Clone, Copy)]
pub(crate) enum Arg {
    /// `name: Self`, passed on as its raw value.
    Wrapped(&'static str),
    /// `name: &Self`, passed on as a reference to its raw value.
    Ref(&'static str),
    /// `name: ty`, passed on as it is.
    Plain(&'static str, Plain),
}

/// A type other than the typekin type: its values pass through unvalidated.
#[derive(Clone, Copy)]
pub(crate) enum Plain {
    Bool,
    U32,
    I32,
    OptionU32,
    /// `[u8; size_of::<el>()]`.
    Bytes,
    /// The unsigned primitive of the same width: an integer's unsigned
    /// counterpart (itself when unsigned), a float's bits.
    Unsigned,
    /// The signed primitive of the same width.
    Signed,
    /// `::core::num::FpCategory`.
    Category,
    /// `::core::cmp::Ordering`.
    Ordering,
    /// `::core::ascii::EscapeDefault`, an iterator.
    AsciiEscape,
}

impl Plain {
    /// The type where every primitive has the same; `None` for those that
    /// follow the primitive: `Unsigned`, `Signed`, `Bytes`.
    pub(crate) fn fixed(self) -> Option<TokenStream> {
        return match self {
            Self::Bool => Some(quote! { ::core::primitive::bool }),
            Self::U32 => Some(quote! { ::core::primitive::u32 }),
            Self::I32 => Some(quote! { ::core::primitive::i32 }),
            Self::OptionU32 => {
                Some(quote! { ::core::option::Option<::core::primitive::u32> })
            }
            Self::Category => Some(quote! { ::core::num::FpCategory }),
            Self::Ordering => Some(quote! { ::core::cmp::Ordering }),
            Self::AsciiEscape => Some(quote! { ::core::ascii::EscapeDefault }),
            Self::Unsigned | Self::Signed | Self::Bytes => None,
        };
    }

    /// The type for the primitive `prim`.
    pub(crate) fn concrete(
        self,
        prim: Num,
    ) -> TokenStream {
        if let Some(fixed) = self.fixed() {
            return fixed;
        }
        let ty = match (self, prim) {
            (Self::Unsigned, Num::Int(int)) => int.unsigned(),
            (Self::Unsigned, Num::Float(F::F032)) => N::U032,
            (Self::Unsigned, Num::Float(F::F064)) => N::U064,
            (Self::Signed, Num::Int(int)) => int.signed(),
            (Self::Signed, Num::Float(_)) => {
                unreachable!("no float row names a signed type")
            }
            _ => {
                return quote! { [::core::primitive::u8; ::core::mem::size_of::<#prim>()] };
            }
        };
        return quote! { #ty };
    }
}

/// What a forward returns.
#[derive(Clone, Copy)]
pub(crate) enum Ret {
    /// The primitive function's result as it is.
    Raw(Plain),
    /// `Self`: the validated result.
    Wrap,
    /// `Option<Self>`: `None` from the primitive function, or for an
    /// invalid value.
    Opt,
    /// A tuple of two results, at least one a validated `Self`.
    Pair(RetEl, RetEl),
}

impl Ret {
    /// The output type, a type passed through as `plain` writes it.
    pub(crate) fn output(
        self,
        plain: impl Fn(Plain) -> TokenStream,
    ) -> TokenStream {
        let el = |it: RetEl| match it {
            RetEl::Wrap(_) => quote! { Self },
            RetEl::Bool(_) => quote! { ::core::primitive::bool },
        };
        return match self {
            Self::Raw(it) => plain(it),
            Self::Wrap => quote! { Self },
            Self::Opt => quote! { ::core::option::Option<Self> },
            Self::Pair(first, second) => {
                let (first, second) = (el(first), el(second));
                quote! { (#first, #second) }
            }
        };
    }
}

/// One result of a `Ret::Pair`, with the name the generated code binds it
/// to.
#[derive(Clone, Copy)]
pub(crate) enum RetEl {
    /// A validated `Self`.
    Wrap(&'static str),
    /// A `bool`, passed through.
    Bool(&'static str),
}

/// Whether a forward is `const`.
#[derive(Clone, Copy)]
pub(crate) enum FwdKonst {
    /// Whatever the constness settings.
    Always,
    /// By `konst_core_int` or `konst_core_float`.
    Setting,
    /// In addition to the family, the primitive needs this capability.
    Requires(Konsts),
    /// The primitive function is not `const`.
    Never,
}

impl CoreFwd {
    /// The facet's const row traits cover the baseline primitives. Gated
    /// primitives exist only in its nightly module. For a stable method
    /// with a later const requirement, keep the trait callable at runtime
    /// and provide the constant call inherently.
    pub(crate) fn const_trait(&self) -> bool {
        return match self.konst {
            FwdKonst::Always | FwdKonst::Setting => true,
            FwdKonst::Requires(_) => matches!(self.when.gate, Gate::Nightly),
            FwdKonst::Never => false,
        };
    }
}

/// When a forward is generated, beyond the flag of its table.
#[derive(Clone, Copy)]
pub(crate) struct When {
    pub(crate) sign: Sign,
    pub(crate) gate: Gate,
}

/// The integer signs a forward exists for.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Sign {
    Any,
    Signed,
    Unsigned,
}

/// A setting a forward depends on.
#[derive(Clone, Copy)]
pub(crate) enum Gate {
    Always,
    /// Only with `with = nightly`: the primitive function is newer than
    /// `rust-version`.
    Nightly,
    /// Only with `math = std`: `::core::fNN::math` lacks the function.
    Std,
    /// Only without `Ord`, whose `min`, `max`, and `clamp` select valid
    /// values and need no validation.
    Unordered,
}

/// A domain shape that makes an operation closed without a closure proof.
#[derive(Clone, Copy)]
pub(crate) enum Structural {
    /// The `-` operator on a symmetric domain.
    Neg,
    /// Plain `abs`.
    Abs,
    /// `signum`.
    Signum,
    /// A float `min`, `max`, or `clamp`, which select an operand.
    Select,
}

impl Structural {
    pub(crate) fn closed(
        self,
        validation: &ValidationCfg,
    ) -> bool {
        return match self {
            Self::Neg => validation.neg_closed(),
            Self::Abs => validation.abs_closed(),
            Self::Signum => validation.signum_closed(),
            Self::Select => validation.select_closed(),
        };
    }
}

/// Whether the primitive function itself panics. A forward that can panic
/// reports its caller, and `checked` leaves one out that would have to: it
/// asks that only of a raw result, since under it a validated `Self` is
/// left out anyway.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Panics {
    Never,
    /// On some inputs, which nothing generated tests: `ilog2` on a
    /// non-positive value, `pow` or `strict_add` overflowing, a float
    /// `clamp`'s bounds out of order.
    Unchecked,
    /// On a zero `rhs` only: the wrapping, overflowing and saturating
    /// divisions, `div_ceil`.
    RhsZero,
    /// On an amount `n` of at least `BITS`: the funnel shifts.
    AmountPastBits,
}

/// How a `domain` expression may use a forwarded function.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum InDomain {
    No,
    /// An integer lens (`abs in ..=3`), read as its `LensKind`.
    Int(LensKind),
    /// A float lens.
    Float,
    /// A test by itself: `is_nan`, `!is_nan`.
    Predicate,
}

/// A forward's checked form (`checked_*`, returning `Option<Self>`), for
/// every form that can fail before proofs and, with `checked_all`, every
/// other one.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum CheckedForm {
    /// None: the result is not a validated `Self` or already an `Option`
    /// or a tuple, the forward is a constructor (`try_` names those), or it
    /// is `strict_*`, or a float `clamp`, whose bounds panic.
    None,
    /// Another row, named as in core: `checked_pow` for `pow`.
    Row,
    /// `checked_{name}`, generated: core has none.
    Generated,
}

const UNARY: &[Arg] = &[];
const BYTES: &[Arg] = &[Arg::Plain("bytes", Plain::Bytes)];

/// `fn name(self, args) -> ret`, `const` by the settings.
const fn row(
    name: FnName,
    ret: Ret,
    args: &'static [Arg],
) -> CoreFwd {
    return CoreFwd {
        name,
        recv: Recv::Value,
        args,
        ret,
        konst: FwdKonst::Setting,
        when: When {
            sign: Sign::Any,
            gate: Gate::Always,
        },
        proof: None,
        structural: None,
        panics: Panics::Never,
        lens: InDomain::No,
        checked: match ret {
            Ret::Wrap => CheckedForm::Generated,
            Ret::Raw(_) | Ret::Opt | Ret::Pair(..) => CheckedForm::None,
        },
    };
}

/// `const fn name(self) -> out`, whatever the constness settings.
const fn read(
    name: FnName,
    out: Plain,
) -> CoreFwd {
    return CoreFwd {
        konst: FwdKonst::Always,
        ..row(name, Ret::Raw(out), UNARY)
    };
}

/// A validated result, proven when `op` under `policy` is closed.
const fn proven(
    name: FnName,
    ret: Ret,
    args: &'static [Arg],
    op: IntOp,
    policy: Policy,
) -> CoreFwd {
    return CoreFwd {
        proof: Some((op, policy)),
        ..row(name, ret, args)
    };
}

/// An associated function building a value from the primitive's: a
/// constructor, which has no checked form.
const fn from(
    name: FnName,
    args: &'static [Arg],
) -> CoreFwd {
    return CoreFwd {
        recv: Recv::Assoc,
        checked: CheckedForm::None,
        ..row(name, Ret::Wrap, args)
    };
}

/// A `float_math` function only `math = std` has; none of them is `const`.
const fn std_only(
    name: FnName,
    ret: Ret,
    args: &'static [Arg],
) -> CoreFwd {
    return gated(Gate::Std, not_const(row(name, ret, args)));
}

const fn signed(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        when: When {
            sign: Sign::Signed,
            ..it.when
        },
        ..it
    };
}

const fn unsigned(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        when: When {
            sign: Sign::Unsigned,
            ..it.when
        },
        ..it
    };
}

const fn gated(
    gate: Gate,
    it: CoreFwd,
) -> CoreFwd {
    return CoreFwd {
        when: When { gate, ..it.when },
        ..it
    };
}

const fn requires(
    group: Konsts,
    it: CoreFwd,
) -> CoreFwd {
    return CoreFwd {
        konst: FwdKonst::Requires(group),
        ..it
    };
}

const fn not_const(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        konst: FwdKonst::Never,
        ..it
    };
}

const fn lens(
    lens: InDomain,
    it: CoreFwd,
) -> CoreFwd {
    return CoreFwd { lens, ..it };
}

/// The primitive function panics where its checked twin, a row of its own
/// called with the same arguments, returns `None`; that twin is the
/// forward's checked form.
const fn twin(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::Unchecked,
        checked: CheckedForm::Row,
        ..it
    };
}

/// The primitive function panics on a zero `rhs` only.
const fn rhs_zero(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::RhsZero,
        ..it
    };
}

/// The primitive function panics on an amount `n` of at least `BITS`.
const fn past_bits(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::AmountPastBits,
        ..it
    };
}

/// The primitive function panics on some inputs and has no checked form of
/// its own: a float `clamp`, `strict_*` (`checked_add` is `+`'s).
const fn unchecked(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::Unchecked,
        checked: CheckedForm::None,
        ..it
    };
}

/// The forward returns one of its operands, which `Structural::Select`
/// decides.
const fn selects(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        structural: Some(Structural::Select),
        ..it
    };
}

// The parameters and results of the integer forwards.
const SAME: &[Arg] = &[Arg::Wrapped("rhs")];
const BASE: &[Arg] = &[Arg::Wrapped("base")];
const VALUE: &[Arg] = &[Arg::Wrapped("value")];
const ROTATE: &[Arg] = &[Arg::Plain("n", Plain::U32)];
const RHS: &[Arg] = &[Arg::Plain("rhs", Plain::U32)];
const EXP: &[Arg] = &[Arg::Plain("exp", Plain::U32)];
const FUNNEL: &[Arg] = &[
    Arg::Wrapped("right"),
    Arg::Plain("n", Plain::U32),
];
const CARRY: &[Arg] = &[
    Arg::Wrapped("rhs"),
    Arg::Plain("carry", Plain::Bool),
];
const BORROW: &[Arg] = &[
    Arg::Wrapped("rhs"),
    Arg::Plain("borrow", Plain::Bool),
];
const MUL: &[Arg] = &[
    Arg::Wrapped("rhs"),
    Arg::Wrapped("carry"),
];
const MUL_ADD: &[Arg] = &[
    Arg::Wrapped("rhs"),
    Arg::Wrapped("carry"),
    Arg::Wrapped("add"),
];
/// `(Self, bool)`: the value wraps.
const OVERFLOWING: Ret =
    Ret::Pair(RetEl::Wrap("value"), RetEl::Bool("overflowed"));
const CARRIED: Ret = Ret::Pair(RetEl::Wrap("value"), RetEl::Bool("carry"));
const BORROWED: Ret = Ret::Pair(RetEl::Wrap("value"), RetEl::Bool("borrow"));
const WIDE: Ret = Ret::Pair(RetEl::Wrap("low"), RetEl::Wrap("high"));
const C: Policy = Policy::Checked;
const S: Policy = Policy::Saturating;
// Overflow panics with overflow checks and wraps without: wrapped results
// cover both.
const W: Policy = Policy::Wrapping;

/// The integer forward tables, one per group flag, in emission order.
pub(crate) const INT_TABLES: [Table; 7] = [
    Table::CoreBits,
    Table::CoreBytes,
    Table::CoreMath,
    Table::CoreWrapping,
    Table::CoreSaturating,
    Table::CoreOverflowing,
    Table::CoreStrict,
];

/// The integer forward named `function`, of whichever group.
pub(crate) fn int_row(function: FnName) -> Option<&'static CoreFwd> {
    return INT_TABLES
        .iter()
        .find_map(|it| CoreFwd::of(it.rows(), function));
}

/// The `core_bits` forwards, in emission order: the functions a `domain`
/// applies and its predicate (domain diagnostics list the groups in
/// `INT_TABLES` order, each in table order), then the common rows, the
/// signed, and the unsigned ones.
pub(crate) const CORE_BITS: &[CoreFwd] = {
    use InDomain::*;
    use IntOp::*;
    use LensKind as L;
    use Plain::*;
    use Ret::*;
    &[
        lens(Int(L::CountOnes), read(FnName::CountOnes, U32)),
        lens(Int(L::CountZeros), read(FnName::CountZeros, U32)),
        lens(Int(L::LeadingZeros), read(FnName::LeadingZeros, U32)),
        lens(Int(L::TrailingZeros), read(FnName::TrailingZeros, U32)),
        lens(Int(L::LeadingOnes), read(FnName::LeadingOnes, U32)),
        lens(Int(L::TrailingOnes), read(FnName::TrailingOnes, U32)),
        lens(
            Int(L::Isqrt),
            twin(proven(FnName::Isqrt, Wrap, UNARY, Isqrt, C)),
        ),
        unsigned(lens(Predicate, row(FnName::IsPowerOfTwo, Raw(Bool), UNARY))),
        read(FnName::HighestOne, OptionU32),
        read(FnName::LowestOne, OptionU32),
        CoreFwd {
            args: BASE,
            ..twin(read(FnName::Ilog, U32))
        },
        lens(Int(L::Ilog2), twin(read(FnName::Ilog2, U32))),
        twin(read(FnName::Ilog10, U32)),
        CoreFwd {
            args: BASE,
            ..read(FnName::CheckedIlog, OptionU32)
        },
        read(FnName::CheckedIlog2, OptionU32),
        read(FnName::CheckedIlog10, OptionU32),
        row(FnName::RotateLeft, Wrap, ROTATE),
        row(FnName::RotateRight, Wrap, ROTATE),
        row(FnName::SwapBytes, Wrap, UNARY),
        row(FnName::ReverseBits, Wrap, UNARY),
        row(FnName::IsolateHighestOne, Wrap, UNARY),
        row(FnName::IsolateLowestOne, Wrap, UNARY),
        proven(FnName::UnboundedShl, Wrap, RHS, UnboundedShl, C),
        proven(FnName::UnboundedShr, Wrap, RHS, UnboundedShr, C),
        signed(proven(FnName::CheckedIsqrt, Opt, UNARY, Isqrt, C)),
        unsigned(row(FnName::BitWidth, Raw(U32), UNARY)),
        unsigned(gated(
            Gate::Nightly,
            requires(
                Konsts::Funnel,
                past_bits(row(FnName::FunnelShl, Wrap, FUNNEL)),
            ),
        )),
        unsigned(gated(
            Gate::Nightly,
            requires(
                Konsts::Funnel,
                past_bits(row(FnName::FunnelShr, Wrap, FUNNEL)),
            ),
        )),
    ]
};

/// The `core_bytes` forwards: the byte-order conversions.
pub(crate) const CORE_BYTES: &[CoreFwd] = {
    use Plain::*;
    use Ret::*;
    &[
        read(FnName::ToBeBytes, Bytes),
        read(FnName::ToLeBytes, Bytes),
        read(FnName::ToNeBytes, Bytes),
        row(FnName::ToBe, Wrap, UNARY),
        row(FnName::ToLe, Wrap, UNARY),
        from(FnName::FromBe, VALUE),
        from(FnName::FromLe, VALUE),
        from(FnName::FromNeBytes, BYTES),
        from(FnName::FromBeBytes, BYTES),
        from(FnName::FromLeBytes, BYTES),
    ]
};

/// The `core_math` forwards, in emission order: the functions a `domain`
/// applies and its predicates, then the common rows, the signed, and the
/// unsigned ones.
pub(crate) const CORE_MATH: &[CoreFwd] = {
    use InDomain::*;
    use IntOp::*;
    use LensKind as L;
    use Plain::*;
    use Ret::*;
    &[
        signed(lens(
            Int(L::UnsignedAbs),
            twin(CoreFwd {
                structural: Some(Structural::Abs),
                ..proven(FnName::Abs, Wrap, UNARY, Abs, W)
            }),
        )),
        signed(lens(
            Int(L::UnsignedAbs),
            row(FnName::UnsignedAbs, Raw(Unsigned), UNARY),
        )),
        lens(Int(L::AbsDiff), row(FnName::AbsDiff, Raw(Unsigned), SAME)),
        signed(lens(
            Int(L::Signum),
            CoreFwd {
                structural: Some(Structural::Signum),
                ..row(FnName::Signum, Wrap, UNARY)
            },
        )),
        lens(
            Int(L::RemEuclid),
            twin(proven(FnName::RemEuclid, Wrap, SAME, RemEuclid, W)),
        ),
        lens(
            Int(L::DivEuclid),
            twin(proven(FnName::DivEuclid, Wrap, SAME, DivEuclid, W)),
        ),
        signed(lens(Predicate, row(FnName::IsPositive, Raw(Bool), UNARY))),
        signed(lens(Predicate, row(FnName::IsNegative, Raw(Bool), UNARY))),
        proven(FnName::CheckedDivEuclid, Opt, SAME, DivEuclid, C),
        proven(FnName::CheckedRemEuclid, Opt, SAME, RemEuclid, C),
        row(FnName::CheckedPow, Opt, EXP),
        proven(FnName::Midpoint, Wrap, SAME, Midpoint, C),
        twin(row(FnName::Pow, Wrap, EXP)),
        signed(row(FnName::CastUnsigned, Raw(Unsigned), UNARY)),
        signed(proven(FnName::CheckedAbs, Opt, UNARY, Abs, C)),
        unsigned(row(FnName::CastSigned, Raw(Signed), UNARY)),
        unsigned(row(FnName::IsMultipleOf, Raw(Bool), SAME)),
        unsigned(twin(row(FnName::NextPowerOfTwo, Wrap, UNARY))),
        unsigned(row(FnName::CheckedNextPowerOfTwo, Opt, UNARY)),
        unsigned(rhs_zero(row(FnName::DivCeil, Wrap, SAME))),
        unsigned(twin(row(FnName::NextMultipleOf, Wrap, SAME))),
        unsigned(row(FnName::CheckedNextMultipleOf, Opt, SAME)),
        unsigned(requires(
            Konsts::UnsignedBigint,
            row(FnName::CarryingAdd, CARRIED, CARRY),
        )),
        unsigned(requires(
            Konsts::UnsignedBigint,
            row(FnName::BorrowingSub, BORROWED, BORROW),
        )),
        unsigned(requires(
            Konsts::UnsignedBigint,
            row(FnName::CarryingMul, WIDE, MUL),
        )),
        unsigned(requires(
            Konsts::UnsignedBigint,
            row(FnName::CarryingMulAdd, WIDE, MUL_ADD),
        )),
    ]
};

/// The `core_wrapping` forwards.
pub(crate) const CORE_WRAPPING: &[CoreFwd] = {
    use IntOp::*;
    use Ret::*;
    &[
        proven(FnName::WrappingAdd, Wrap, SAME, Add, W),
        proven(FnName::WrappingSub, Wrap, SAME, Sub, W),
        proven(FnName::WrappingNeg, Wrap, UNARY, Neg, W),
        proven(FnName::WrappingMul, Wrap, SAME, Mul, W),
        rhs_zero(proven(FnName::WrappingDiv, Wrap, SAME, Div, W)),
        rhs_zero(proven(FnName::WrappingRem, Wrap, SAME, Rem, W)),
        rhs_zero(proven(FnName::WrappingDivEuclid, Wrap, SAME, DivEuclid, W)),
        rhs_zero(proven(FnName::WrappingRemEuclid, Wrap, SAME, RemEuclid, W)),
        proven(FnName::WrappingShl, Wrap, RHS, Shl, W),
        proven(FnName::WrappingShr, Wrap, RHS, Shr, W),
        row(FnName::WrappingPow, Wrap, EXP),
        signed(proven(FnName::WrappingAbs, Wrap, UNARY, Abs, W)),
    ]
};

/// The `core_saturating` forwards.
pub(crate) const CORE_SATURATING: &[CoreFwd] = {
    use IntOp::*;
    use Ret::*;
    &[
        proven(FnName::SaturatingAdd, Wrap, SAME, Add, S),
        proven(FnName::SaturatingSub, Wrap, SAME, Sub, S),
        proven(FnName::SaturatingMul, Wrap, SAME, Mul, S),
        rhs_zero(proven(FnName::SaturatingDiv, Wrap, SAME, Div, S)),
        row(FnName::SaturatingPow, Wrap, EXP),
        signed(proven(FnName::SaturatingNeg, Wrap, UNARY, Neg, S)),
        signed(proven(FnName::SaturatingAbs, Wrap, UNARY, Abs, S)),
    ]
};

/// The `core_overflowing` forwards.
pub(crate) const CORE_OVERFLOWING: &[CoreFwd] = {
    use IntOp::*;
    &[
        proven(FnName::OverflowingAdd, OVERFLOWING, SAME, Add, W),
        proven(FnName::OverflowingSub, OVERFLOWING, SAME, Sub, W),
        proven(FnName::OverflowingNeg, OVERFLOWING, UNARY, Neg, W),
        proven(FnName::OverflowingMul, OVERFLOWING, SAME, Mul, W),
        rhs_zero(proven(FnName::OverflowingDiv, OVERFLOWING, SAME, Div, W)),
        rhs_zero(proven(FnName::OverflowingRem, OVERFLOWING, SAME, Rem, W)),
        rhs_zero(proven(
            FnName::OverflowingDivEuclid,
            OVERFLOWING,
            SAME,
            DivEuclid,
            W,
        )),
        rhs_zero(proven(
            FnName::OverflowingRemEuclid,
            OVERFLOWING,
            SAME,
            RemEuclid,
            W,
        )),
        proven(FnName::OverflowingShl, OVERFLOWING, RHS, Shl, W),
        proven(FnName::OverflowingShr, OVERFLOWING, RHS, Shr, W),
        row(FnName::OverflowingPow, OVERFLOWING, EXP),
        signed(proven(FnName::OverflowingAbs, OVERFLOWING, UNARY, Abs, W)),
    ]
};

/// The `core_strict` forwards: each panics where its operation fails.
pub(crate) const CORE_STRICT: &[CoreFwd] = {
    use IntOp::*;
    use Ret::*;
    &[
        unchecked(proven(FnName::StrictAdd, Wrap, SAME, Add, C)),
        unchecked(proven(FnName::StrictSub, Wrap, SAME, Sub, C)),
        unchecked(proven(FnName::StrictNeg, Wrap, UNARY, Neg, C)),
        unchecked(proven(FnName::StrictMul, Wrap, SAME, Mul, C)),
        unchecked(proven(FnName::StrictDiv, Wrap, SAME, Div, C)),
        unchecked(proven(FnName::StrictRem, Wrap, SAME, Rem, C)),
        unchecked(proven(FnName::StrictDivEuclid, Wrap, SAME, DivEuclid, C)),
        unchecked(proven(FnName::StrictRemEuclid, Wrap, SAME, RemEuclid, C)),
        unchecked(proven(FnName::StrictShl, Wrap, RHS, Shl, C)),
        unchecked(proven(FnName::StrictShr, Wrap, RHS, Shr, C)),
        unchecked(row(FnName::StrictPow, Wrap, EXP)),
        signed(unchecked(proven(FnName::StrictAbs, Wrap, UNARY, Abs, C))),
    ]
};

/// The `core_float` forwards: the queries a `domain` tests and the
/// functions it applies come first, in the order its diagnostics list them.
pub(crate) const CORE_FLOAT: &[CoreFwd] = {
    use InDomain::*;
    use Plain::*;
    use Ret::*;
    const BITS: &[Arg] = &[Arg::Plain("bits", Unsigned)];
    const SIGN: &[Arg] = &[Arg::Wrapped("sign")];
    const THAT: &[Arg] = &[Arg::Wrapped("that")];
    const THAT_REF: &[Arg] = &[Arg::Ref("that")];
    const BOUNDS: &[Arg] = &[
        Arg::Wrapped("min"),
        Arg::Wrapped("max"),
    ];
    &[
        lens(Predicate, read(FnName::IsNan, Bool)),
        lens(Predicate, read(FnName::IsFinite, Bool)),
        lens(Predicate, read(FnName::IsInfinite, Bool)),
        lens(Predicate, read(FnName::IsNormal, Bool)),
        lens(Predicate, read(FnName::IsSubnormal, Bool)),
        lens(Predicate, read(FnName::IsSignPositive, Bool)),
        lens(Predicate, read(FnName::IsSignNegative, Bool)),
        lens(
            Float,
            CoreFwd {
                structural: Some(Structural::Abs),
                ..row(FnName::Abs, Wrap, UNARY)
            },
        ),
        lens(
            Float,
            CoreFwd {
                structural: Some(Structural::Signum),
                ..row(FnName::Signum, Wrap, UNARY)
            },
        ),
        lens(Float, row(FnName::Copysign, Wrap, SIGN)),
        lens(Float, row(FnName::Recip, Wrap, UNARY)),
        lens(Float, row(FnName::ToDegrees, Wrap, UNARY)),
        lens(Float, row(FnName::ToRadians, Wrap, UNARY)),
        row(FnName::NextUp, Wrap, UNARY),
        row(FnName::NextDown, Wrap, UNARY),
        row(FnName::Midpoint, Wrap, THAT),
        gated(Gate::Unordered, selects(row(FnName::Min, Wrap, THAT))),
        gated(Gate::Unordered, selects(row(FnName::Max, Wrap, THAT))),
        gated(
            Gate::Unordered,
            selects(unchecked(row(FnName::Clamp, Wrap, BOUNDS))),
        ),
        read(FnName::Classify, Category),
        read(FnName::ToBits, Unsigned),
        from(FnName::FromBits, BITS),
        read(FnName::ToNeBytes, Bytes),
        from(FnName::FromNeBytes, BYTES),
        read(FnName::ToBeBytes, Bytes),
        from(FnName::FromBeBytes, BYTES),
        read(FnName::ToLeBytes, Bytes),
        from(FnName::FromLeBytes, BYTES),
        CoreFwd {
            recv: Recv::Ref,
            ..requires(
                Konsts::TotalCmp,
                row(FnName::TotalCmp, Raw(Ordering), THAT_REF),
            )
        },
    ]
};

/// The `core_ascii` forwards of `u8`: the queries, then the case
/// conversions, whose results are validated, and the escape.
pub(crate) const CORE_ASCII: &[CoreFwd] = {
    use Plain::*;
    const OTHER: &[Arg] = &[Arg::Ref("other")];
    &[
        read(FnName::IsAscii, Bool),
        read(FnName::IsAsciiAlphabetic, Bool),
        read(FnName::IsAsciiUppercase, Bool),
        read(FnName::IsAsciiLowercase, Bool),
        read(FnName::IsAsciiAlphanumeric, Bool),
        read(FnName::IsAsciiDigit, Bool),
        read(FnName::IsAsciiHexdigit, Bool),
        read(FnName::IsAsciiPunctuation, Bool),
        read(FnName::IsAsciiGraphic, Bool),
        read(FnName::IsAsciiWhitespace, Bool),
        read(FnName::IsAsciiControl, Bool),
        CoreFwd {
            args: OTHER,
            ..read(FnName::EqIgnoreAsciiCase, Bool)
        },
        row(FnName::ToAsciiUppercase, Ret::Wrap, UNARY),
        row(FnName::ToAsciiLowercase, Ret::Wrap, UNARY),
        not_const(row(FnName::EscapeAscii, Ret::Raw(AsciiEscape), UNARY)),
    ]
};

/// The `float_math` forwards, from the `math` provider: the functions a
/// `domain` applies come first, in the order its diagnostics list them.
/// The rounding family and `mul_add` are `const` with either provider.
pub(crate) const FLOAT_MATH: &[CoreFwd] = {
    use InDomain::Float;
    use Ret::Wrap;
    const A: &[Arg] = &[Arg::Wrapped("a")];
    const A_B: &[Arg] = &[
        Arg::Wrapped("a"),
        Arg::Wrapped("b"),
    ];
    /// An `i32` exponent.
    const EXPONENT: &[Arg] = &[Arg::Plain("a", Plain::I32)];
    const SIN_COS: Ret = Ret::Pair(RetEl::Wrap("sin"), RetEl::Wrap("cos"));
    &[
        lens(Float, row(FnName::Floor, Wrap, UNARY)),
        lens(Float, row(FnName::Ceil, Wrap, UNARY)),
        lens(Float, row(FnName::Round, Wrap, UNARY)),
        lens(Float, row(FnName::RoundTiesEven, Wrap, UNARY)),
        lens(Float, row(FnName::Trunc, Wrap, UNARY)),
        lens(Float, row(FnName::Fract, Wrap, UNARY)),
        lens(Float, row(FnName::MulAdd, Wrap, A_B)),
        lens(Float, not_const(row(FnName::Sqrt, Wrap, UNARY))),
        lens(Float, not_const(row(FnName::Cbrt, Wrap, UNARY))),
        lens(Float, not_const(row(FnName::RemEuclid, Wrap, A))),
        lens(Float, not_const(row(FnName::DivEuclid, Wrap, A))),
        not_const(row(FnName::Powi, Wrap, EXPONENT)),
        std_only(FnName::Powf, Wrap, A),
        std_only(FnName::Exp, Wrap, UNARY),
        std_only(FnName::Exp2, Wrap, UNARY),
        std_only(FnName::ExpM1, Wrap, UNARY),
        std_only(FnName::Ln, Wrap, UNARY),
        std_only(FnName::Ln1p, Wrap, UNARY),
        std_only(FnName::Log, Wrap, A),
        std_only(FnName::Log2, Wrap, UNARY),
        std_only(FnName::Log10, Wrap, UNARY),
        std_only(FnName::Hypot, Wrap, A),
        std_only(FnName::Sin, Wrap, UNARY),
        std_only(FnName::Cos, Wrap, UNARY),
        std_only(FnName::Tan, Wrap, UNARY),
        std_only(FnName::Asin, Wrap, UNARY),
        std_only(FnName::Acos, Wrap, UNARY),
        std_only(FnName::Atan, Wrap, UNARY),
        std_only(FnName::Atan2, Wrap, A),
        std_only(FnName::Sinh, Wrap, UNARY),
        std_only(FnName::Cosh, Wrap, UNARY),
        std_only(FnName::Tanh, Wrap, UNARY),
        std_only(FnName::Asinh, Wrap, UNARY),
        std_only(FnName::Acosh, Wrap, UNARY),
        std_only(FnName::Atanh, Wrap, UNARY),
        std_only(FnName::SinCos, SIN_COS, UNARY),
    ]
};
