//! The facet crate's traits over the forward rows (ADR 0038): each row of the
//! integer tables (`CORE_BITS`, …), `CORE_FLOAT`, `FLOAT_MATH`, and
//! `CORE_ASCII` is a method of one primitive trait (`typekin::facet::num`) and,
//! where a family's type forwards it under `external`, of the type trait of
//! its table on that primitive trait, whose default method calls the
//! primitive's. The generator writes both from this table; the integral
//! emitter reads which type trait holds a row.

use std::sync::LazyLock;

use crate::zmachinery::forward::{
    CoreFwd,
    Gate,
    Sign,
    Table,
};
use crate::zmachinery::lib::Named as _;
use crate::zmachinery::values::{
    F,
    N,
    Num,
    OPS,
    Op,
    OpKind,
};

/// Binary dispatch groups shared by the facet renderer and the type.
/// A group's associated types follow its rows in `OPS` order.
pub(crate) const SLOT_GROUPS: [(OpKind, &str); 2] = [
    (OpKind::Arith, "MathSlots"),
    (OpKind::Bitwise, "BitSlots"),
];

/// One type's facet dispatch and checked extensions. The checked
/// slots follow `OPS`, independently of the order the traits are rendered.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct MathOps {
    pub(crate) unary: bool,
    pub(crate) shift: bool,
    pub(crate) checked: [bool; OPS.len()],
}

impl MathOps {
    /// Short spellings for common selections. Match the actual routes,
    /// not the overlay: proofs and disabled operators can change them.
    pub(crate) const ALIASES: &[(&str, Self)] = &{
        let mut shifts = Self {
            unary: false,
            shift: true,
            checked: [false; OPS.len()],
        };
        shifts.checked[Op::Shl as usize] = true;
        shifts.checked[Op::Shr as usize] = true;
        let mut integer = shifts;
        integer.unary = true;
        let mut float = Self {
            unary: true,
            shift: false,
            checked: [false; OPS.len()],
        };
        let mut i = 0;
        while i < OPS.len() {
            if matches!(OPS[i].kind, OpKind::Arith) {
                integer.checked[i] = true;
                float.checked[i] = true;
            }
            i += 1;
        }
        let mut signed = integer;
        signed.checked[Op::Neg as usize] = true;
        float.checked[Op::Neg as usize] = true;
        [
            ("DefaultIntegerOps", integer),
            ("DefaultSignedOps", signed),
            ("CheckedFloatOps", float),
            ("ShiftOps", shifts),
        ]
    };

    pub(crate) fn flags(&self) -> impl Iterator<Item = bool> {
        return [
            self.unary,
            self.shift,
        ]
        .into_iter()
        .chain(self.checked.iter().copied());
    }
}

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
}

/// Where the primitive functions of a trait's rows come from, and so what
/// the facet crate needs for them.
#[derive(Clone, Copy, Eq, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Provider {
    /// `core`'s inherent methods: always there.
    Core,
    /// The float math `::core::fNN::math` has: the facet crate's `nightly`
    /// module calls it, the stable one `std`'s inherent methods, under the
    /// facet's `std` feature.
    Math,
    /// `std`'s inherent float methods only: the facet crate's `std` feature.
    Std,
}

/// A type trait of a row trait: a type whose raw type implements the
/// primitive trait gets the rows of `table` as default methods, where the
/// table's flag is on.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct TypeTrait {
    pub(crate) table: Table,
    pub(crate) name: &'static str,
    pub(crate) doc: &'static str,
    /// The type trait it extends; `None`: only `Typekin`.
    pub(crate) supertrait: Option<&'static str>,
    /// The primitive's constants it repeats, each with its type.
    pub(crate) consts: &'static [(&'static str, &'static str)],
}

/// The rows of `sign` and `gate` whose primitive function is `const`
/// (`konst`) or not, of the tables its type traits hold: a `const impl`
/// needs every method `const`, so the others get traits of their own, and a
/// type implements a gated trait only where its gate holds.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct RowTrait {
    /// The primitive trait, in `typekin::facet::num`.
    pub(crate) name: &'static str,
    pub(crate) doc: &'static str,
    /// The primitive trait it extends; `Copy` for a root.
    pub(crate) supertrait: Option<&'static str>,
    pub(crate) sign: Sign,
    /// The gate of its rows: `Always` (with `Nightly` rows in the nightly
    /// module), `Unordered`, or `Std`.
    pub(crate) gate: Gate,
    pub(crate) konst: bool,
    pub(crate) provider: Provider,
    pub(crate) prims: Prims,
    pub(crate) extras: Extras,
    /// One per table, in output order.
    pub(crate) type_traits: &'static [TypeTrait],
}

