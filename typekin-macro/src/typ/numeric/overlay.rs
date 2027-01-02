//! What each overlay means, such as `overlay = sequential`.
//!
//! - A role, such as `sequential`, chooses how a type calculates, and turns
//!   parts on or off.
//! - A feature, such as `serde`, turns on one group of parts.
//! - Others choose the storage, or what the type does if something fails.
//!
//! There can be several, such as `overlay = [counter, checked, serde]`. They
//! work like layers: a later one wins, but only for what it changes.

use std::collections::BTreeMap;

use proc_macro2::{
    Span,
    TokenStream,
};
use syn::parse::{
    Parse,
    ParseStream,
    Parser as _,
};
use syn::spanned::Spanned as _;
use syn::{
    ItemStruct,
    Type,
};
use testable::testable;

use crate::machinery::flags::{
    Feature,
    Features,
    Flag,
    Flags,
    Group,
    PartName,
};
use crate::machinery::friend::Capability;
use crate::machinery::hide::expand_hideable;
use crate::machinery::lib::{
    self as zz,
    Named,
    assert_in_order,
};
use crate::machinery::runner::MkErr;
use crate::machinery::values::{
    F,
    Op,
};
use crate::typ::numeric::cfg::{
    Cfg,
    Kind,
    Storage,
};
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericFlags,
};
use crate::typ::numeric::maker::ekran;
use crate::typ::numeric::produce::Produce;

/// How the operators calculate.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Arithmetic {
    /// Like the primitive: an overflow panics in debug builds and wraps around
    /// in release builds.
    Primitive,
    /// An overflow always wraps around.
    PrimitiveWrapping,
    /// An overflow always panics.
    Checked,
    /// The result stops at the end of the domain (ADR 0016).
    Saturating,
}

/// An arithmetic of the facet module (ADR 0038). A type names one of them, and
/// gets its operators from there.
#[testable(level = 1)]
pub(crate) struct FacetArith {
    pub(crate) name: &'static str,
    /// `None` for floats, which have only one.
    arithmetic: Option<Arithmetic>,
}

/// Every arithmetic of the facet module.
#[testable]
const FACET_ARITHS: &[FacetArith] = &[
    FacetArith {
        name: "Primitive",
        arithmetic: Some(Arithmetic::Primitive),
    },
    FacetArith {
        name: "Wrapping",
        arithmetic: Some(Arithmetic::PrimitiveWrapping),
    },
    FacetArith {
        name: "Sequential",
        arithmetic: Some(Arithmetic::Checked),
    },
    FacetArith {
        name: "Saturating",
        arithmetic: Some(Arithmetic::Saturating),
    },
    FacetArith {
        name: "Float",
        arithmetic: None,
    },
];

impl FacetArith {
    /// The facet module's name for `arithmetic`.
    pub(crate) fn of(arithmetic: Option<Arithmetic>) -> &'static Self {
        return FACET_ARITHS
            .iter()
            .find(|it| it.arithmetic == arithmetic)
            .expect("every arithmetic has a facet type");
    }
}

/// What an overlay changes about the arithmetic.
#[derive(Clone, Copy)]
enum ArithmeticSay {
    Inherit,
    /// Numbers from small to large, calculated like this.
    Linear(Arithmetic),
    /// Numbers that start again at the beginning, like a clock. `precedes` says
    /// whether the type gets the method with that name.
    Circular {
        precedes: bool,
    },
}

