//! The parts of integer and float types, which `overlay` and `without` turn on
//! and off, and the names of everything that is generated.

use proc_macro2::Ident;
use syn::ext::IdentExt as _;

use crate::machinery::carrier::items_name;
use crate::machinery::flags::{
    Flag,
    Flags,
    Group,
    Part,
};
use crate::machinery::forward::Table;
use crate::machinery::lib::{
    Named as _,
    assert_in_order,
};
use crate::machinery::names::NameKey;
use crate::machinery::values::{
    FnName,
    N,
    Num,
    Op,
};

impl NumericFlag {
    /// The traits that a float can only have if every value is equal to itself,
    /// which NaN is not.
    pub(crate) const TOTALITY: [Self; 3] = [
        Self::Eq,
        Self::Ord,
        Self::Hash,
    ];

    /// The flag of an operator.
    pub(crate) fn of_op(op: Op) -> Self {
        return match op {
            Op::Add => Self::MathAdd,
            Op::Sub => Self::MathSub,
            Op::Mul => Self::MathMul,
            Op::Div => Self::MathDiv,
            Op::Rem => Self::MathRem,
            Op::BitAnd => Self::MathAnd,
            Op::BitOr => Self::MathOr,
            Op::BitXor => Self::MathXor,
            Op::Shl => Self::MathShl,
            Op::Shr => Self::MathShr,
            Op::Neg => Self::MathNeg,
            Op::Not => Self::MathNot,
        };
    }

    /// The flag of its assignment, such as `+=`. `None` for `-x` and `!x`.
    pub(crate) fn of_assign(op: Op) -> Option<Self> {
        return Some(match op {
            Op::Add => Self::AddAssign,
            Op::Sub => Self::SubAssign,
            Op::Mul => Self::MulAssign,
            Op::Div => Self::DivAssign,
            Op::Rem => Self::RemAssign,
            Op::BitAnd => Self::BitAndAssign,
            Op::BitOr => Self::BitOrAssign,
            Op::BitXor => Self::BitXorAssign,
            Op::Shl => Self::ShlAssign,
            Op::Shr => Self::ShrAssign,
            Op::Neg | Op::Not => return None,
        });
    }

    /// The flag of a table of methods, such as `core_math`.
    pub(crate) fn of_table(table: Table) -> Self {
        return match table {
            Table::CoreBits => Self::CoreBits,
            Table::CoreBytes => Self::CoreBytes,
            Table::CoreMath => Self::CoreMath,
            Table::CoreWrapping => Self::CoreWrapping,
            Table::CoreSaturating => Self::CoreSaturating,
            Table::CoreOverflowing => Self::CoreOverflowing,
            Table::CoreStrict => Self::CoreStrict,
            Table::CoreAscii => Self::CoreAscii,
            Table::CoreFloat => Self::CoreFloat,
            Table::FloatMath => Self::FloatMath,
        };
    }
}

/// The name of something that is generated.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum NumericName {
    /// The trait of everything that can be on the right of an operator, such as
    /// `__AddRhs`. Only for operators that don't come from the facet module.
    RhsTrait(Op),
    /// The same for all arithmetic operators from the facet module.
    MathRhs,
    /// The same for all bit operators from the facet module.
    BitRhs,
    /// An empty type that shows which type a friend of the facet module's
    /// traits belongs to (ADR 0038).
    Token,
    /// An empty type that calls your `produce` function for the facet module.
    Producer,
    /// `make`
    MakeFn,
    /// `of`
    OfFn,
    /// `try_of`
    TryOfFn,
    /// `or_panic`: makes a value, or panics if it is not valid.
    OrPanic,
    /// `or_err`: makes a value from the result of an operator, or returns an
    /// error.
    OrErr,
    /// `__make_or_panic`: makes a value or panics. Only `lit!` calls it, and
    /// only in constants.
    MakeOrPanic,
    /// `try_make_friend`: makes a value from a friend, or returns an error.
    TryMakeFriendFn,
    /// `into_u32` and so on.
    Into(Num),
    /// `try_into_u8` and so on.
    TryInto(Num),
    /// `byte0`, `word1` and so on: a part of the value.
    BitPart(N, usize),
    /// A method of the primitive, under its own name.
    Fn(FnName),
    /// The checked variant of such a method, if the primitive has none.
    CheckedFn(FnName),
    /// `proven`: makes a value that is known to be valid.
    ProvenFn,
    /// `is_valid`: whether a raw value is valid.
    IsValidFn,
    /// `within`: makes a value from a `Within` friend.
    WithinFn,
    /// The constant that checks a `Within` friend.
    WithinProof(usize),
    /// `raw`
    RawFn,
    /// `{Type}Items`: the hidden type that has the private helper functions
    /// (ADR 0026).
    Items,
    /// The constant that checks that the values of a friend fit into the
    /// primitive.
    FriendProof(usize),
    /// The constant that says whether the values of a friend are always valid,
    /// so that they need no check.
    Implied(usize),
    /// The enum that some types are stored as.
    StorageEnum,
    /// `FIRST`
    FirstConst,
    /// `next`
    NextFn,
    /// `saturating_next`
    SaturatingNextFn,
    /// `checked_next`
    CheckedNextFn,
    /// `rescale`
    RescaleFn,
    /// `rescaled`: makes a value that was rescaled, without a check.
    RescaledFn,
    /// The constant with the ranges of a `Rescale` friend and of the type.
    RescaleHulls(usize),
    /// `make_clamped`
    MakeClampedFn,
    /// `from_f64_clamped`
    FromF64ClampedFn,
    /// `PortError` for a type `Port`: the error type of the overlay `error`.
    Error,
    /// The error type of `parse()`, with the overlay `error`.
    ParseError,
}

