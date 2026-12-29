//! The methods that are passed on to the primitive, such as `count_ones`.
//!
//! Each one is a row in a table. It says everything the macro has to know: the
//! parameters, the result, whether it is `const`, and whether it can panic.
//! `numeric::forward` writes the methods from these tables. A `domain` such as
//! `count_ones in 1..=3` uses them too.
//!
//! A row is written with small functions:
//! `signed(proven(FnName::CheckedAbs, …))` is a method for signed types, whose
//! result may need no check.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use testable::testable;
use typekin_proof::internal::closure::{
    IntOp,
    Operand,
    OverflowPolicy,
};

use crate::domain::int::LensKind;
use crate::domain::int_closure::is_shift;
use crate::zmachinery::lib::{
    Konst,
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

/// The tables. Each one has its own flag, such as `core_bits`.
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
    /// The rows of the table.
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

/// A method that calls the one of the primitive with the same name.
pub(crate) struct CoreFwd {
    pub(crate) name: FnName,
    /// Whether it takes `self`.
    pub(crate) recv: Recv,
    /// The other parameters.
    pub(crate) args: &'static [Arg],
    /// The result.
    pub(crate) ret: Ret,
    /// Whether it is `const`.
    pub(crate) konst: FwdKonst,
    /// For which types it exists.
    pub(crate) when: When,
    /// The question for the proof that the result is always valid. `None` if
    /// there is no such proof.
    pub(crate) proof: Option<(IntOp, OverflowPolicy)>,
    /// A simpler way to find that out.
    pub(crate) structural: Option<Structural>,
    /// Whether the method of the primitive can panic.
    pub(crate) panics: Panics,
    /// How a `domain` can use it.
    pub(crate) lens: InDomain,
    /// The method that returns `None` instead of an invalid value.
    pub(crate) checked: CheckedForm,
}

impl CoreFwd {
    /// The row of this method.
    pub(crate) fn of(
        rows: &'static [CoreFwd],
        function: FnName,
    ) -> Option<&'static CoreFwd> {
        return rows.iter().find(|it| it.name == function);
    }

    /// What is on the right side, for the proof.
    pub(crate) fn rhs(&self) -> Operand {
        let rhs = match self.args {
            [] => Operand::Unary,
            [Arg::Wrapped(_)] => Operand::Valid,
            _ => Operand::ShiftAmount,
        };
        // The proof only knows shifts by a number of bits.
        debug_assert!(
            rhs == Operand::ShiftAmount
                || self.proof.is_none_or(|(op, _)| !is_shift(op)),
            "a shift row takes an amount",
        );
        return rhs;
    }

    /// The other parameters as code. `plain` writes types that depend on the
    /// primitive.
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

/// The methods that a domain can use: tests such as `is_power_of_two`
/// (`predicates`), or those that need `in`.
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

/// Whether a method takes `self`.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Recv {
    /// `self`.
    Value,
    /// `&self`.
    Ref,
    /// Neither: a function such as `from_bits`.
    Assoc,
}

impl Recv {
    /// The same as code.
    pub(crate) fn receiver(self) -> Option<TokenStream> {
        return match self {
            Self::Value => Some(quote! { self }),
            Self::Ref => Some(quote! { &self }),
            Self::Assoc => None,
        };
    }
}

