//! The integral flags and generated names: `IntegralFlag` with its `FlagRow`
//! table, `IntegralFlags`, and `IntegralName` with its `NameKey` table.

use proc_macro2::Ident;
use syn::ext::IdentExt as _;

use crate::zmachinery::zz_carrier::{
    HANDLE,
    items_name,
};
use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    Flags,
};
use crate::zmachinery::zz_forward::Table;
use crate::zmachinery::zz_friend::Capability;
use crate::zmachinery::zz_lib::{
    Form,
    Named as _,
};
use crate::zmachinery::zz_names::NameKey;
use crate::zmachinery::zz_runner::snake_case_of;
use crate::zmachinery::zz_values::{
    FnName,
    N,
    Num,
    Op,
};

impl IntegralFlag {
    /// The operators restricted math turns off: all but `+`, `-`, and `Neg`
    /// (`ADDITIVE_MATH`); their assignments follow them. The restricted profiles
    /// turn them off beside `SATURATING_OFF`.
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

    /// The operators `saturating` has no form of: a clamped remainder or
    /// bit pattern means nothing. Its preset turns them off, and no `with`
    /// names them (ADR 0016).
    pub(crate) const UNSATURATED: &'static [Self] = &[
        Self::MathRem,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::MathNot,
        Self::MathShl,
        Self::MathShr,
    ];

    /// What restricted math turns off besides operators
    /// (`RESTRICTED_OPERATORS`), as `sequential` has it; the `saturating`
    /// preset turns it off beyond `UNSATURATED`. Those profiles also leave
    /// the primitive no built-in capability (`ProfileSpec::primitive`).
    pub(crate) const SATURATING_OFF: &'static [Self] = &[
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

    /// Integer-only flags: off for floats, and an error when enabled there.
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

    /// Float-only flags: off for integers, and an error when enabled there.
    pub(crate) const FLOAT_ONLY_FLAGS: &'static [Self] = &[
        Self::CoreFloat,
        Self::FloatMath,
        Self::Sum,
        Self::Product,
    ];

    /// Totality needs a NaN-free float type.
    pub(crate) const TOTALITY_FLAGS: &'static [Self] = &[
        Self::Eq,
        Self::Ord,
        Self::Hash,
    ];

    /// `Neg`: on by default, settled by signedness.
    pub(crate) const NEG: &'static [Self] = &[Self::MathNeg];

    /// Linear ordering, which circular profiles lack.
    pub(crate) const ORDERING: &'static [Self] = &[
        Self::Ord,
        Self::PartialOrd,
    ];

    /// Closure proofs and their raised budget, which operations that
    /// report failure leave out.
    pub(crate) const PROOFS: &'static [Self] = &[
        Self::Proven,
        Self::MaxProofBudget,
    ];

    /// `(flag, needed)`: the trait of `flag` requires the trait of
    /// `needed`. Settlement turns off a `flag` whose `needed` is off, which
    /// an explicit `with` of `flag` makes an error (`Cfg::deny_flags`).
    pub(crate) const REQUIRES: &'static [(Self, Self)] = &[
        (Self::Eq, Self::PartialEq),
        (Self::Ord, Self::PartialOrd),
        (Self::Ord, Self::Eq),
    ];

    /// What the `counter` preset turns on: the lowest value and the steps
    /// from it. Circular profiles, which have no linear order, deny them.
    pub(crate) const COUNTER: &'static [Self] = &[
        Self::First,
        Self::FnNext,
        Self::FnSaturatingNext,
        Self::FnCheckedNext,
    ];

    /// The clamping constructors: on where the domain is one interval at
    /// every pointer width, an error where asked for otherwise.
    pub(crate) const CLAMPED: &'static [Self] = &[
        Self::FnMakeClamped,
        Self::FnFromF64Clamped,
    ];

    /// The arithmetic `RESTRICTED_OPERATORS` leaves on: `+`, `-`, and
    /// `Neg`. Counters only step by one; limits and
    /// nominal values are never computed.
    pub(crate) const ADDITIVE_MATH: &'static [Self] = &[
        Self::MathAdd,
        Self::MathSub,
        Self::MathNeg,
    ];

    /// The conversions that report failure: `TryFrom` and every
    /// `try_into_*`, also those of the lossless targets, which `into_*`
    /// covers (the `try_into` flag holds them all).
    pub(crate) const FALLIBLE_CONVERSIONS: &'static [Self] = &[Self::TryInto];

    /// The float kind's defaults beyond the rows that are `on`;
    /// `float_math` follows the math provider.
    pub(crate) const FLOAT_DEFAULT_ON: &'static [Self] = &[
        Self::MathNeg,
        Self::CoreFloat,
        Self::FmtExpLower,
        Self::FmtExpUpper,
        Self::Sum,
        Self::Product,
    ];

    /// What the `point` preset turns off beyond the restricted math: points
    /// are not added, negated, summed, or multiplied, and their float
    /// functions follow the same restricted surface.
    pub(crate) const POINT_OFF: &'static [Self] = &[
        Self::MathAdd,
        Self::MathNeg,
        Self::CoreFloat,
        Self::FloatMath,
        Self::Sum,
        Self::Product,
    ];

    /// What the `nominal` preset turns off beyond the restricted math, the
    /// additive math, linear ordering, and the fallible conversions: a
    /// nominal value is only told apart from others, so it has no operator
    /// left and none of the surface that reads it as a quantity (lossless
    /// conversions, radix formatting, `AsRef`, `FromStr`, `map`, the
    /// counter API, the clamping constructors, and the domain constants
    /// `MIN`, `MAX`, and `DOMAIN`). `raw()` stays.
    pub(crate) const NOMINAL_OFF: &'static [Self] = &[
        Self::FmtBinary,
        Self::FmtOctal,
        Self::FmtHexLower,
        Self::FmtHexUpper,
        Self::AsRef,
        Self::FromStr,
        Self::Map,
        Self::Into,
        Self::First,
        Self::FnNext,
        Self::FnSaturatingNext,
        Self::FnCheckedNext,
        Self::FnMakeClamped,
        Self::FnFromF64Clamped,
        Self::DomainConsts,
    ];

    /// The flag of `op`'s operator (`math_*`).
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

    /// The flag of the forward group `table` holds (`core_bits`, …,
    /// `float_math`): the one owner of that correspondence.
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