impl NameKey for NumericName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::RhsTrait(operator) => {
                format!("__{}Rhs", operator.spec().trait_name)
            }
            Self::MathRhs => "__MathRhs".to_string(),
            Self::BitRhs => "__BitRhs".to_string(),
            Self::Token => "__Token".to_string(),
            Self::Producer => "__Producer".to_string(),
            Self::MakeFn => "make".to_string(),
            Self::OfFn => "of".to_string(),
            Self::TryOfFn => "try_of".to_string(),
            Self::OrPanic => "or_panic".to_string(),
            Self::OrErr => "or_err".to_string(),
            Self::MakeOrPanic => "__make_or_panic".to_string(),
            Self::TryMakeFriendFn => "try_make_friend".to_string(),
            Self::Into(target) => format!("into_{}", target.name()),
            Self::TryInto(target) => format!("try_into_{}", target.name()),
            Self::BitPart(part, index) => {
                let prefix = match part {
                    N::U008 => "byte",
                    N::U016 => "word",
                    N::U032 => "dword",
                    N::U064 => "qword",
                    _ => unreachable!("bit access parts are u8 to u64"),
                };
                format!("{prefix}{index}")
            }
            Self::Fn(function) => function.name().to_string(),
            Self::CheckedFn(function) => format!("checked_{}", function.name()),
            Self::ProvenFn => "proven".to_string(),
            Self::WithinFn => "within".to_string(),
            Self::IsValidFn => "is_valid".to_string(),
            Self::WithinProof(index) => {
                format!("WITHIN_PROOF_{index}")
            }
            Self::RawFn => "raw".to_string(),
            Self::Items => items_name(&owner.unraw().to_string()),
            Self::FriendProof(index) => {
                format!("FRIEND_PROOF_{index}")
            }
            Self::Implied(index) => format!("IMPLIED_{index}"),
            Self::FirstConst => "FIRST".to_string(),
            Self::NextFn => "next".to_string(),
            Self::SaturatingNextFn => "saturating_next".to_string(),
            Self::CheckedNextFn => "checked_next".to_string(),
            Self::RescaleFn => "rescale".to_string(),
            Self::RescaledFn => "rescaled".to_string(),
            Self::RescaleHulls(index) => format!("RESCALE_{index}"),
            Self::MakeClampedFn => "make_clamped".to_string(),
            Self::FromF64ClampedFn => "from_f64_clamped".to_string(),
            Self::Error => format!("{}Error", owner.unraw()),
            Self::ParseError => format!("{}ParseError", owner.unraw()),
            Self::StorageEnum => format!("__{}Storage", owner.unraw()),
        };
    }

    /// `lit!` uses this name, in code outside of the private module.
    fn kept(self) -> bool {
        return matches!(self, Self::MakeOrPanic);
    }
}

impl From<FnName> for NumericName {
    fn from(function: FnName) -> Self {
        return Self::Fn(function);
    }
}

pub(crate) type NumericFlags = Flags<NumericFlag>;