/// A type trait without constants.
const fn type_trait(
    table: Table,
    name: &'static str,
    doc: &'static str,
    supertrait: Option<&'static str>,
) -> TypeTrait {
    return TypeTrait {
        table,
        name,
        doc,
        supertrait,
        consts: &[],
    };
}

/// The row traits, in output order; a supertrait comes first.
pub(crate) const ROW_TRAITS: &[RowTrait] = &[
    RowTrait {
        name: "Int",
        doc: "A primitive integer: the functions typekin forwards for every \
            integer, core's checked operators, and its constants.",
        supertrait: None,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Ints,
        extras: Extras::Int,
        type_traits: &[
            TypeTrait {
                consts: &[("BITS", "u32")],
                ..type_trait(
                    Table::CoreBits,
                    "CoreBits",
                    "An integer-backed type's `core_bits` functions and \
                    `BITS`: the primitive's, with every `Self` result \
                    validated.",
                    None,
                )
            },
            type_trait(
                Table::CoreBytes,
                "CoreBytes",
                "An integer-backed type's `core_bytes` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
            type_trait(
                Table::CoreMath,
                "CoreMath",
                "An integer-backed type's `core_math` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
            type_trait(
                Table::CoreWrapping,
                "CoreWrapping",
                "An integer-backed type's `core_wrapping` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
            type_trait(
                Table::CoreSaturating,
                "CoreSaturating",
                "An integer-backed type's `core_saturating` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
            type_trait(
                Table::CoreOverflowing,
                "CoreOverflowing",
                "An integer-backed type's `core_overflowing` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
            type_trait(
                Table::CoreStrict,
                "CoreStrict",
                "An integer-backed type's `core_strict` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
        ],
    },
    RowTrait {
        name: "SignedInt",
        doc: "A signed primitive integer: the functions only signed integers \
            have.",
        supertrait: Some("Int"),
        sign: Sign::Signed,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::SignedInts,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreBits,
                "SignedCoreBits",
                "The `core_bits` functions of a signed integer-backed type.",
                Some("CoreBits"),
            ),
            type_trait(
                Table::CoreMath,
                "SignedCoreMath",
                "The `core_math` functions of a signed integer-backed type.",
                Some("CoreMath"),
            ),
            type_trait(
                Table::CoreWrapping,
                "SignedCoreWrapping",
                "The `core_wrapping` functions of a signed integer-backed \
                type.",
                Some("CoreWrapping"),
            ),
            type_trait(
                Table::CoreSaturating,
                "SignedCoreSaturating",
                "The `core_saturating` functions of a signed integer-backed \
                type.",
                Some("CoreSaturating"),
            ),
            type_trait(
                Table::CoreOverflowing,
                "SignedCoreOverflowing",
                "The `core_overflowing` functions of a signed \
                integer-backed type.",
                Some("CoreOverflowing"),
            ),
            type_trait(
                Table::CoreStrict,
                "SignedCoreStrict",
                "The `core_strict` functions of a signed integer-backed type.",
                Some("CoreStrict"),
            ),
        ],
    },
    RowTrait {
        name: "UnsignedInt",
        doc: "An unsigned primitive integer: the functions only unsigned \
            integers have.",
        supertrait: Some("Int"),
        sign: Sign::Unsigned,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::UnsignedInts,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreBits,
                "UnsignedCoreBits",
                "The `core_bits` functions of an unsigned integer-backed type.",
                Some("CoreBits"),
            ),
            type_trait(
                Table::CoreMath,
                "UnsignedCoreMath",
                "The `core_math` functions of an unsigned integer-backed type.",
                Some("CoreMath"),
            ),
        ],
    },
    RowTrait {
        name: "UnsignedIntNonConst",
        doc: "The functions of an unsigned primitive integer that are not \
            `const`.",
        supertrait: Some("UnsignedInt"),
        sign: Sign::Unsigned,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Core,
        prims: Prims::UnsignedInts,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreMath,
                "UnsignedCoreMathNonConst",
                "The `core_math` functions of an unsigned integer-backed type \
                that are not `const`.",
                Some("UnsignedCoreMath"),
            ),
        ],
    },
    RowTrait {
        name: "Float",
        doc: "A primitive float: the functions typekin forwards for every \
            float.",
        supertrait: None,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Floats,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreFloat,
                "CoreFloat",
                "A float-backed type's `core_float` functions: the \
                primitive's, with every `Self` result validated.",
                None,
            ),
        ],
    },
    RowTrait {
        name: "FloatUnordered",
        doc: "`min`, `max`, and `clamp` of a primitive float: the functions \
            `Ord` provides for a type that has it.",
        supertrait: Some("Float"),
        sign: Sign::Any,
        gate: Gate::Unordered,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Floats,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreFloat,
                "CoreFloatUnordered",
                "`min`, `max`, and `clamp` of a float-backed type without \
                `Ord`.",
                Some("CoreFloat"),
            ),
        ],
    },
    RowTrait {
        name: "FloatNonConst",
        doc: "The functions of a primitive float that are not `const`.",
        supertrait: Some("Float"),
        sign: Sign::Any,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Core,
        prims: Prims::Floats,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreFloat,
                "CoreFloatNonConst",
                "The `core_float` functions of a float-backed type that are \
                not `const`.",
                Some("CoreFloat"),
            ),
        ],
    },
    RowTrait {
        name: "FloatMath",
        doc: "The float math `::core::fNN::math` has that is `const`: the \
            rounding family and `mul_add`.",
        supertrait: Some("Float"),
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Math,
        prims: Prims::Floats,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::FloatMath,
                "FloatMath",
                "A float-backed type's `float_math` functions that are \
                `const`, with every result validated.",
                Some("CoreFloat"),
            ),
        ],
    },
    RowTrait {
        name: "FloatMathNonConst",
        doc: "The float math `::core::fNN::math` has that is not `const`.",
        supertrait: Some("FloatMath"),
        sign: Sign::Any,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Math,
        prims: Prims::Floats,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::FloatMath,
                "FloatMathNonConst",
                "A float-backed type's `float_math` functions that are not \
                `const`.",
                Some("FloatMath"),
            ),
        ],
    },
    RowTrait {
        name: "FloatMathStd",
        doc: "The float math only `std` has: powers, logarithms, and the \
            trigonometric functions.",
        supertrait: Some("FloatMath"),
        sign: Sign::Any,
        gate: Gate::Std,
        konst: false,
        provider: Provider::Std,
        prims: Prims::Floats,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::FloatMath,
                "FloatMathStd",
                "A float-backed type's `float_math` functions under \
                `math = std`.",
                Some("FloatMath"),
            ),
        ],
    },
    RowTrait {
        name: "Ascii",
        doc: "`u8` as an ASCII byte: the queries and case conversions.",
        supertrait: None,
        sign: Sign::Any,
        gate: Gate::Always,
        konst: true,
        provider: Provider::Core,
        prims: Prims::Byte,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreAscii,
                "CoreAscii",
                "A `u8`-backed type's `core_ascii` functions: the queries, \
                and the case conversions validated.",
                None,
            ),
        ],
    },
    RowTrait {
        name: "AsciiNonConst",
        doc: "The functions of an ASCII byte that are not `const`.",
        supertrait: Some("Ascii"),
        sign: Sign::Any,
        gate: Gate::Always,
        konst: false,
        provider: Provider::Core,
        prims: Prims::Byte,
        extras: Extras::None,
        type_traits: &[
            type_trait(
                Table::CoreAscii,
                "CoreAsciiNonConst",
                "The `core_ascii` functions of a `u8`-backed type that are not \
            `const`.",
                Some("CoreAscii"),
            ),
        ],
    },
];