/// What an overlay changes about the primitive as a friend. By default, you can
/// write `a + 1u8` and `a == 1u8`.
enum PrimitiveSay {
    Inherit,
    /// The primitive can do everything again.
    All,
    /// The primitive can do only this. If the list is empty, it is no friend at
    /// all.
    Only(&'static [Capability]),
}

/// Some parts.
enum Parts {
    Groups(&'static [Group]),
    Only(&'static [NumericFlag]),
}

impl Parts {
    fn flags(&self) -> NumericFlags {
        return match self {
            Self::Groups(groups) => {
                let mut flags = NumericFlags::of(&[]);
                for group in *groups {
                    flags.add(NumericFlags::group(*group));
                }
                flags
            }
            Self::Only(parts) => NumericFlags::of(parts),
        };
    }
}

/// Parts that an overlay turns on or off, whatever an earlier one said.
enum PartSay {
    On(Parts),
    Off(Parts),
}

/// Everything that an overlay changes (ADR 0014).
struct OverlaySpec {
    kind: OverlayKind,
    arithmetic: ArithmeticSay,
    parts: &'static [PartSay],
    primitive: PrimitiveSay,
    /// Whether floats can use it.
    float: bool,
    /// Whether it returns errors instead of panicking (ADR 0008).
    checked: bool,
    /// How the value is stored (ADR 0012). `None` changes nothing.
    storage: Option<Storage>,
}

/// What a type keeps even if it isn't used like an ordinary number.
const PLUS_MINUS: &[NumericFlag] = &[
    NumericFlag::MathAdd,
    NumericFlag::MathSub,
    NumericFlag::MathNeg,
];

/// The other arithmetic operators.
const TIMES: &[NumericFlag] = &[
    NumericFlag::MathMul,
    NumericFlag::MathDiv,
    NumericFlag::MathRem,
];

/// The methods that `sequential` and similar overlays turn off, together with
/// `core_overflow`.
const METHODS: &[NumericFlag] = &[
    NumericFlag::SelfBit,
    NumericFlag::BitAccess,
    NumericFlag::CoreBits,
    NumericFlag::CoreBytes,
    NumericFlag::CoreMath,
];

/// All operators and ordinary methods, and ordering. No say on `core_overflow`.
const FULL: &[PartSay] = &[
    PartSay::On(Parts::Groups(&[
        Group::MathOps,
        Group::BitOps,
        Group::Ordering,
    ])),
    PartSay::On(Parts::Only(METHODS)),
];

/// Only `+`, `-` and `-x`, and no ordering.
const CIRCULAR: &[PartSay] = &[
    PartSay::On(Parts::Only(PLUS_MINUS)),
    PartSay::Off(Parts::Only(TIMES)),
    PartSay::Off(Parts::Groups(&[
        Group::BitOps,
        Group::CoreOverflow,
        Group::Ordering,
    ])),
    PartSay::Off(Parts::Only(METHODS)),
];

/// An overlay that only chooses the storage.
const fn stored(
    kind: OverlayKind,
    storage: Storage,
) -> OverlaySpec {
    return OverlaySpec {
        kind,
        arithmetic: ArithmeticSay::Inherit,
        parts: &[],
        primitive: PrimitiveSay::Inherit,
        float: false,
        checked: false,
        storage: Some(storage),
    };
}

/// All overlays, in the order of `OverlayKind`.
const OVERLAYS: [OverlaySpec; 18] = [
    OverlaySpec {
        kind: OverlayKind::Int,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Primitive),
        parts: FULL,
        primitive: PrimitiveSay::All,
        float: true,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Circular,
        arithmetic: ArithmeticSay::Circular { precedes: true },
        parts: CIRCULAR,
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Delta,
        arithmetic: ArithmeticSay::Circular { precedes: false },
        parts: CIRCULAR,
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Sequential,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Checked),
        parts: &[
            PartSay::On(Parts::Only(PLUS_MINUS)),
            PartSay::Off(Parts::Only(TIMES)),
            PartSay::Off(Parts::Groups(&[
                Group::BitOps,
                Group::CoreOverflow,
            ])),
            PartSay::Off(Parts::Only(METHODS)),
            PartSay::On(Parts::Groups(&[Group::Ordering])),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Wrapping,
        arithmetic: ArithmeticSay::Linear(Arithmetic::PrimitiveWrapping),
        parts: FULL,
        primitive: PrimitiveSay::All,
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Point,
        arithmetic: ArithmeticSay::Inherit,
        // You can subtract two points, but not add or negate them.
        parts: &[
            PartSay::Off(Parts::Only(&[
                NumericFlag::MathAdd,
                NumericFlag::MathNeg,
                NumericFlag::CoreFloat,
                NumericFlag::FloatMath,
            ])),
            PartSay::Off(Parts::Groups(&[Group::SumOps])),
            PartSay::Off(Parts::Only(TIMES)),
            PartSay::Off(Parts::Groups(&[
                Group::BitOps,
                Group::CoreOverflow,
            ])),
            PartSay::Off(Parts::Only(METHODS)),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: true,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Nominal,
        arithmetic: ArithmeticSay::Inherit,
        // The values are just names, so they can be compared, but not used as
        // numbers. `raw()` still works.
        parts: &[
            PartSay::Off(Parts::Groups(&[
                Group::MathOps,
                Group::BitOps,
                Group::CoreOverflow,
                Group::Ordering,
                Group::NumberFormat,
                Group::Conversions,
                Group::Clamped,
            ])),
            PartSay::Off(Parts::Only(METHODS)),
            PartSay::Off(Parts::Only(&[
                NumericFlag::FromStr,
                NumericFlag::Map,
                NumericFlag::Counter,
            ])),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Counter,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Checked),
        parts: &[
            PartSay::Off(Parts::Only(PLUS_MINUS)),
            PartSay::Off(Parts::Only(TIMES)),
            PartSay::Off(Parts::Groups(&[
                Group::BitOps,
                Group::CoreOverflow,
            ])),
            PartSay::Off(Parts::Only(METHODS)),
            PartSay::On(Parts::Groups(&[Group::Ordering])),
            PartSay::On(Parts::Only(&[NumericFlag::Counter])),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Limit,
        arithmetic: ArithmeticSay::Inherit,
        parts: &[
            PartSay::Off(Parts::Only(PLUS_MINUS)),
            PartSay::Off(Parts::Only(TIMES)),
            PartSay::Off(Parts::Groups(&[
                Group::BitOps,
                Group::CoreOverflow,
            ])),
            PartSay::Off(Parts::Only(METHODS)),
            PartSay::Off(Parts::Only(&[NumericFlag::TryInto])),
        ],
        primitive: PrimitiveSay::Only(&[Capability::Rel]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Saturating,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Saturating),
        // For `%` or `&` there is no useful meaning of stopping at the end of
        // the domain (ADR 0016).
        parts: &[
            PartSay::On(Parts::Only(PLUS_MINUS)),
            PartSay::On(Parts::Only(&[
                NumericFlag::MathMul,
                NumericFlag::MathDiv,
            ])),
            PartSay::Off(Parts::Only(&[NumericFlag::MathRem])),
            PartSay::Off(Parts::Groups(&[
                Group::BitOps,
                Group::CoreOverflow,
            ])),
            PartSay::Off(Parts::Only(METHODS)),
            PartSay::On(Parts::Groups(&[Group::Ordering])),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Checked,
        arithmetic: ArithmeticSay::Inherit,
        parts: &[],
        primitive: PrimitiveSay::Inherit,
        float: true,
        checked: true,
        storage: None,
    },
    // `Cfg::settle_step` checks that the type can step and turns `range` on.
    OverlaySpec {
        kind: OverlayKind::Step,
        arithmetic: ArithmeticSay::Inherit,
        parts: &[],
        primitive: PrimitiveSay::Inherit,
        float: false,
        checked: false,
        storage: None,
    },
    stored(OverlayKind::PlainStorage, Storage::Plain),
    stored(OverlayKind::EnumStorage, Storage::Enum),
    stored(OverlayKind::NarrowStorage, Storage::Narrow),
    stored(OverlayKind::NicheStorage, Storage::Niche),
    stored(OverlayKind::PatternStorage, Storage::Pattern),
    // `Cfg::resolve` passes this on to everything that could use `unsafe`.
    OverlaySpec {
        kind: OverlayKind::Unsafe,
        arithmetic: ArithmeticSay::Inherit,
        parts: &[],
        primitive: PrimitiveSay::Inherit,
        float: true,
        checked: false,
        storage: None,
    },
];

assert_in_order!(&OVERLAYS, kind);

/// The name of an overlay.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum OverlayKind {
    Int,
    Circular,
    Delta,
    Sequential,
    Wrapping,
    Point,
    Nominal,
    Counter,
    Limit,
    Saturating,
    Checked,
    Step,
    PlainStorage,
    EnumStorage,
    NarrowStorage,
    NicheStorage,
    PatternStorage,
    /// Lets the generated code use `unsafe` (ADR 0011).
    Unsafe,
}

impl Named for OverlayKind {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Int, "int"),
        (Self::Circular, "circular"),
        (Self::Delta, "delta"),
        (Self::Sequential, "sequential"),
        (Self::Wrapping, "wrapping"),
        (Self::Point, "point"),
        (Self::Nominal, "nominal"),
        (Self::Counter, "counter"),
        (Self::Limit, "limit"),
        (Self::Saturating, "saturating"),
        (Self::Checked, "checked"),
        (Self::Step, "step"),
        (Self::PlainStorage, "plain_storage"),
        (Self::EnumStorage, "enum_storage"),
        (Self::NarrowStorage, "narrow_storage"),
        (Self::NicheStorage, "niche_storage"),
        (Self::PatternStorage, "pattern_storage"),
        (Self::Unsafe, "unsafe"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

assert_in_order!(OverlayKind::TABLE, 0);

impl OverlayKind {
    fn spec(self) -> &'static OverlaySpec {
        return &OVERLAYS[self as usize];
    }
}

/// What a name in `overlay` stands for.
#[derive(Clone)]
enum Meaning<F> {
    /// An overlay with its own meaning: a role, a storage, and so on.
    Kind(OverlayKind),
    /// A group of parts that it turns on.
    Feature(Feature<F>),
}

/// An overlay as you wrote it, such as `sequential` or `serde`.
#[derive(Clone)]
pub(crate) struct Overlay<F> {
    meaning: Meaning<F>,
    /// Where you wrote it. For `#[typekin::sequential]` that is the macro
    /// itself.
    span: Span,
}

impl<F: Flag> Overlay<F> {
    /// The overlay that a macro such as `sequential` already has.
    pub(crate) fn fixed(kind: OverlayKind) -> Self {
        return Self {
            meaning: Meaning::Kind(kind),
            span: Span::call_site(),
        };
    }

    /// Which overlay it is. `None` for a feature.
    fn kind(&self) -> Option<OverlayKind> {
        return match self.meaning {
            Meaning::Kind(kind) => Some(kind),
            Meaning::Feature(_) => None,
        };
    }

    /// What it changes. `None` for a feature, which only turns on its parts.
    fn spec(&self) -> Option<&'static OverlaySpec> {
        return self.kind().map(OverlayKind::spec);
    }

    /// Where you wrote it.
    pub(crate) fn span(&self) -> Span {
        return self.span;
    }

    /// Whether both are the same overlay.
    fn is(
        &self,
        that: &Self,
    ) -> bool {
        return match (&self.meaning, &that.meaning) {
            (Meaning::Kind(this), Meaning::Kind(that)) => this == that,
            (Meaning::Feature(this), Meaning::Feature(that)) => this.is(that),
            _ => false,
        };
    }
}

impl Overlay<NumericFlag> {
    /// Whether this is `checked`.
    pub(crate) fn checks(&self) -> bool {
        return self.spec().is_some_and(|it| it.checked);
    }

    /// Stops the build if a number of this kind can't have it.
    pub(crate) fn check_numbers(
        &self,
        float: bool,
    ) -> syn::Result<()> {
        return match &self.meaning {
            Meaning::Kind(kind) if float && !kind.spec().float => {
                self.span.fail(
                    "float types support only the overlays int, point, \
                    checked, unsafe, and features",
                )
            }
            Meaning::Kind(_) => Ok(()),
            Meaning::Feature(feature) => {
                feature.check(NumericFlags::possible(float), |name| {
                    let needed = match float {
                        true => "an integer",
                        false => "a float",
                    };
                    return format!("{name} requires {needed} type");
                })
            }
        };
    }

    /// Changes which parts are on, and what the primitive can do.
    pub(crate) fn apply(
        &self,
        flags: &mut NumericFlags,
        features: &mut Features<NumericFlag>,
        primitive: &mut &'static [Capability],
        all: &'static [Capability],
    ) {
        let kind = match &self.meaning {
            Meaning::Kind(kind) => kind,
            Meaning::Feature(feature) => {
                features.add(feature.clone(), flags);
                return;
            }
        };
        let spec = kind.spec();
        for say in spec.parts {
            let (on, parts) = match say {
                PartSay::On(parts) => (true, parts.flags()),
                PartSay::Off(parts) => (false, parts.flags()),
            };
            match on {
                true => flags.add(parts),
                false => flags.remove(parts),
            }
            features.override_parts(parts);
        }
        match spec.primitive {
            PrimitiveSay::Inherit => {}
            PrimitiveSay::All => *primitive = all,
            PrimitiveSay::Only(kept) => *primitive = kept,
        }
    }
}

impl<F: Flag> Parse for Overlay<F> {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let written = input.parse::<PartName>()?;
        let span = written.span;
        let meaning = match OverlayKind::of(&written.name) {
            Some(kind) => Some(Meaning::Kind(kind)),
            None => Feature::of(written).map(Meaning::Feature),
        };
        return match meaning {
            Some(meaning) => Ok(Self { meaning, span }),
            None => span.fail(UNKNOWN_OVERLAY),
        };
    }
}

/// The error for a name that the macro doesn't know.
const UNKNOWN_OVERLAY: &str = "unknown overlay";

/// All overlays of a type, in the order you wrote them.
#[derive(Clone)]
pub(crate) struct Overlays<F>(Vec<Overlay<F>>);

impl<F> Default for Overlays<F> {
    fn default() -> Self {
        return Self(Vec::new());
    }
}

impl Overlays<NumericFlag> {
    pub(crate) fn one(it: Overlay<NumericFlag>) -> Self {
        return Self(vec![it]);
    }

