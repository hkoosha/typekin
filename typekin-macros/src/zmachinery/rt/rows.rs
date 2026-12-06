//! The runtime's traits over the forward rows (ADR 0051): each row of
//! `CORE_INT`, `CORE_FLOAT`, `FLOAT_MATH`, and `CORE_ASCII` is a method of one
//! primitive trait (`typekin::rt::num`) and, where a family's wrapper forwards
//! it under `rt`, of one wrapper trait whose default method calls the
//! primitive's. The generator writes both from this table; the integral
//! emitter reads which wrapper trait holds a row.

use crate::zmachinery::zz_forward::{
    CoreFwd,
    FwdKonst,
    Gate,
    Sign,
    Table,
};
use crate::zmachinery::zz_lib::Named as _;
use crate::zmachinery::zz_values::{
    F,
    N,
    Num,
};

/// The primitives a primitive trait is implemented for.
#[derive(Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Prims {
    Ints,
    SignedInts,
    UnsignedInts,
    Floats,
    /// `u8`, the ASCII byte.
    Byte,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Prims {
    pub(crate) fn items(self) -> Vec<Num> {
        let ints = |signed: Option<bool>| {
            return N::items()
                .filter(|it| signed.is_none_or(|it_is| it.is_signed() == it_is))
                .map(Num::Int)
                .collect::<Vec<_>>();
        };
        return match self {
            Self::Ints => ints(None),
            Self::SignedInts => ints(Some(true)),
            Self::UnsignedInts => ints(Some(false)),
            Self::Floats => F::items().map(Num::Float).collect(),
            Self::Byte => vec![Num::Int(N::U008)],
        };
    }
}

/// What a primitive trait holds besides its rows.
#[derive(Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Extras {
    None,
    /// `BITS`, `MIN`, `MAX`, `ZERO`, `ONE`, `is_zero`, and core's checked
    /// operators.
    Int,
    /// `CORE_FLOAT_CONSTS`.
    Float,
}

/// Where the primitive functions of a trait's rows come from, and so what
/// the runtime needs for them.
#[derive(Clone, Copy, Eq, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Provider {
    /// `core`'s inherent methods: always there.
    Core,
    /// The float math `::core::fNN::math` has: the runtime's `nightly`
    /// module calls it, the stable one `std`'s inherent methods, under the
    /// runtime's `std` feature.
    Math,
    /// `std`'s inherent float methods only: the runtime's `std` feature.
    Std,
}

/// The wrapper trait of a row trait: a wrapper whose raw type implements the
/// primitive trait gets its rows as default methods.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct Wrapper {
    pub(crate) name: &'static str,
    pub(crate) doc: &'static str,
}

/// The rows of `table` for `sign` and `gate` whose primitive function is
/// `const` (`konst`) or not: a `const impl` needs every method `const`, so
/// the others get traits of their own, and a wrapper implements a gated
/// trait only where its gate holds.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct RowTrait {
    /// The primitive trait, in `typekin::rt::num`.
    pub(crate) name: &'static str,
    pub(crate) doc: &'static str,
    /// The primitive trait it extends; `Copy` for a root.
    pub(crate) supertrait: Option<&'static str>,
    pub(crate) table: Table,
    pub(crate) sign: Sign,
    /// The gate of its rows: `Always` (with `NightlyKonst` rows in the
    /// nightly module), `Unordered`, or `Std`.
    pub(crate) gate: Gate,
    pub(crate) konst: bool,
    pub(crate) provider: Provider,
    pub(crate) prims: Prims,
    pub(crate) extras: Extras,
    pub(crate) wrapper: Wrapper,
}