/// A name integral and float generate.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum IntegralName {
    SealTrait,
    MakeTrait,
    MathTrait,
    BitTrait,
    RelTrait,
    /// `__Within`: the trait whose infallible `make` `of` calls where `Make`
    /// reports failure.
    WithinTrait,
    /// `__Rescale`: the trait whose infallible `make` `rescale` calls.
    RescaleTrait,
    /// `__{Op}Rhs`: the trait a binary operator dispatches its right-hand
    /// sides through.
    RhsTrait(Op),
    /// The local eligibility traits for runtime binary operators.
    MathRhs,
    BitRhs,
    /// `__Token`: the zero-sized seal of the runtime's protocol and operators
    /// (`with = rt`, ADR 0038).
    Token,
    /// `__Producer`: the runtime's `Produce` of a `produce` callback.
    Producer,
    /// `conv_{snake}`: the seal's conversion.
    Conversion,
    /// `make`: the value-type constructor `fn_make` generates.
    MakeFn,
    /// `of`: the friend constructor.
    OfFn,
    /// `try_of`: the friend constructor reporting failure.
    TryOfFn,
    /// `or_panic`: the validating, panicking constructor.
    OrPanic,
    /// `or_err`: validates an operation's `Option` of a raw result.
    OrErr,
    /// `try_make_friend`: validates a friend's raw value and reports a
    /// rejection, where `make` panics on it (`Make::try_make`).
    TryMakeFriendFn,
    /// `into_{type}`: a lossless conversion.
    Into(Num),
    /// `try_into_{type}`: a checked conversion.
    TryInto(Num),
    /// `byte{i}`, `word{i}`, `dword{i}`, `qword{i}`: the `index`th part of
    /// type `part` (`u8` … `u64`).
    BitPart(N, usize),
    /// A forward: the name of the function it forwards to.
    Fn(FnName),
    /// `checked_{name}`: a forward's checked form where core has none.
    CheckedFn(FnName),
    /// `proven`: the constructor of results a closure proof, or saturation
    /// into the domain, shows valid.
    ProvenFn,
    /// `is_valid`: the type's validation of a raw value, which every
    /// validating constructor calls.
    IsValidFn,
    /// `within`: the constructor for proven `Within` sources.
    WithinFn,
    /// `WITHIN_PROOF_{n}`: the `n`th `Within` friend's proof.
    WithinProof(usize),
    /// `within_check`: a `Within` friend's proof against the target,
    /// which each proof constant calls with its source's published items.
    WithinCheckFn,
    /// `raw`: the value as its primitive, under this name on every
    /// wrapper.
    RawFn,
    /// `within_raw`: a source's signedness and bit width.
    WithinRaw,
    /// `within_form`: a source's form, if it has one.
    WithinForm,
    /// `within_no_form`: why a source has no form.
    WithinNoForm,
    /// `within_table`: an 8-bit source's validation table.
    WithinTable,
    /// `within_read`: a source built from a raw value that another typekin
    /// type stored, `None` where validation rejects it.
    WithinReadFn,
    /// `voucher`: whether a source vouches for what it publishes
    /// (`typekin::proof::Voucher`).
    VoucherFn,
    /// `{Type}Items`: the carrier, beside the item (ADR 0026).
    Items,
    /// `__TYPEKIN`: the handle, the carrier as the type's associated
    /// constant.
    Handle,
    /// `IMPLIED_{n}`: which checks the `n`th `typekin` friend's
    /// domain implies.
    TypekinImplied(usize),
    /// `friend_{n}`: the constructor of the `n`th `typekin` friend.
    TypekinFn(usize),
    /// `friend_try_{n}`: its constructor reporting a rejection, where
    /// `friend_{n}` panics on it.
    TypekinTryFn(usize),
    /// `REFINE_PROOF`: the proof that `refine`'s callbacks reject
    /// every value its set admits outside `domain`.
    RefineProof,
    /// `CLOSURE_PROOF_{n}`: the `n`th enumerated `prove` entry's
    /// proof.
    ClosureProof(usize),
    /// `__{Type}Storage`: the enum of enum storage.
    StorageEnum,
    /// `FIRST`: a counter's lowest valid value.
    FirstConst,
    /// `MIN`: the smallest valid value.
    MinConst,
    /// `MAX`: the largest valid value.
    MaxConst,
    /// `DOMAIN`: the domain as written.
    DomainConst,
    /// `next`: the value after a counter's.
    NextFn,
    /// `saturating_next`: `next`, or the value itself where `next` fails.
    SaturatingNextFn,
    /// `checked_next`: `next` as an `Option`, `None` where `next` fails.
    CheckedNextFn,
    /// `rescale`: the constructor from a `Rescale` friend.
    RescaleFn,
    /// `rescaled`: the constructor of rescaled values, which skips
    /// validation.
    RescaledFn,
    /// `RESCALE_{n}`: the `n`th `Rescale` friend's source and
    /// target hulls.
    RescaleHulls(usize),
    /// `make_clamped`: the raw value clamped into the domain.
    MakeClampedFn,
    /// `from_f64_clamped`: an `f64` rounded and clamped into the domain.
    FromF64ClampedFn,
    /// `error = Name`: the error enum of fallible results. Only a chosen
    /// name is generated.
    Error,
    /// `{Type}ParseError`: `FromStr::Err` under `error = Name`.
    ParseError,
}

