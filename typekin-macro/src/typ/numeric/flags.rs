//! The flags of integer and float types, which `with` and `without` turn on and
//! off, and the names of everything that is generated.
//!
//! Some flags can't be used in `with` or `without`. Only overlays and typekin
//! itself change those.

use proc_macro2::Ident;
use syn::ext::IdentExt as _;

use crate::zmachinery::carrier::items_name;
use crate::zmachinery::flags::{
    Flag,
    FlagRow,
    Flags,
};
use crate::zmachinery::forward::Table;
use crate::zmachinery::friend::Capability;
use crate::zmachinery::lib::{
    Form,
    Named as _,
    assert_in_order,
};
use crate::zmachinery::names::NameKey;
use crate::zmachinery::runner::snake_case_of;
use crate::zmachinery::values::{
    FnName,
    N,
    Num,
    Op,
};

impl NumericFlag {
    /// The operators that `sequential` and similar overlays turn off. `+`, `-`
    /// and `-x` are not here, see `ADDITIVE_MATH`.
    pub(crate) const RESTRICTED_OPERATORS: &'static [Self] = &[
        Self::MathAnd,
        Self::MathDiv,
        Self::MathMul,
        Self::MathNot,
        Self::MathOr,
        Self::MathRem,
        Self::MathShl,
        Self::MathShr,
        Self::MathXor,
    ];

    /// The operators that a saturating type doesn't have. For `%` or `&` there
    /// is no useful meaning of stopping at the end of the domain (ADR 0016).
    pub(crate) const UNSATURATED: &'static [Self] = &[
        Self::MathRem,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::MathNot,
        Self::MathShl,
        Self::MathShr,
    ];

    /// The methods that `sequential` and similar overlays turn off, together
    /// with `RESTRICTED_OPERATORS`.
    pub(crate) const RESTRICTED_METHODS: &'static [Self] = &[
        Self::SelfBit,
        Self::BitAccess,
        Self::CoreBits,
        Self::CoreBytes,
        Self::CoreMath,
        Self::CoreWrapping,
        Self::CoreSaturating,
        Self::CoreOverflowing,
        Self::CoreStrict,
    ];

    /// Flags for integers only. With a float, `with` stops the build.
    pub(crate) const INT_ONLY_FLAGS: &'static [Self] = &[
        Self::BitAccess,
        Self::CoreBits,
        Self::CoreBytes,
        Self::CoreMath,
        Self::CoreWrapping,
        Self::CoreSaturating,
        Self::CoreOverflowing,
        Self::CoreStrict,
        Self::CoreAscii,
        Self::FmtBinary,
        Self::FmtOctal,
        Self::FmtHexLower,
        Self::FmtHexUpper,
        Self::Range,
        Self::First,
        Self::FnNext,
        Self::FnSaturatingNext,
        Self::FnCheckedNext,
        Self::FnFromF64Clamped,
        Self::NonZero,
        Self::Proven,
        Self::MaxProofBudget,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::MathNot,
        Self::MathShl,
        Self::MathShr,
        Self::SelfBit,
    ];

    /// Flags for floats only. With an integer, `with` stops the build.
    pub(crate) const FLOAT_ONLY_FLAGS: &'static [Self] = &[
        Self::CoreFloat,
        Self::FloatMath,
        Self::Sum,
        Self::Product,
    ];

    /// The traits that a float can only have if every value is equal to itself,
    /// which NaN is not.
    pub(crate) const TOTALITY_FLAGS: &'static [Self] = &[
        Self::Eq,
        Self::Ord,
        Self::Hash,
    ];

    /// `-x`. Only signed numbers have it.
    pub(crate) const NEG: &'static [Self] = &[Self::MathNeg];

    /// `<` and sorting. Numbers that start again at the beginning don't have
    /// it.
    pub(crate) const ORDERING: &'static [Self] = &[
        Self::Ord,
        Self::PartialOrd,
    ];

    /// The flags for proofs. `checked` turns them off.
    pub(crate) const PROOFS: &'static [Self] = &[
        Self::Proven,
        Self::MaxProofBudget,
    ];

    /// Traits that need another trait: the first of a pair needs the second. If
    /// the second is off, so is the first.
    pub(crate) const REQUIRES: &'static [(Self, Self)] = &[
        (Self::Eq, Self::PartialEq),
        (Self::PartialOrd, Self::PartialEq),
        (Self::Ord, Self::PartialOrd),
        (Self::Ord, Self::Eq),
    ];

    /// What the `counter` overlay adds: `FIRST`, `next` and its variants.
    pub(crate) const COUNTER: &'static [Self] = &[
        Self::First,
        Self::FnNext,
        Self::FnSaturatingNext,
        Self::FnCheckedNext,
    ];

    /// The methods that use the nearest valid value. Only a domain that is a
    /// single range has them.
    pub(crate) const CLAMPED: &'static [Self] = &[
        Self::FnMakeClamped,
        Self::FnFromF64Clamped,
    ];

    /// `+`, `-` and `-x`.
    pub(crate) const ADDITIVE_MATH: &'static [Self] = &[
        Self::MathAdd,
        Self::MathSub,
        Self::MathNeg,
    ];

    /// The conversions that can fail, such as `try_into_u8`.
    pub(crate) const FALLIBLE_CONVERSIONS: &'static [Self] = &[Self::TryInto];

    /// What floats have in addition by default.
    pub(crate) const FLOAT_DEFAULT_ON: &'static [Self] = &[
        Self::MathNeg,
        Self::CoreFloat,
        Self::FmtExpLower,
        Self::FmtExpUpper,
        Self::Sum,
        Self::Product,
    ];

    /// What the `point` overlay turns off besides the restricted operators and
    /// methods. You can subtract two points, but not add or negate them.
    pub(crate) const POINT_OFF: &'static [Self] = &[
        Self::MathAdd,
        Self::MathNeg,
        Self::CoreFloat,
        Self::FloatMath,
        Self::Sum,
        Self::Product,
    ];

    /// What only the `nominal` overlay turns off. Its values are just names, so
    /// they can be compared, but not used as numbers. `raw()` still works.
    pub(crate) const NOMINAL_OFF: &'static [Self] = &[
        Self::FmtBinary,
        Self::FmtOctal,
        Self::FmtHexLower,
        Self::FmtHexUpper,
        Self::AsRef,
        Self::FromStr,
        Self::Map,
        Self::Into,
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
    /// The hidden trait that only friends have.
    SealTrait,
    /// The trait of `Make` friends.
    MakeTrait,
    /// The trait of `Math` friends.
    MathTrait,
    /// The trait of `Bit` friends.
    BitTrait,
    /// The trait of `Rel` friends.
    RelTrait,
    /// The trait of `Within` friends, for `of` under `checked`.
    WithinTrait,
    /// The trait of `Rescale` friends.
    RescaleTrait,
    /// The trait of everything that can be on the right of an operator, such as
    /// `__AddRhs`.
    RhsTrait(Op),
    /// The same for all arithmetic operators, with the facet crate.
    MathRhs,
    /// The same for all bit operators, with the facet crate.
    BitRhs,
    /// An empty type that shows which type a friend of the facet crate's traits
    /// belongs to (ADR 0038).
    Token,
    /// An empty type that calls your `produce` function, with the facet crate.
    Producer,
    /// The method of the hidden trait that reads a friend's raw value.
    Conversion,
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
    /// The constant that checks an entry of `prove`.
    ClosureProof(usize),
    /// The constant with the valid values that the `prove` constants try.
    ClosureValues,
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
    /// The error type, if you gave it a name with `error = Name`.
    Error,
    /// The error type of `parse()`, if you use `error = Name`.
    ParseError,
}

