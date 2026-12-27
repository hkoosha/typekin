//! The traits of the facet crate for methods such as `count_ones`.
//!
//! `forward.rs` has a table with all methods that are passed on to the
//! primitive. In the facet crate, there are two traits for them:
//!
//! 1. One for primitives, in `typekin::facet::num`: `Int` has `count_ones`, and
//!    `u8` implements it.
//! 2. One for your types: `CoreBits` also has `count_ones`. It calls the one of
//!    the primitive.
//!
//! This file says which method belongs to which traits. Both the generator of
//! the facet crate and the macro read it.
//!
//! There is not just one pair of traits, because a type doesn't get all
//! methods. Some are only for signed integers, some need `math = std`. And if a
//! trait should be `const`, all of its methods must be.

use std::sync::LazyLock;

use crate::zmachinery::forward::{
    CoreFwd,
    Gate,
    Sign,
    Table,
};
use crate::zmachinery::lib::Named as _;
use crate::zmachinery::runner::ToCollection as _;
use crate::zmachinery::values::{
    F,
    N,
    Num,
    OPS,
    Op,
    OpKind,
};

/// Two groups of operators, and the traits of the facet crate for them. Each
/// trait has an associated type for every operator of its group, in the order of
/// `OPS`.
pub(crate) const SLOT_GROUPS: [(OpKind, &str); 2] = [
    (OpKind::Arith, "MathSlots"),
    (OpKind::Bitwise, "BitSlots"),
];

/// Which operators a type takes from the facet crate.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct MathOps {
    /// Whether `-` and `!` come from there.
    pub(crate) unary: bool,
    /// Whether `<<` and `>>` come from there.
    pub(crate) shift: bool,
    /// The same for methods such as `checked_add`, in the order of `OPS`.
    pub(crate) checked: [bool; OPS.len()],
}

impl MathOps {
    /// Short names for common selections. They are compared with what a type
    /// really uses, because the overlay alone doesn't tell: a proof, for
    /// example, replaces some operators.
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

    /// All of them as a list.
    pub(crate) fn flags(&self) -> impl Iterator<Item = bool> {
        return [
            self.unary,
            self.shift,
        ]
        .into_iter()
        .chain(self.checked.iter().copied());
    }
}

/// The primitives that implement a trait.
#[derive(Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Prims {
    Ints,
    SignedInts,
    UnsignedInts,
    Floats,
    /// Only `u8`, for ASCII.
    Byte,
}

#[cfg_attr(not(test), allow(dead_code))]
impl Prims {
    /// The primitives themselves.
    pub(crate) fn items(self) -> Vec<Num> {
        let ints = |signed: Option<bool>| {
            return N::items()
                .filter(|it| signed.is_none_or(|it_is| it.is_signed() == it_is))
                .map(Num::Int)
                .vec();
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

/// What the trait for primitives has besides the methods in the table.
#[derive(Clone, Copy)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Extras {
    None,
    /// Constants such as `MAX`, and methods such as `is_zero` and
    /// `checked_add`.
    Int,
}

/// Where the methods of the primitives come from.
#[derive(Clone, Copy, Eq, PartialEq)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) enum Provider {
    /// From `core`, so they always exist.
    Core,
    /// From `core::f64::math` in nightly. In stable Rust from `std`, so the
    /// facet crate needs its feature `std`.
    Math,
    /// Always from `std`.
    Std,
}

/// A trait for your types, such as `CoreBits`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct TypeTrait {
    /// Which methods it has.
    pub(crate) table: Table,
    /// Its name.
    pub(crate) name: &'static str,
    /// Its documentation.
    pub(crate) doc: &'static str,
    /// The trait that it needs. `None` if it only needs `Typekin`.
    pub(crate) supertrait: Option<&'static str>,
    /// Constants of the primitive that it also has, and their types.
    pub(crate) consts: &'static [(&'static str, &'static str)],
}

/// A trait for primitives, such as `Int`, and the traits for your types that
/// belong to it.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct RowTrait {
    /// Its name.
    pub(crate) name: &'static str,
    /// Its documentation.
    pub(crate) doc: &'static str,
    /// The trait that it needs. `None` if it only needs `Copy`.
    pub(crate) supertrait: Option<&'static str>,
    /// Whether its methods are for signed or unsigned integers.
    pub(crate) sign: Sign,
    /// The setting that its methods need.
    pub(crate) gate: Gate,
    /// Whether its methods are `const`.
    pub(crate) konst: bool,
    /// Where its methods come from.
    pub(crate) provider: Provider,
    /// The primitives that implement it.
    pub(crate) prims: Prims,
    /// What else it has.
    pub(crate) extras: Extras,
    /// The traits for your types, one for each table.
    pub(crate) type_traits: &'static [TypeTrait],
}

/// A trait for your types that has no constants.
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

/// All traits. If one needs another, the other one comes first.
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

/// Something that a type can take from the facet crate, or write itself. There
/// is one for each trait and not for each table, because a proof can replace
/// the methods of only one trait.
#[derive(Clone, Copy)]
pub(crate) enum CoreSlot {
    TryMap,
    Map,
    TryIntoPrim,
    Forward(&'static RowTrait, &'static TypeTrait),
}

impl CoreSlot {
    /// Its name.
    pub(crate) fn name(self) -> &'static str {
        return match self {
            Self::TryMap => "TryMap",
            Self::Map => "Map",
            Self::TryIntoPrim => "TryIntoPrim",
            Self::Forward(_, it) => it.name,
        };
    }
}

/// How many there are.
const CORE_COUNT: usize = {
    let mut count = 3;
    let mut i = 0;
    while i < ROW_TRAITS.len() {
        count += ROW_TRAITS[i].type_traits.len();
        i += 1;
    }
    count
};

/// All of them.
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

/// Which of them a type takes from the facet crate, in the order of
/// [`core_slots`].
#[derive(Default, PartialEq, Eq)]
pub(crate) struct CoreOps(pub(crate) [bool; CORE_COUNT]);

impl CoreOps {
    /// Adds one of them.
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

/// Short names for common selections. The facet crate declares them, and the
/// generated code uses them.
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
    /// Whether the trait has this method.
    pub(crate) fn includes(
        &self,
        table: Table,
        row: &CoreFwd,
    ) -> bool {
        return self.type_trait(table).is_some()
            && row.when.sign == self.sign
            && row.when.gate == self.gate
            && row.const_trait() == self.konst;
    }

    /// The trait for your types that has the methods of this table.
    pub(crate) fn type_trait(
        &self,
        table: Table,
    ) -> Option<&'static TypeTrait> {
        return self.type_traits.iter().find(|it| it.table == table);
    }

    /// The trait that it needs.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn supertrait(&self) -> Option<&'static RowTrait> {
        let name = self.supertrait?;
        return ROW_TRAITS.iter().find(|it| it.name == name);
    }

    /// The methods it has from this table.
    pub(crate) fn rows_of(
        &self,
        table: Table,
    ) -> impl Iterator<Item = &'static CoreFwd> {
        return table
            .rows()
            .iter()
            .filter(move |row| self.includes(table, row));
    }

    /// All of its methods.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rows(&self) -> impl Iterator<Item = &'static CoreFwd> {
        return self
            .type_traits
            .iter()
            .flat_map(move |it| self.rows_of(it.table));
    }

    /// Whether the facet crate needs its feature `std` for it.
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