/// One independent right per type trait, not per table: a proof can
/// override `CoreFloat` without overriding `CoreFloatNonConst`.
#[derive(Clone, Copy)]
pub(crate) enum CoreSlot {
    TryMap,
    Map,
    TryIntoPrim,
    Forward(&'static RowTrait, &'static TypeTrait),
}

impl CoreSlot {
    pub(crate) fn name(self) -> &'static str {
        return match self {
            Self::TryMap => "TryMap",
            Self::Map => "Map",
            Self::TryIntoPrim => "TryIntoPrim",
            Self::Forward(_, it) => it.name,
        };
    }
}

const CORE_COUNT: usize = {
    let mut count = 3;
    let mut i = 0;
    while i < ROW_TRAITS.len() {
        count += ROW_TRAITS[i].type_traits.len();
        i += 1;
    }
    count
};

pub(crate) fn core_slots() -> impl Iterator<Item = CoreSlot> {
    let rows = ROW_TRAITS.iter().flat_map(|owner| {
        owner
            .type_traits
            .iter()
            .map(move |it| CoreSlot::Forward(owner, it))
    });
    return [
        CoreSlot::TryMap,
        CoreSlot::Map,
        CoreSlot::TryIntoPrim,
    ]
    .into_iter()
    .chain(rows);
}