impl NameKey for NumericName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::SealTrait => "__Seal".to_string(),
            Self::MakeTrait => format!("__{}", Capability::Make.name()),
            Self::MathTrait => format!("__{}", Capability::Math.name()),
            Self::BitTrait => format!("__{}", Capability::Bit.name()),
            Self::RelTrait => format!("__{}", Capability::Rel.name()),
            Self::WithinTrait => format!("__{}", Capability::Within.name()),
            Self::RhsTrait(operator) => {
                format!("__{}Rhs", operator.spec().trait_name)
            }
            Self::MathRhs => "__MathRhs".to_string(),
            Self::BitRhs => "__BitRhs".to_string(),
            Self::Token => "__Token".to_string(),
            Self::Producer => "__Producer".to_string(),
            Self::Conversion => {
                format!("conv_{}", snake_case_of(&owner.to_string()))
            }
            Self::MakeFn => "make".to_string(),
            Self::OfFn => "of".to_string(),
            Self::TryOfFn => "try_of".to_string(),
            Self::OrPanic => "or_panic".to_string(),
            Self::OrErr => "or_err".to_string(),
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
            Self::ClosureProof(index) => {
                format!("CLOSURE_PROOF_{index}")
            }
            Self::ClosureValues => "CLOSURE_VALUES".to_string(),
            Self::FirstConst => "FIRST".to_string(),
            Self::NextFn => "next".to_string(),
            Self::SaturatingNextFn => "saturating_next".to_string(),
            Self::CheckedNextFn => "checked_next".to_string(),
            Self::RescaleTrait => format!("__{}", Capability::Rescale.name()),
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
}