    /// Adds the overlays that you wrote in a macro that already has one, such
    /// as `sequential`. That one comes first, unless you wrote it yourself
    /// somewhere else in the list. Besides it, only `unsafe` and features are
    /// allowed.
    pub(crate) fn extend_fixed(
        &mut self,
        written: Self,
    ) -> syn::Result<()> {
        let fixed = self.0[0].clone();
        let name = fixed.kind().expect("a macro fixes no feature").name();
        for overlay in &written.0 {
            let taken = overlay.is(&fixed)
                || overlay.kind().is_none_or(|it| it == OverlayKind::Unsafe);
            if !taken {
                return overlay.span.fail(format!(
                    "`{name}` takes only the overlays `{name}`, `unsafe`, \
                    and features"
                ));
            }
        }
        if written.0.iter().any(|it| it.is(&fixed)) {
            self.0.clear();
        }
        self.0.extend(written.0);
        return Ok(());
    }

    /// The arithmetic of the last overlay that has one.
    fn effective(&self) -> ArithmeticSay {
        return self
            .0
            .iter()
            .rev()
            .filter_map(|overlay| Some(overlay.spec()?.arithmetic))
            .find(|say| !matches!(say, ArithmeticSay::Inherit))
            .unwrap_or(ArithmeticSay::Inherit);
    }