/// A part of an integer or float type. `PARTS` says which ones are on by
/// default, and who can change them.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum NumericFlag {
    /// `Debug`
    Debug,
    /// `PartialEq`
    PartialEq,
    /// `Eq`
    Eq,
    /// `Hash`
    Hash,
    /// `PartialOrd`
    PartialOrd,
    /// `Ord`
    Ord,
    /// `{:b}`
    FmtBinary,
    /// `{:o}`
    FmtOctal,
    /// `{:x}`
    FmtHexLower,
    /// `{:X}`
    FmtHexUpper,
    /// `{:e}`
    FmtExpLower,
    /// `{:E}`
    FmtExpUpper,
    /// `FromStr`, for `parse()`.
    FromStr,
    /// `From<Type> for u32` and `into_u32`, for primitives that can hold every
    /// value.
    Into,
    /// `TryFrom<Type> for u8` and `try_into_u8`.
    TryInto,
    /// `AsRef` for the primitive.
    AsRef,
    /// Whether the conversions include floats. The number type of a bitflag
    /// has none (ADR 0028).
    IntoFloat,
    /// `byte0`, `word1` and so on.
    BitAccess,
    /// Methods for bits, such as `count_ones` and `rotate_left`, and `BITS`.
    CoreBits,
    /// Conversions to and from bytes, such as `to_be_bytes`.
    CoreBytes,
    /// More arithmetic, such as `abs`, `pow` and `midpoint`.
    CoreMath,
    /// The methods of floats, such as `is_nan` and `abs`.
    CoreFloat,
    /// More methods of floats, such as `sin` and `sqrt`. They need `math`.
    FloatMath,
    /// `Sum`
    Sum,
    /// `Product`
    Product,
    /// Whether the generated code can run in constants (ADR 0010).
    Konst,
    /// `Display`
    Display,
    /// `Serialize`
    Serialize,
    /// `Deserialize`
    Deserialize,
    /// Generates the types of the errors: `PortError` and `PortParseError` for
    /// a type `Port`.
    Error,
    /// Comparisons with the primitive on the left, such as `5u8 == value`. Off
    /// by default: such an impl can break code like `5u8 ==
    /// "5".parse().unwrap()` in other crates (ADR 0024).
    PrimitiveLeft,
    /// `wrapping_*`.
    CoreWrapping,
    /// `saturating_*`.
    CoreSaturating,
    /// `overflowing_*`.
    CoreOverflowing,
    /// `strict_*`.
    CoreStrict,
    /// The ASCII methods of `u8`, such as `is_ascii_digit`.
    CoreAscii,
    /// A checked variant for every operation, also for those that can't fail.
    CheckedAll,
    /// `Default`, which panics if zero is not valid. For domains that call your
    /// own functions, because typekin can't know their answer.
    DefaultOrPanic,
    /// Lets proofs do more work, for domains with many ranges.
    MaxProofBudget,
    MathAdd,
    MathSub,
    MathMul,
    MathDiv,
    MathRem,
    /// `-x`. Only signed numbers have it.
    MathNeg,
    MathAnd,
    MathOr,
    MathXor,
    MathNot,
    MathShl,
    MathShr,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    RemAssign,
    BitAndAssign,
    BitOrAssign,
    BitXorAssign,
    ShlAssign,
    ShrAssign,
    /// `make_clamped`
    FnMakeClamped,
    /// `from_f64_clamped`
    FnFromF64Clamped,
    /// `map` and `try_map`.
    Map,
    /// Arithmetic operators between two values of the type.
    SelfMath,
    /// Bit operators between two values of the type.
    SelfBit,
    /// Skips checks that a proof shows to be unnecessary.
    Proven,
    /// If zero is not valid, stores the value so that an `Option` of it needs
    /// no extra space.
    NonZero,
    /// `FIRST`, `next`, `saturating_next` and `checked_next`. The `counter`
    /// overlay turns them on.
    Counter,
    /// `Step`, for `a..b` as an iterator. The `step` overlay turns it on.
    Range,
}