impl From<FnName> for NumericName {
    fn from(function: FnName) -> Self {
        return Self::Fn(function);
    }
}

impl From<(Form, FnName)> for NumericName {
    fn from((form, function): (Form, FnName)) -> Self {
        return match form {
            Form::Regular => Self::Fn(function),
            Form::Checked => Self::CheckedFn(function),
            Form::Try => unreachable!("numeric generates no `try_` forwards"),
        };
    }
}

pub(crate) type NumericFlags = Flags<NumericFlag>;

/// A flag for `with` and `without`. `ROWS` says which ones are on by default,
/// and which ones only overlays can change.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum NumericFlag {
    /// `Step`, for `a..b` as an iterator. The `step` overlay turns it on.
    Range,
    /// `AsRef` for the primitive.
    AsRef,
    /// `byte0`, `word1` and so on.
    BitAccess,
    /// `Debug`
    Debug,
    /// `Default`, which panics if zero is not valid. For domains that call your
    /// own functions, because typekin can't know their answer.
    DefaultOrPanic,
    /// `Display`
    Display,
    /// `Hash`
    Hash,
    /// `Eq`
    Eq,
    /// `{:b}`
    FmtBinary,
    /// `{:x}`
    FmtHexLower,
    /// `{:X}`
    FmtHexUpper,
    /// `{:o}`
    FmtOctal,
    /// `FromStr`, for `parse()`.
    FromStr,
    /// Methods for bits, such as `count_ones` and `rotate_left`, and `BITS`.
    CoreBits,
    /// Conversions to and from bytes, such as `to_be_bytes`.
    CoreBytes,
    /// More arithmetic, such as `abs`, `pow` and `midpoint`.
    CoreMath,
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
    /// `From<Type> for u32` and `into_u32`, for primitives that can hold every
    /// value.
    Into,
    /// `map` and `try_map`.
    Map,
    /// `Ord`
    Ord,
    /// `PartialEq`
    PartialEq,
    /// `PartialOrd`
    PartialOrd,
    /// Comparisons with the primitive on the left, such as `5u8 == value`. Off
    /// by default: such an impl can break code like `5u8 ==
    /// "5".parse().unwrap()` in other crates (ADR 0024).
    PrimitiveLeft,
    /// `Serialize` and `Deserialize`.
    Serde,
    /// `TryFrom<Type> for u8` and `try_into_u8`.
    TryInto,
    /// Whether these conversions include floats. The number type of a bitflag
    /// has none (ADR 0028).
    IntoFloat,
    /// The macro for literals that are checked when the program is compiled.
    LitMacro,
    /// If zero is not valid, stores the value so that an `Option` of it needs
    /// no extra space. That is automatic, so only `without` can name it.
    NonZero,
    /// Skips checks that a proof shows to be unnecessary. On for every integer.
    Proven,
    /// Lets proofs do more work, for domains with many ranges.
    MaxProofBudget,
    /// A checked variant for every operation, also for those that can't fail.
    CheckedAll,
    /// `FIRST`
    First,
    /// `next`
    FnNext,
    /// `saturating_next`
    FnSaturatingNext,
    /// `checked_next`
    FnCheckedNext,
    /// `make_clamped`
    FnMakeClamped,
    /// `from_f64_clamped`
    FnFromF64Clamped,
    /// `-x`. On for signed integers and floats.
    MathNeg,
    /// The methods of floats, such as `is_nan` and `abs`. On for floats.
    CoreFloat,
    /// More methods of floats, such as `sin` and `sqrt`.
    FloatMath,
    /// `{:e}`. On for floats.
    FmtExpLower,
    /// `{:E}`. On for floats.
    FmtExpUpper,
    /// `Sum`. On for floats.
    Sum,
    /// `Product`. On for floats.
    Product,
    /// Assignments such as `+=`, for every operator that the type has.
    Assign,
    MathAdd,
    MathAnd,
    MathDiv,
    MathMul,
    MathNot,
    MathOr,
    MathRem,
    MathShl,
    MathShr,
    MathSub,
    MathXor,
    /// Arithmetic operators between two values of the type.
    SelfMath,
    /// Bit operators between two values of the type.
    SelfBit,
    /// Uses the traits of the facet crate (ADR 0038).
    External,
    /// Allows what only a nightly compiler can do, such as `Step` (ADR 0010).
    /// `const` functions have their own setting, `konst = nightly`.
    Nightly,
    /// Leaves out the `__` in front of generated names, so that the generated
    /// code is easier to read.
    HumanReadable,
}