/// A parameter.
#[derive(Clone, Copy)]
pub(crate) enum Arg {
    /// A value of your type.
    Wrapped(&'static str),
    /// The same as a reference.
    Ref(&'static str),
    /// Any other type.
    Plain(&'static str, Plain),
}

/// A type that is not yours, so its values are not checked.
#[derive(Clone, Copy)]
pub(crate) enum Plain {
    Bool,
    U32,
    I32,
    OptionU32,
    /// `[u8; N]`, with the size of the primitive.
    Bytes,
    /// The unsigned type of the same size. For a float, that is the type of its
    /// bits.
    Unsigned,
    /// The signed type of the same size.
    Signed,
    /// `FpCategory`
    Category,
    /// `Ordering`
    Ordering,
    /// `EscapeDefault`
    AsciiEscape,
}

impl Plain {
    /// The type as code. `None` if it depends on the primitive.
    #[testable]
    fn fixed(self) -> Option<TokenStream> {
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

    /// The type as code for this primitive.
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

/// What a method returns.
#[derive(Clone, Copy)]
pub(crate) enum Ret {
    /// The result of the primitive, which is not checked.
    Raw(Plain),
    /// A value of your type, so it must be valid.
    Wrap,
    /// The same in an `Option`: `None` if it is not valid, or if the primitive
    /// returns `None`.
    Opt,
    /// Two results. At least one of them is a value of your type.
    Pair(RetEl, RetEl),
}

impl Ret {
    /// The type of the result as code.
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

/// One of two results, and the name of its variable in the generated code.
#[derive(Clone, Copy)]
pub(crate) enum RetEl {
    /// A value of your type.
    Wrap(&'static str),
    /// A `bool`.
    Bool(&'static str),
}

/// Whether a method is `const`.
#[derive(Clone, Copy)]
pub(crate) enum FwdKonst {
    /// Always.
    Always,
    /// If `konst` allows it for these methods.
    Setting,
    /// Only if the compiler is new enough too.
    Requires(Konsts),
    /// Never, because the one of the primitive isn't.
    Never,
}

impl CoreFwd {
    /// Whether the trait in the facet crate can have it as `const`. It must
    /// work with the oldest version of Rust that typekin supports.
    pub(crate) fn const_trait(&self) -> bool {
        return match self.konst {
            FwdKonst::Always | FwdKonst::Setting => true,
            FwdKonst::Requires(it) => Konst::default().enables(&[it]),
            FwdKonst::Never => false,
        };
    }
}

/// For which types a method exists.
#[derive(Clone, Copy)]
pub(crate) struct When {
    pub(crate) sign: Sign,
    pub(crate) gate: Gate,
}

/// Whether it is for signed or unsigned types.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Sign {
    Any,
    Signed,
    Unsigned,
}

/// Another setting that it depends on.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Gate {
    Always,
    /// `math = std`, because nightly's `core::f64::math` doesn't have it.
    Std,
    /// Only if the type has no `Ord`. That already has `min`, `max` and
    /// `clamp`.
    Unordered,
}

/// A simple reason why a result is always valid. It only depends on what the
/// domain looks like.
#[derive(Clone, Copy)]
pub(crate) enum Structural {
    /// `-x`: the domain is the same on both sides of zero.
    Neg,
    /// `x.abs()`
    Abs,
    /// `x.signum()`
    Signum,
    /// `min`, `max` and `clamp` of floats: they return one of their operands.
    Select,
}

impl Structural {
    /// Whether that is the case for this domain.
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

/// Whether the method of the primitive can panic. With the overlay `checked`,
/// nothing may panic, so such a method is left out.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Panics {
    Never,
    /// For some values. For example, `ilog2` panics for 0, and `pow` if the
    /// result is too large.
    Unchecked,
    /// Only if the right side is 0.
    RhsZero,
    /// Only if it shifts by too many bits.
    AmountPastBits,
}

/// How a `domain` can use a method.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum InDomain {
    No,
    /// For integers, with `in`: `abs in ..=3`.
    Int(LensKind),
    /// The same for floats.
    Float,
    /// As a test: `is_nan`.
    Predicate,
}

/// The method that returns `None` instead of an invalid value, such as
/// `checked_pow`.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum CheckedForm {
    /// There is none. The method returns no value of your type, or it already
    /// returns an `Option`. Functions that make a value have `try_` instead,
    /// and `strict_*` and `clamp` panic on purpose.
    None,
    /// The primitive has it, and it is a row of its own.
    Row,
    /// The primitive doesn't have it, so typekin writes it.
    Generated,
}

const UNARY: &[Arg] = &[];
const BYTES: &[Arg] = &[Arg::Plain("bytes", Plain::Bytes)];

/// An ordinary method.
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

/// A method that only reads something. It is always `const`.
const fn read(
    name: FnName,
    out: Plain,
) -> CoreFwd {
    return CoreFwd {
        konst: FwdKonst::Always,
        ..row(name, Ret::Raw(out), UNARY)
    };
}

/// A method whose result may always be valid. `op` and `policy` are the
/// question for the proof.
const fn proven(
    name: FnName,
    ret: Ret,
    args: &'static [Arg],
    op: IntOp,
    policy: OverflowPolicy,
) -> CoreFwd {
    return CoreFwd {
        proof: Some((op, policy)),
        ..row(name, ret, args)
    };
}

/// A function that makes a value.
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

/// A method that only exists with `math = std`.
const fn std_only(
    name: FnName,
    ret: Ret,
    args: &'static [Arg],
) -> CoreFwd {
    return gated(Gate::Std, not_const(row(name, ret, args)));
}

/// Only for signed types.
const fn signed(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        when: When {
            sign: Sign::Signed,
            ..it.when
        },
        ..it
    };
}

/// Only for unsigned types.
const fn unsigned(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        when: When {
            sign: Sign::Unsigned,
            ..it.when
        },
        ..it
    };
}

/// Only with this setting.
const fn gated(
    gate: Gate,
    it: CoreFwd,
) -> CoreFwd {
    return CoreFwd {
        when: When { gate, ..it.when },
        ..it
    };
}

/// Only `const` if the compiler is new enough.
const fn requires(
    group: Konsts,
    it: CoreFwd,
) -> CoreFwd {
    return CoreFwd {
        konst: FwdKonst::Requires(group),
        ..it
    };
}

/// Never `const`.
const fn not_const(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        konst: FwdKonst::Never,
        ..it
    };
}

/// Can be used in a `domain`.
const fn lens(
    lens: InDomain,
    it: CoreFwd,
) -> CoreFwd {
    return CoreFwd { lens, ..it };
}

/// Can panic, but there is a second row that returns `None` instead: `pow` and
/// `checked_pow`.
const fn twin(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::Unchecked,
        checked: CheckedForm::Row,
        ..it
    };
}