impl NameKey for IntegralName {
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
            Self::WithinCheckFn => "within_check".to_string(),
            Self::RawFn => "raw".to_string(),
            Self::WithinRaw => "within_raw".to_string(),
            Self::WithinForm => "within_form".to_string(),
            Self::WithinNoForm => "within_no_form".to_string(),
            Self::WithinTable => "within_table".to_string(),
            Self::WithinReadFn => "within_read".to_string(),
            Self::VoucherFn => "voucher".to_string(),
            Self::Items => items_name(&owner.unraw().to_string()),
            Self::Handle => HANDLE.to_string(),
            Self::TypekinImplied(index) => {
                format!("IMPLIED_{index}")
            }
            Self::TypekinFn(index) => format!("friend_{index}"),
            Self::TypekinTryFn(index) => format!("friend_try_{index}"),
            Self::RefineProof => "REFINE_PROOF".to_string(),
            Self::ClosureProof(index) => {
                format!("CLOSURE_PROOF_{index}")
            }
            Self::FirstConst => "FIRST".to_string(),
            Self::MinConst => "MIN".to_string(),
            Self::MaxConst => "MAX".to_string(),
            Self::DomainConst => "DOMAIN".to_string(),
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

impl From<FnName> for IntegralName {
    fn from(function: FnName) -> Self {
        return Self::Fn(function);
    }
}

impl From<(Form, FnName)> for IntegralName {
    fn from((form, function): (Form, FnName)) -> Self {
        return match form {
            Form::Regular => Self::Fn(function),
            Form::Checked => Self::CheckedFn(function),
            Form::Try => unreachable!("integral generates no `try_` forwards"),
        };
    }
}

pub(crate) type IntegralFlags = Flags<IntegralFlag>;

/// An integral `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum IntegralFlag {
    Range,
    AsRef,
    BitAccess,
    Clone,
    Copy,
    Debug,
    /// `Default` through validation, panicking when it rejects zero: for
    /// `valid` callbacks, which typekin cannot decide.
    DefaultOrPanic,
    Display,
    Hash,
    Eq,
    FmtBinary,
    FmtHexLower,
    FmtHexUpper,
    FmtOctal,
    FromStr,
    /// The bit queries and bit-level operations (`count_ones`, `ilog2`,
    /// `rotate_left`, …) and `BITS`.
    CoreBits,
    /// The byte-order conversions (`to_be_bytes`, `from_le`, …).
    CoreBytes,
    /// The arithmetic beyond the operators (`abs`, `pow`, `div_euclid`,
    /// `midpoint`, …) and its checked forms.
    CoreMath,
    /// `wrapping_*`.
    CoreWrapping,
    /// `saturating_*`.
    CoreSaturating,
    /// `overflowing_*`.
    CoreOverflowing,
    /// `strict_*`.
    CoreStrict,
    /// The `u8` ASCII forwards (`is_ascii_digit`, `to_ascii_uppercase`, …).
    CoreAscii,
    Into,
    Map,
    Ord,
    PartialEq,
    PartialOrd,
    /// `PartialEq<W>` and `PartialOrd<W>` for the primitive (`u8 == W`)
    /// where it is a `Rel` friend; opt-in, since an impl on a primitive
    /// breaks the inference of `u8 == "5".parse().unwrap()` in every crate
    /// that sees it (ADR 0024).
    PrimitiveLeft,
    Serde,
    TryInto,
    /// `f32` and `f64` among the targets of `into` and `try_into`: a preset
    /// that the bitflag value type turns off (ADR 0028).
    IntoFloat,
    LitMacro,
    NonZero,
    /// Closure proofs, on by default for every integer.
    Proven,
    /// The closure-proof work raised from `DEFAULT_WORK` to `MAX_WORK`
    /// operand part pairs at every width.
    MaxProofBudget,
    /// A checked form (`checked_*`) for every operation, also those that
    /// cannot fail.
    CheckedAll,
    /// `FIRST`, the lowest valid value.
    First,
    /// `next`: `self + 1`, checked and validated.
    FnNext,
    /// `saturating_next`: `next`, or `self` where `next` fails.
    FnSaturatingNext,
    /// `checked_next`: `next`, or `None` where `next` fails.
    FnCheckedNext,
    /// `MIN`, `MAX`, and `DOMAIN`: `MIN` and `MAX` where they are found at
    /// expansion, `DOMAIN`, the domain as written, where there is one.
    DomainConsts,
    /// `make_clamped`: the raw value clamped into a domain that is one
    /// interval.
    FnMakeClamped,
    /// `from_f64_clamped`: an `f64` rounded half away from zero and clamped
    /// into a domain that is one interval.
    FnFromF64Clamped,
    // Float kind: on by default for floats (see `Kind::Float`), rejected
    // or opt-in for integers.
    MathNeg,
    CoreFloat,
    FloatMath,
    FmtExpLower,
    FmtExpUpper,
    Sum,
    Product,
    /// `+=` and the other assignments, each beside its operator.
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
    SelfMath,
    SelfBit,
    /// The runtime traits' impls (ADR 0038).
    Rt,
    /// Every nightly-only item that is no constness (ADR 0010): `Step`
    /// where a step cannot fail, `::core::fNN::math` as the float math
    /// provider, `storage = pattern`, and `funnel_shl`/`funnel_shr`.
    /// `konst = nightly` stays separate.
    Nightly,
    HumanReadable,
}