    pub(crate) fn arithmetic(&self) -> Arithmetic {
        return match self.effective() {
            ArithmeticSay::Linear(arithmetic) => arithmetic,
            ArithmeticSay::Circular { .. } => Arithmetic::PrimitiveWrapping,
            ArithmeticSay::Inherit => Arithmetic::Primitive,
        };
    }

    /// Whether the numbers start again at the beginning.
    pub(crate) fn is_circular(&self) -> bool {
        return matches!(self.effective(), ArithmeticSay::Circular { .. });
    }

    /// The storage of the last overlay that has one, and where you wrote it.
    pub(crate) fn storage(&self) -> Option<(Storage, Span)> {
        return self
            .0
            .iter()
            .rev()
            .find_map(|it| Some((it.spec()?.storage?, it.span)));
    }

    /// The first overlay that is no feature and changes more than the storage.
    pub(crate) fn beyond_storage(&self) -> Option<&Overlay<NumericFlag>> {
        return self
            .0
            .iter()
            .find(|it| it.spec().is_some_and(|it| it.storage.is_none()));
    }

    /// Whether the type gets `precedes`.
    pub(crate) fn emits_precedes(&self) -> bool {
        return matches!(
            self.effective(),
            ArithmeticSay::Circular { precedes: true }
        );
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Overlay<NumericFlag>> {
        return self.0.iter();
    }

    /// Where you wrote this overlay, if you did.
    pub(crate) fn span_of(
        &self,
        kind: OverlayKind,
    ) -> Option<Span> {
        return self
            .0
            .iter()
            .find(|overlay| overlay.kind() == Some(kind))
            .map(|overlay| overlay.span);
    }

    /// Where to report two overlays that don't go together: at the later one.
    /// `other` lists what is part of the conflict. Overlays that choose an
    /// arithmetic always are.
    pub(crate) fn conflict_span(
        &self,
        other: &[OverlayKind],
    ) -> Span {
        return self
            .0
            .iter()
            .rev()
            .find(|overlay| {
                return overlay.kind().is_some_and(|kind| {
                    return other.contains(&kind)
                        || !matches!(
                            kind.spec().arithmetic,
                            ArithmeticSay::Inherit
                        );
                });
            })
            .expect("a conflict has a contributing overlay")
            .span;
    }
}

/// One overlay or a list. Each one can be there only once.
impl<F: Flag> Parse for Overlays<F> {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut overlays = Vec::<Overlay<F>>::new();
        for overlay in zz::one_or_list::<Overlay<F>>(input)? {
            if overlays.iter().any(|it| it.is(&overlay)) {
                return overlay.span.fail("duplicated overlay");
            }
            overlays.push(overlay);
        }
        return Ok(Self(overlays));
    }
}

/// What a type has that is no number, such as a text. Of the overlays that are
/// no feature, it takes only `unsafe`.
#[derive(Clone)]
pub(crate) struct Resolved<F> {
    /// Which parts are on.
    pub(crate) flags: Flags<F>,
    pub(crate) features: Features<F>,
    /// Whether it has the overlay `unsafe`.
    pub(crate) unsafe_requested: bool,
}

/// The defaults, if you wrote no `overlay`.
impl<F: Flag> Default for Resolved<F> {
    fn default() -> Self {
        return Self {
            flags: Flags::default(),
            features: Features::new(Flags::possible(false)),
            unsafe_requested: false,
        };
    }
}

impl<F: Flag> Parse for Resolved<F> {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self::default();
        for Overlay { meaning, span } in input.parse::<Overlays<F>>()?.0 {
            match meaning {
                Meaning::Kind(OverlayKind::Unsafe) => {
                    this.unsafe_requested = true;
                }
                Meaning::Kind(_) => return span.fail(UNKNOWN_OVERLAY),
                Meaning::Feature(feature) => {
                    this.features.add(feature, &mut this.flags);
                }
            }
        }
        return Ok(this);
    }
}

/// What is on the right of an operator.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum RhsKind {
    /// The type itself.
    Same,
    /// A `u32`, for `<<` and `>>`.
    ShiftAmount,
    /// Every friend with this capability.
    Friend(Capability),
    /// Nothing, as in `-x`.
    Unary,
}