/// Panics if the right side is 0.
const fn rhs_zero(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::RhsZero,
        ..it
    };
}

/// Panics if it shifts by too many bits.
const fn past_bits(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::AmountPastBits,
        ..it
    };
}

/// Can panic, and has no version of its own that returns `None`. `checked_add`
/// belongs to `+`, not to `strict_add`.
const fn unchecked(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        panics: Panics::Unchecked,
        checked: CheckedForm::None,
        ..it
    };
}

/// Returns one of its operands.
const fn selects(it: CoreFwd) -> CoreFwd {
    return CoreFwd {
        structural: Some(Structural::Select),
        ..it
    };
}

// Parameters and results that are used often.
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
/// The value, and whether it was too large.
const OVERFLOWING: Ret =
    Ret::Pair(RetEl::Wrap("value"), RetEl::Bool("overflowed"));
const CARRIED: Ret = Ret::Pair(RetEl::Wrap("value"), RetEl::Bool("carry"));
const BORROWED: Ret = Ret::Pair(RetEl::Wrap("value"), RetEl::Bool("borrow"));
const WIDE: Ret = Ret::Pair(RetEl::Wrap("low"), RetEl::Wrap("high"));
const C: OverflowPolicy = OverflowPolicy::Checked;
const S: OverflowPolicy = OverflowPolicy::Saturating;
// The primitive panics in debug builds, and wraps around in release builds. A
// proof for `Wrapping` is right for both.
const W: OverflowPolicy = OverflowPolicy::Wrapping;

/// The tables for integers, in the order in which the methods are written.
pub(crate) const INT_TABLES: [Table; 7] = [
    Table::CoreBits,
    Table::CoreBytes,
    Table::CoreMath,
    Table::CoreWrapping,
    Table::CoreSaturating,
    Table::CoreOverflowing,
    Table::CoreStrict,
];

/// The row of a method for integers.
pub(crate) fn int_row(function: FnName) -> Option<&'static CoreFwd> {
    return INT_TABLES
        .iter()
        .find_map(|it| CoreFwd::of(it.rows(), function));
}

/// `core_bits`. Those that a `domain` can use come first, because error
/// messages list them in this order.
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
        unsigned(requires(
            Konsts::Funnel,
            past_bits(row(FnName::FunnelShl, Wrap, FUNNEL)),
        )),
        unsigned(requires(
            Konsts::Funnel,
            past_bits(row(FnName::FunnelShr, Wrap, FUNNEL)),
        )),
    ]
};

/// `core_bytes`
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

/// `core_math`, also with those for a `domain` first.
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

/// `core_wrapping`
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

/// `core_saturating`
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

/// `core_overflowing`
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

/// `core_strict`. All of these can panic.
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

/// `core_float`, also with those for a `domain` first.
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

/// `core_ascii`, only for `u8`.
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

/// `float_math`, also with those for a `domain` first.
pub(crate) const FLOAT_MATH: &[CoreFwd] = {
    use InDomain::Float;
    use Ret::Wrap;
    const A: &[Arg] = &[Arg::Wrapped("a")];
    const A_B: &[Arg] = &[
        Arg::Wrapped("a"),
        Arg::Wrapped("b"),
    ];
    /// The exponent is an `i32`.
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