/// The row traits, in output order; a supertrait comes first.
pub(crate) const ROW_TRAITS: &[RowTrait] = &[
    RowTrait {
        name: "Int",
        doc: "A primitive integer: the functions typekin forwards for every \
            integer, core's checked operators, and its constants.",
        supertrait: None,
        table: Table::CoreInt,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Ints,
        extras: Extras::Int,
        wrapper: Wrapper {
            name: "CoreInt",
            doc: "An integer wrapper's `core_int` functions: the primitive's, \
                with every `Self` result validated.",
        },
    },
    RowTrait {
        name: "SignedInt",
        doc: "A signed primitive integer: the functions only signed integers \
            have.",
        supertrait: Some("Int"),
        table: Table::CoreInt,
        sign: Sign::Signed,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::SignedInts,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "SignedCoreInt",
            doc: "The `core_int` functions of a signed integer wrapper.",
        },
    },
    RowTrait {
        name: "UnsignedInt",
        doc: "An unsigned primitive integer: the functions only unsigned \
            integers have.",
        supertrait: Some("Int"),
        table: Table::CoreInt,
        sign: Sign::Unsigned,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::UnsignedInts,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "UnsignedCoreInt",
            doc: "The `core_int` functions of an unsigned integer wrapper.",
        },
    },
    RowTrait {
        name: "UnsignedIntNonConst",
        doc: "The functions of an unsigned primitive integer that are not \
            `const`.",
        supertrait: Some("UnsignedInt"),
        table: Table::CoreInt,
        sign: Sign::Unsigned,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Core,
        prims: Prims::UnsignedInts,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "UnsignedCoreIntNonConst",
            doc: "The `core_int` functions of an unsigned integer wrapper that \
                are not `const`.",
        },
    },
    RowTrait {
        name: "Float",
        doc: "A primitive float: the functions typekin forwards for every \
            float, and its constants.",
        supertrait: None,
        table: Table::CoreFloat,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Floats,
        extras: Extras::Float,
        wrapper: Wrapper {
            name: "CoreFloat",
            doc: "A float wrapper's `core_float` functions and constants: the \
                primitive's, with every `Self` result validated.",
        },
    },
    RowTrait {
        name: "FloatUnordered",
        doc: "`min`, `max`, and `clamp` of a primitive float: the functions \
            `Ord` provides for a wrapper that has it.",
        supertrait: Some("Float"),
        table: Table::CoreFloat,
        sign: Sign::Any,
        gate: Gate::Unordered,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Floats,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "CoreFloatUnordered",
            doc: "`min`, `max`, and `clamp` of a float wrapper without `Ord`.",
        },
    },
    RowTrait {
        name: "FloatNonConst",
        doc: "The functions of a primitive float that are not `const`.",
        supertrait: Some("Float"),
        table: Table::CoreFloat,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Core,
        prims: Prims::Floats,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "CoreFloatNonConst",
            doc: "The `core_float` functions of a float wrapper that are not \
                `const`.",
        },
    },
    RowTrait {
        name: "FloatMath",
        doc: "The float math `::core::fNN::math` has that is `const`: the \
            rounding family and `mul_add`.",
        supertrait: Some("Float"),
        table: Table::FloatMath,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Math,
        prims: Prims::Floats,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "FloatMath",
            doc: "A float wrapper's `float_math` functions that are `const`, \
                with every result validated.",
        },
    },
    RowTrait {
        name: "FloatMathNonConst",
        doc: "The float math `::core::fNN::math` has that is not `const`.",
        supertrait: Some("FloatMath"),
        table: Table::FloatMath,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Math,
        prims: Prims::Floats,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "FloatMathNonConst",
            doc: "A float wrapper's `float_math` functions that are not \
                `const`.",
        },
    },
    RowTrait {
        name: "FloatMathStd",
        doc: "The float math only `std` has: powers, logarithms, and the \
            trigonometric functions.",
        supertrait: Some("FloatMath"),
        table: Table::FloatMath,
        sign: Sign::Any,
        gate: Gate::Std,
        konst: false,
        provider: Provider::Std,
        prims: Prims::Floats,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "FloatMathStd",
            doc: "A float wrapper's `float_math` functions under `math = std`.",
        },
    },
    RowTrait {
        name: "Ascii",
        doc: "`u8` as an ASCII byte: the queries and case conversions.",
        supertrait: None,
        table: Table::CoreAscii,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Byte,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "CoreAscii",
            doc: "A `u8` wrapper's `core_ascii` functions: the queries, and \
                the case conversions validated.",
        },
    },
    RowTrait {
        name: "AsciiNonConst",
        doc: "The functions of an ASCII byte that are not `const`.",
        supertrait: Some("Ascii"),
        table: Table::CoreAscii,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Core,
        prims: Prims::Byte,
        extras: Extras::None,
        wrapper: Wrapper {
            name: "CoreAsciiNonConst",
            doc: "The `core_ascii` functions of a `u8` wrapper that are not \
                `const`.",
        },
    },
];

impl RowTrait {
    /// Whether `row` of `table` is a method of this trait in the runtime's
    /// `nightly` module or its stable one: its table, sign, gate, and
    /// constness; a `NightlyKonst` row only in the nightly module.
    pub(crate) fn includes(
        &self,
        table: Table,
        row: &CoreFwd,
        nightly: bool,
    ) -> bool {
        let konst = !matches!(row.konst, FwdKonst::Never);
        let gated = match (row.when.gate, self.gate) {
            (Gate::Always, Gate::Always)
            | (Gate::Unordered, Gate::Unordered)
            | (Gate::Std, Gate::Std) => true,
            (Gate::NightlyKonst, Gate::Always) => nightly,
            _ => false,
        };
        return table == self.table
            && row.when.sign == self.sign
            && konst == self.konst
            && gated;
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn supertrait(&self) -> Option<&'static RowTrait> {
        let name = self.supertrait?;
        return ROW_TRAITS.iter().find(|it| it.name == name);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rows(
        &self,
        nightly: bool,
    ) -> impl Iterator<Item = &'static CoreFwd> {
        return self
            .table
            .rows()
            .iter()
            .filter(move |row| self.includes(self.table, row, nightly));
    }

    /// The row trait holding `row` of `table` in both modules: `None` for a
    /// row only the nightly module has, which no wrapper impl may override.
    pub(crate) fn of(
        table: Table,
        row: &CoreFwd,
    ) -> Option<&'static RowTrait> {
        return ROW_TRAITS.iter().find(|it| {
            return it.includes(table, row, false)
                && it.includes(table, row, true);
        });
    }

    /// The runtime feature its stable or nightly module needs for it:
    /// `std`'s float methods, except where the nightly module reads
    /// `::core::fNN::math`.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn needs_std(
        &self,
        nightly: bool,
    ) -> bool {
        return match self.provider {
            Provider::Core => false,
            Provider::Math => !nightly,
            Provider::Std => true,
        };
    }
}