impl Flag for NumericFlag {
    const PARTS: &'static [Part<Self>] = &[
        Part::on(Self::Debug, "debug"),
        Part::on(Self::PartialEq, "partial_eq").of(Group::Equality),
        Part::on(Self::Eq, "eq").of(Group::Equality),
        Part::on(Self::Hash, "hash").of(Group::Equality),
        Part::on(Self::PartialOrd, "partial_ord").of(Group::Ordering),
        Part::on(Self::Ord, "ord").of(Group::Ordering),
        Part::on(Self::FmtBinary, "binary")
            .of(Group::NumberFormat)
            .int(),
        Part::on(Self::FmtOctal, "octal")
            .of(Group::NumberFormat)
            .int(),
        Part::on(Self::FmtHexLower, "lower_hex")
            .of(Group::NumberFormat)
            .int(),
        Part::on(Self::FmtHexUpper, "upper_hex")
            .of(Group::NumberFormat)
            .int(),
        Part::on(Self::FmtExpLower, "lower_exp").of(Group::NumberFormat),
        Part::on(Self::FmtExpUpper, "upper_exp").of(Group::NumberFormat),
        Part::on(Self::FromStr, "from_str"),
        Part::on(Self::Into, "into").of(Group::Conversions),
        Part::on(Self::TryInto, "try_into").of(Group::Conversions),
        Part::on(Self::AsRef, "as_ref").of(Group::Conversions),
        Part::internal(Self::IntoFloat, true),
        Part::on(Self::BitAccess, "bit_access").int(),
        Part::on(Self::CoreBits, "core_bits")
            .of(Group::CoreMethods)
            .int(),
        Part::on(Self::CoreBytes, "core_bytes")
            .of(Group::CoreMethods)
            .int(),
        Part::on(Self::CoreMath, "core_math")
            .of(Group::CoreMethods)
            .int(),
        Part::on(Self::CoreFloat, "core_float")
            .of(Group::CoreMethods)
            .float(),
        Part::on(Self::FloatMath, "float_math")
            .of(Group::CoreMethods)
            .float(),
        Part::on(Self::Sum, "sum").of(Group::SumOps).float(),
        Part::on(Self::Product, "product").of(Group::SumOps).float(),
        Part::on(Self::Konst, "konst"),
        Part::off(Self::Display, "display"),
        Part::off(Self::Serialize, "serialize").of(Group::Serde),
        Part::off(Self::Deserialize, "deserialize").of(Group::Serde),
        Part::off(Self::Error, "error"),
        Part::off(Self::PrimitiveLeft, "primitive_left"),
        Part::off(Self::CoreWrapping, "core_wrapping")
            .of(Group::CoreOverflow)
            .int(),
        Part::off(Self::CoreSaturating, "core_saturating")
            .of(Group::CoreOverflow)
            .int(),
        Part::off(Self::CoreOverflowing, "core_overflowing")
            .of(Group::CoreOverflow)
            .int(),
        Part::off(Self::CoreStrict, "core_strict")
            .of(Group::CoreOverflow)
            .int(),
        Part::off(Self::CoreAscii, "core_ascii").int(),
        Part::off(Self::CheckedAll, "checked_all"),
        Part::off(Self::DefaultOrPanic, "default_or_panic"),
        Part::off(Self::MaxProofBudget, "max_proof_budget").int(),
        Part::removable(Self::MathAdd, "add").of(Group::MathOps),
        Part::removable(Self::MathSub, "sub").of(Group::MathOps),
        Part::removable(Self::MathMul, "mul").of(Group::MathOps),
        Part::removable(Self::MathDiv, "div").of(Group::MathOps),
        Part::removable(Self::MathRem, "rem").of(Group::MathOps),
        Part::removable(Self::MathNeg, "neg").of(Group::MathOps),
        Part::removable(Self::MathAnd, "bit_and")
            .of(Group::BitOps)
            .int(),
        Part::removable(Self::MathOr, "bit_or")
            .of(Group::BitOps)
            .int(),
        Part::removable(Self::MathXor, "bit_xor")
            .of(Group::BitOps)
            .int(),
        Part::removable(Self::MathNot, "not")
            .of(Group::BitOps)
            .int(),
        Part::removable(Self::MathShl, "shl")
            .of(Group::BitOps)
            .int(),
        Part::removable(Self::MathShr, "shr")
            .of(Group::BitOps)
            .int(),
        Part::removable(Self::AddAssign, "add_assign").of(Group::AssignOps),
        Part::removable(Self::SubAssign, "sub_assign").of(Group::AssignOps),
        Part::removable(Self::MulAssign, "mul_assign").of(Group::AssignOps),
        Part::removable(Self::DivAssign, "div_assign").of(Group::AssignOps),
        Part::removable(Self::RemAssign, "rem_assign").of(Group::AssignOps),
        Part::removable(Self::BitAndAssign, "bit_and_assign")
            .of(Group::AssignOps)
            .int(),
        Part::removable(Self::BitOrAssign, "bit_or_assign")
            .of(Group::AssignOps)
            .int(),
        Part::removable(Self::BitXorAssign, "bit_xor_assign")
            .of(Group::AssignOps)
            .int(),
        Part::removable(Self::ShlAssign, "shl_assign")
            .of(Group::AssignOps)
            .int(),
        Part::removable(Self::ShrAssign, "shr_assign")
            .of(Group::AssignOps)
            .int(),
        Part::removable(Self::FnMakeClamped, "make_clamped").of(Group::Clamped),
        Part::removable(Self::FnFromF64Clamped, "from_f64_clamped")
            .of(Group::Clamped)
            .int(),
        Part::removable(Self::Map, "map"),
        Part::removable(Self::SelfMath, "self_math"),
        Part::removable(Self::SelfBit, "self_bit").int(),
        Part::removable(Self::Proven, "proven").int(),
        Part::removable(Self::NonZero, "non_zero").int(),
        Part::internal(Self::Counter, false).int(),
        Part::internal(Self::Range, false).int(),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<NumericFlag as Flag>::PARTS, flag);