/// One operator with one kind of right-hand side: how it calculates, and what
/// it returns.
#[derive(Clone)]
pub(crate) struct Slot {
    pub(crate) rhs: RhsKind,
    pub(crate) arithmetic: Arithmetic,
    pub(crate) produce: Produce,
    /// Whether there is also an assignment, such as `+=`.
    pub(crate) assign: bool,
}

/// All slots of a type, by operator. The type itself comes first, then its
/// friends.
#[derive(Default)]
pub(crate) struct Slots {
    rows: BTreeMap<Op, Vec<Slot>>,
}

impl Slots {
    /// The slots of `op`. Empty if the type doesn't have that operator.
    pub(crate) fn of(
        &self,
        op: Op,
    ) -> &[Slot] {
        return self.rows.get(&op).map(Vec::as_slice).unwrap_or_default();
    }

    /// Whether some operator calculates like this.
    pub(crate) fn uses(
        &self,
        arithmetic: Arithmetic,
    ) -> bool {
        return self
            .rows
            .values()
            .flatten()
            .any(|it| it.arithmetic == arithmetic);
    }

    pub(crate) fn set(
        &mut self,
        op: Op,
        slots: Vec<Slot>,
    ) {
        self.rows.insert(op, slots);
    }
}

/// Expands a fixed-overlay entry point, such as `sequential`.
pub(crate) fn overlaid_numeric(
    overlay: OverlayKind,
    attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let item = TokenStream::from(item);
    let kind = match overlay_kind(overlay, &item) {
        Ok(kind) => kind,
        Err(error) => return error.into_compile_error().into(),
    };

    let parser = move |attr: TokenStream| {
        let parser = |input: ParseStream| {
            return Cfg::parse_kind_with_overlay(input, overlay, kind);
        };
        return parser.parse2(attr);
    };

    return expand_hideable(attr, item.into(), parser, |attr, item| {
        ekran(Box::new(attr), item)
    });
}

/// The value kind a fixed-overlay entry point expands `item` as.
///
/// The kind decides friend expansion and flag defaults, so it is read from
/// the value field before the configuration is parsed. Only `point` accepts
/// an `f32`/`f64` field.
#[testable]
fn overlay_kind(
    overlay: OverlayKind,
    item: &TokenStream,
) -> syn::Result<Kind> {
    return match (float_field_span(item), overlay) {
        (None, _) => Ok(Kind::Int),
        (Some(_), OverlayKind::Point) => Ok(Kind::IeeeFloat),
        (Some(span), overlay) => Err(syn::Error::new(
            span,
            format!(
                "the {} overlay requires an integer value field",
                overlay.name()
            ),
        )),
    };
}

/// The span of the item's first field type when it is `f32` or `f64`.
fn float_field_span(item: &TokenStream) -> Option<Span> {
    let item = syn::parse2::<ItemStruct>(item.clone()).ok()?;
    let field = item.fields.iter().next()?;
    return match zz::peeled(&field.ty) {
        Type::Path(path)
            if path
                .path
                .get_ident()
                .is_some_and(|it| F::of(&it.to_string()).is_some()) =>
        {
            Some(field.ty.span())
        }
        _ => None,
    };
}