impl Flag for NumericFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::overlay_off(Self::Range, "range"),
        FlagRow::on(Self::AsRef, "as_ref"),
        FlagRow::on(Self::BitAccess, "bit_access"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::off(Self::DefaultOrPanic, "default_or_panic"),
        FlagRow::off(Self::Display, "display"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::Eq, "eq"),
        FlagRow::on(Self::FmtBinary, "fmt_binary"),
        FlagRow::on(Self::FmtHexLower, "fmt_hex_lower"),
        FlagRow::on(Self::FmtHexUpper, "fmt_hex_upper"),
        FlagRow::on(Self::FmtOctal, "fmt_octal"),
        FlagRow::on(Self::FromStr, "from_str"),
        FlagRow::on(Self::CoreBits, "core_bits"),
        FlagRow::on(Self::CoreBytes, "core_bytes"),
        FlagRow::on(Self::CoreMath, "core_math"),
        FlagRow::off(Self::CoreWrapping, "core_wrapping"),
        FlagRow::off(Self::CoreSaturating, "core_saturating"),
        FlagRow::off(Self::CoreOverflowing, "core_overflowing"),
        FlagRow::off(Self::CoreStrict, "core_strict"),
        FlagRow::off(Self::CoreAscii, "core_ascii"),
        FlagRow::on(Self::Into, "into"),
        FlagRow::overlay_on(Self::Map, "map"),
        FlagRow::on(Self::Ord, "ord"),
        FlagRow::on(Self::PartialEq, "partial_eq"),
        FlagRow::on(Self::PartialOrd, "partial_ord"),
        FlagRow::off(Self::PrimitiveLeft, "primitive_left"),
        FlagRow::off(Self::Serde, "serde"),
        FlagRow::on(Self::TryInto, "try_into"),
        FlagRow::overlay_on(Self::IntoFloat, "into_float"),
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::off(Self::NonZero, "non_zero"),
        FlagRow::off(Self::Proven, "proven"),
        FlagRow::off(Self::MaxProofBudget, "max_proof_budget"),
        FlagRow::off(Self::CheckedAll, "checked_all"),
        FlagRow::overlay_off(Self::First, "first"),
        FlagRow::overlay_off(Self::FnNext, "fn_next"),
        FlagRow::overlay_off(Self::FnSaturatingNext, "fn_saturating_next"),
        FlagRow::overlay_off(Self::FnCheckedNext, "fn_checked_next"),
        FlagRow::overlay_on(Self::FnMakeClamped, "fn_make_clamped"),
        FlagRow::overlay_on(Self::FnFromF64Clamped, "fn_from_f64_clamped"),
        FlagRow::overlay_off(Self::MathNeg, "math_neg"),
        FlagRow::off(Self::CoreFloat, "core_float"),
        FlagRow::off(Self::FloatMath, "float_math"),
        FlagRow::off(Self::FmtExpLower, "fmt_exp_lower"),
        FlagRow::off(Self::FmtExpUpper, "fmt_exp_upper"),
        FlagRow::off(Self::Sum, "sum"),
        FlagRow::off(Self::Product, "product"),
        FlagRow::on(Self::Assign, "assign"),
        FlagRow::overlay_on(Self::MathAdd, "math_add"),
        FlagRow::overlay_on(Self::MathAnd, "math_and"),
        FlagRow::overlay_on(Self::MathDiv, "math_div"),
        FlagRow::overlay_on(Self::MathMul, "math_mul"),
        FlagRow::overlay_on(Self::MathNot, "math_not"),
        FlagRow::overlay_on(Self::MathOr, "math_or"),
        FlagRow::overlay_on(Self::MathRem, "math_rem"),
        FlagRow::overlay_on(Self::MathShl, "math_shl"),
        FlagRow::overlay_on(Self::MathShr, "math_shr"),
        FlagRow::overlay_on(Self::MathSub, "math_sub"),
        FlagRow::overlay_on(Self::MathXor, "math_xor"),
        FlagRow::on(Self::SelfMath, "self_math"),
        FlagRow::on(Self::SelfBit, "self_bit"),
        FlagRow::on(Self::External, "external"),
        FlagRow::off(Self::Nightly, "nightly"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<NumericFlag as Flag>::ROWS, flag);