#[derive(Default, PartialEq, Eq)]
pub(crate) struct CoreOps(pub(crate) [bool; CORE_COUNT]);

impl CoreOps {
    fn enable(
        &mut self,
        name: &str,
    ) {
        let index = core_slots()
            .position(|it| it.name() == name)
            .expect("every facet type trait has a slot");
        self.0[index] = true;
    }
}

/// The emitter and facet use the same aliases, including when a
/// type supplies its own conversion or float-query bodies.
pub(crate) static CORE_ALIASES: LazyLock<[(&str, CoreOps); 5]> =
    LazyLock::new(|| {
        let mapped = |extra: &[&str]| {
            let mut ops = CoreOps::default();
            ops.enable("TryMap");
            ops.enable("Map");
            for name in extra {
                ops.enable(name);
            }
            return ops;
        };
        [
            ("MapOps", mapped(&[])),
            (
                "UnsignedBitOps",
                mapped(&[
                    "CoreBits",
                    "UnsignedCoreBits",
                ]),
            ),
            (
                "DefaultUnsignedCore",
                mapped(&[
                    "CoreBits",
                    "UnsignedCoreBits",
                    "CoreBytes",
                    "CoreMath",
                    "UnsignedCoreMath",
                    "UnsignedCoreMathNonConst",
                    "TryIntoPrim",
                ]),
            ),
            (
                "DefaultSignedCore",
                mapped(&[
                    "CoreBits",
                    "SignedCoreBits",
                    "CoreBytes",
                    "CoreMath",
                    "SignedCoreMath",
                    "TryIntoPrim",
                ]),
            ),
            (
                "ValidatedFloatStdOps",
                mapped(&[
                    "CoreFloatNonConst",
                    "FloatMath",
                    "FloatMathNonConst",
                    "FloatMathStd",
                    "TryIntoPrim",
                ]),
            ),
        ]
    });

impl RowTrait {
    /// Whether `row` of `table` is a method of this trait in the facet crate's
    /// `nightly` module or its stable one: a table one of its type traits
    /// holds, and the row's sign, gate, and constness; a `Nightly` row only
    /// in the nightly module.
    pub(crate) fn includes(
        &self,
        table: Table,
        row: &CoreFwd,
        nightly: bool,
    ) -> bool {
        let konst = row.const_trait();
        let gated = match (row.when.gate, self.gate) {
            (Gate::Always, Gate::Always)
            | (Gate::Unordered, Gate::Unordered)
            | (Gate::Std, Gate::Std) => true,
            (Gate::Nightly, Gate::Always) => nightly,
            _ => false,
        };
        return self.type_trait(table).is_some()
            && row.when.sign == self.sign
            && konst == self.konst
            && gated;
    }

    /// The type trait holding `table`'s rows of this trait.
    pub(crate) fn type_trait(
        &self,
        table: Table,
    ) -> Option<&'static TypeTrait> {
        return self.type_traits.iter().find(|it| it.table == table);
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn supertrait(&self) -> Option<&'static RowTrait> {
        let name = self.supertrait?;
        return ROW_TRAITS.iter().find(|it| it.name == name);
    }

    /// The rows of `table` this trait holds.
    pub(crate) fn rows_of(
        &self,
        table: Table,
        nightly: bool,
    ) -> impl Iterator<Item = &'static CoreFwd> {
        return table
            .rows()
            .iter()
            .filter(move |row| self.includes(table, row, nightly));
    }

    /// Every row this trait holds, its type traits' tables in order.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rows(
        &self,
        nightly: bool,
    ) -> impl Iterator<Item = &'static CoreFwd> {
        return self
            .type_traits
            .iter()
            .flat_map(move |it| self.rows_of(it.table, nightly));
    }

    /// The facet feature its stable or nightly module needs for it:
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