impl Flag for IntegralFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::preset_off(Self::Range, "range"),
        FlagRow::on(Self::AsRef, "as_ref"),
        FlagRow::on(Self::BitAccess, "bit_access"),
        FlagRow::on(Self::Clone, "clone"),
        FlagRow::on(Self::Copy, "copy"),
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
        FlagRow::preset_on(Self::Map, "map"),
        FlagRow::on(Self::Ord, "ord"),
        FlagRow::on(Self::PartialEq, "partial_eq"),
        FlagRow::on(Self::PartialOrd, "partial_ord"),
        FlagRow::off(Self::PrimitiveLeft, "primitive_left"),
        FlagRow::off(Self::Serde, "serde"),
        FlagRow::on(Self::TryInto, "try_into"),
        FlagRow::preset_on(Self::IntoFloat, "into_float"),
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::off(Self::NonZero, "non_zero"),
        FlagRow::off(Self::Proven, "proven"),
        FlagRow::off(Self::MaxProofBudget, "max_proof_budget"),
        FlagRow::off(Self::CheckedAll, "checked_all"),
        FlagRow::preset_off(Self::First, "first"),
        FlagRow::preset_off(Self::FnNext, "fn_next"),
        FlagRow::preset_off(Self::FnSaturatingNext, "fn_saturating_next"),
        FlagRow::preset_off(Self::FnCheckedNext, "fn_checked_next"),
        FlagRow::on(Self::DomainConsts, "domain_consts"),
        FlagRow::preset_on(Self::FnMakeClamped, "fn_make_clamped"),
        FlagRow::preset_on(Self::FnFromF64Clamped, "fn_from_f64_clamped"),
        FlagRow::preset_off(Self::MathNeg, "math_neg"),
        FlagRow::off(Self::CoreFloat, "core_float"),
        FlagRow::off(Self::FloatMath, "float_math"),
        FlagRow::off(Self::FmtExpLower, "fmt_exp_lower"),
        FlagRow::off(Self::FmtExpUpper, "fmt_exp_upper"),
        FlagRow::off(Self::Sum, "sum"),
        FlagRow::off(Self::Product, "product"),
        FlagRow::on(Self::Assign, "assign"),
        FlagRow::preset_on(Self::MathAdd, "math_add"),
        FlagRow::preset_on(Self::MathAnd, "math_and"),
        FlagRow::preset_on(Self::MathDiv, "math_div"),
        FlagRow::preset_on(Self::MathMul, "math_mul"),
        FlagRow::preset_on(Self::MathNot, "math_not"),
        FlagRow::preset_on(Self::MathOr, "math_or"),
        FlagRow::preset_on(Self::MathRem, "math_rem"),
        FlagRow::preset_on(Self::MathShl, "math_shl"),
        FlagRow::preset_on(Self::MathShr, "math_shr"),
        FlagRow::preset_on(Self::MathSub, "math_sub"),
        FlagRow::preset_on(Self::MathXor, "math_xor"),
        FlagRow::on(Self::SelfMath, "self_math"),
        FlagRow::on(Self::SelfBit, "self_bit"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Nightly, "nightly"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <IntegralFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};
