use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    Span,
};
use syn::braced;
use syn::parse::{
    Parse,
    ParseStream,
};

use crate::integral::conv::Produce;
use crate::integral::flags::{
    IntegralFlag,
    IntegralFlags,
};
use crate::zmachinery::zz_flags::FlagSettings;
use crate::zmachinery::zz_friend::Capability;
use crate::zmachinery::zz_lib::{
    self as zz,
    Key,
    Named,
    Site,
};
use crate::zmachinery::zz_runner::{
    MkErr,
    snake_case_of,
};
use crate::zmachinery::zz_values::Op;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Arithmetic {
    Primitive,
    PrimitiveWrapping,
    Checked,
    /// The primitive's `saturating_*`, then clamped to the hull of the
    /// accepted domain: every result is valid (ADR 0016).
    Saturating,
}

/// One of the runtime's arithmetic types (ADR 0038): the operators of an
/// `rt` wrapper compute as the one its `Aspects::Arith` names.
pub(crate) struct RuntimeArith {
    pub(crate) name: &'static str,
    /// The arithmetic it computes as; `None` for floats, whose one
    /// arithmetic is the operator itself.
    pub(crate) arithmetic: Option<Arithmetic>,
}

/// The runtime's arithmetic types.
pub(crate) const RUNTIME_ARITHS: &[RuntimeArith] = &[
    RuntimeArith {
        name: "Primitive",
        arithmetic: Some(Arithmetic::Primitive),
    },
    RuntimeArith {
        name: "Wrapping",
        arithmetic: Some(Arithmetic::PrimitiveWrapping),
    },
    RuntimeArith {
        name: "Sequential",
        arithmetic: Some(Arithmetic::Checked),
    },
    RuntimeArith {
        name: "Saturating",
        arithmetic: Some(Arithmetic::Saturating),
    },
    RuntimeArith {
        name: "Float",
        arithmetic: None,
    },
];

impl RuntimeArith {
    /// The runtime type of an integer's `arithmetic`, or of a float's
    /// (`None`).
    pub(crate) fn of(arithmetic: Option<Arithmetic>) -> &'static Self {
        return RUNTIME_ARITHS
            .iter()
            .find(|it| it.arithmetic == arithmetic)
            .expect("every arithmetic has a runtime type");
    }
}

/// Arithmetic, circularity, and `precedes` come from the same layer.
#[derive(Clone, Copy)]
enum ArithmeticSay {
    Inherit,
    Linear(Arithmetic),
    Circular { precedes: bool },
}

/// An overlay can restore the primitive's capabilities for the field's
/// kind, restrict them (possibly to none), or leave them alone.
enum PrimitiveSay {
    Inherit,
    All,
    Only(&'static [Capability]),
}

/// Sparse rows: an unlisted flag inherits the layer below, including any
/// explicit setting there. A listed flag replaces that setting.
enum FlagSay {
    On(&'static [IntegralFlag]),
    Off(&'static [IntegralFlag]),
}

impl FlagSay {
    fn setting(&self) -> (&'static [IntegralFlag], bool) {
        return match self {
            Self::On(flags) => (flags, true),
            Self::Off(flags) => (flags, false),
        };
    }
}

/// One row of [`OVERLAYS`] per [`OverlayKind`] (ADR 0014).
pub(crate) struct OverlaySpec {
    kind: OverlayKind,
    arithmetic: ArithmeticSay,
    flags: &'static [FlagSay],
    primitive: PrimitiveSay,
    /// Whether an `f32`/`f64` value field accepts the overlay.
    float: bool,
    /// Reports every failure (`PanicAt::Nothing`, ADR 0008). Only `checked`
    /// has a say here, so it combines with the others in either order.
    checked: bool,
}

const FULL: &[FlagSay] = &[
    FlagSay::On(IntegralFlag::ADDITIVE_MATH),
    FlagSay::On(IntegralFlag::RESTRICTED_OPERATORS),
    FlagSay::On(IntegralFlag::SATURATING_OFF),
    FlagSay::On(IntegralFlag::ORDERING),
];

const CIRCULAR: &[FlagSay] = &[
    FlagSay::On(IntegralFlag::ADDITIVE_MATH),
    FlagSay::Off(IntegralFlag::RESTRICTED_OPERATORS),
    FlagSay::Off(IntegralFlag::SATURATING_OFF),
    FlagSay::Off(IntegralFlag::ORDERING),
];

/// Every overlay's row, at its kind's index.
const OVERLAYS: [OverlaySpec; 12] = [
    OverlaySpec {
        kind: OverlayKind::Int,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Primitive),
        flags: FULL,
        primitive: PrimitiveSay::All,
        float: true,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Circular,
        arithmetic: ArithmeticSay::Circular { precedes: true },
        flags: CIRCULAR,
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Delta,
        arithmetic: ArithmeticSay::Circular { precedes: false },
        flags: CIRCULAR,
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Sequential,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Checked),
        flags: &[
            FlagSay::On(IntegralFlag::ADDITIVE_MATH),
            FlagSay::Off(IntegralFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(IntegralFlag::SATURATING_OFF),
            FlagSay::On(IntegralFlag::ORDERING),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Wrapping,
        arithmetic: ArithmeticSay::Linear(Arithmetic::PrimitiveWrapping),
        flags: FULL,
        primitive: PrimitiveSay::All,
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Point,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[
            FlagSay::Off(IntegralFlag::POINT_OFF),
            FlagSay::Off(IntegralFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(IntegralFlag::SATURATING_OFF),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: true,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Nominal,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[
            FlagSay::Off(IntegralFlag::ADDITIVE_MATH),
            FlagSay::Off(IntegralFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(IntegralFlag::SATURATING_OFF),
            FlagSay::Off(IntegralFlag::ORDERING),
            FlagSay::Off(IntegralFlag::FALLIBLE_CONVERSIONS),
            FlagSay::Off(IntegralFlag::NOMINAL_OFF),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Counter,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Checked),
        flags: &[
            FlagSay::Off(IntegralFlag::ADDITIVE_MATH),
            FlagSay::Off(IntegralFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(IntegralFlag::SATURATING_OFF),
            FlagSay::On(IntegralFlag::ORDERING),
            FlagSay::On(IntegralFlag::COUNTER),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Limit,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[
            FlagSay::Off(IntegralFlag::ADDITIVE_MATH),
            FlagSay::Off(IntegralFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(IntegralFlag::SATURATING_OFF),
            FlagSay::Off(IntegralFlag::FALLIBLE_CONVERSIONS),
        ],
        primitive: PrimitiveSay::Only(&[Capability::Rel]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Saturating,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Saturating),
        flags: &[
            FlagSay::On(IntegralFlag::ADDITIVE_MATH),
            FlagSay::On(&[
                IntegralFlag::MathMul,
                IntegralFlag::MathDiv,
            ]),
            FlagSay::Off(IntegralFlag::UNSATURATED),
            FlagSay::Off(IntegralFlag::SATURATING_OFF),
            FlagSay::On(IntegralFlag::ORDERING),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
    },
    OverlaySpec {
        kind: OverlayKind::Checked,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[],
        primitive: PrimitiveSay::Inherit,
        float: true,
        checked: true,
    },
    // `Cfg::settle_step` checks that the type can step and turns `range` on.
    OverlaySpec {
        kind: OverlayKind::Step,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[],
        primitive: PrimitiveSay::Inherit,
        float: false,
        checked: false,
    },
];

// Every row of `OVERLAYS` is at its kind's index.
const _: () = {
    let mut index = 0;
    while index < OVERLAYS.len() {
        assert!(OVERLAYS[index].kind as usize == index);
        index += 1;
    }
};

/// An overlay name: `overlay = NAME` or a fixed-overlay macro.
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
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = OverlayKind::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl OverlayKind {
    pub(crate) fn spec(self) -> &'static OverlaySpec {
        return &OVERLAYS[self as usize];
    }
}

impl Parse for OverlayKind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse::<Ident>()?;
        return match Self::of(&snake_case_of(&name.to_string())) {
            Some(it) => Ok(it),
            None => name.fail("unknown overlay"),
        };
    }
}

/// A selected overlay: its kind and the settings of its body.
#[derive(Clone)]
pub(crate) struct Overlay {
    kind: OverlayKind,
    settings: FlagSettings<IntegralFlag>,
    /// Where the overlay is named; a fixed-overlay macro's is the call
    /// site.
    span: Span,
}

impl Overlay {
    pub(crate) fn from_name(kind: OverlayKind) -> Self {
        return Self {
            kind,
            settings: FlagSettings::default(),
            span: Span::call_site(),
        };
    }

    pub(crate) fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::With => self.settings.parse(rest, true)?,
            Key::Without => self.settings.parse(rest, false)?,
            _ => return Ok(false),
        }

        return Ok(true);
    }

    /// Whether the overlay reports every failure (`checked`).
    pub(crate) fn checks(&self) -> bool {
        return self.kind.spec().checked;
    }

    /// Where the overlay is named.
    pub(crate) fn span(&self) -> Span {
        return self.span;
    }

    pub(crate) fn accepts_float(&self) -> bool {
        return self.kind.spec().float;
    }

    pub(crate) fn settings(&self) -> &FlagSettings<IntegralFlag> {
        return &self.settings;
    }

    /// Applies this layer's says, then its body.
    pub(crate) fn apply(
        &self,
        flags: &mut IntegralFlags,
        primitive: &mut &'static [Capability],
        all: &'static [Capability],
    ) {
        let spec = self.kind.spec();
        for say in spec.flags {
            let (group, on) = say.setting();
            for &flag in group {
                flags.set(flag, on);
            }
        }
        match spec.primitive {
            PrimitiveSay::Inherit => {}
            PrimitiveSay::All => *primitive = all,
            PrimitiveSay::Only(kept) => *primitive = kept,
        }
        self.settings.apply(flags);
    }

    fn sets(
        &self,
        flag: IntegralFlag,
    ) -> bool {
        return self.kind.spec().flags.iter().any(|say| {
            let (group, _) = say.setting();
            return group.contains(&flag);
        });
    }
}

impl Parse for Overlay {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let mut overlay = Self::from_name(input.parse()?);
        overlay.span = span;

        if input.peek(syn::token::Brace) {
            let content;
            let _ = braced!(content in input);
            zz::parse_inner(&content, Site::Root, |attr, rest| {
                return overlay.parse_attr(attr, rest);
            })?;
        }

        return Ok(overlay);
    }
}

#[derive(Default, Clone)]
pub(crate) struct Overlays(Vec<Overlay>);

impl Overlays {
    pub(crate) fn one(it: Overlay) -> Self {
        return Self(vec![it]);
    }

    /// The last layer with a say about arithmetic.
    fn effective(&self) -> ArithmeticSay {
        return self
            .0
            .iter()
            .rev()
            .map(|overlay| overlay.kind.spec().arithmetic)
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

    pub(crate) fn is_circular(&self) -> bool {
        return matches!(self.effective(), ArithmeticSay::Circular { .. });
    }

    pub(crate) fn is_default(&self) -> bool {
        return self.0.is_empty();
    }

    pub(crate) fn emits_precedes(&self) -> bool {
        return matches!(
            self.effective(),
            ArithmeticSay::Circular { precedes: true }
        );
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Overlay> {
        return self.0.iter();
    }

    /// Where the `step` overlay is named, if it is.
    pub(crate) fn step_span(&self) -> Option<Span> {
        return self
            .0
            .iter()
            .find(|overlay| overlay.kind == OverlayKind::Step)
            .map(|overlay| overlay.span);
    }

    /// The later layer in a resolved conflict: the one turning on `other`
    /// or the one selecting the incompatible arithmetic. For a step that
    /// can fail, `checked` also participates.
    pub(crate) fn conflict_span(
        &self,
        other: &[OverlayKind],
    ) -> Span {
        return self
            .0
            .iter()
            .rev()
            .find(|overlay| {
                return other.contains(&overlay.kind)
                    || !matches!(
                        overlay.kind.spec().arithmetic,
                        ArithmeticSay::Inherit
                    );
            })
            .expect("a conflict has a contributing overlay")
            .span;
    }

    /// The explicit setting of `flag` that survives the layers in order.
    /// Each body wins over its own layer's says.
    pub(crate) fn explicit_flag(
        &self,
        flag: IntegralFlag,
    ) -> Option<(bool, Span)> {
        for overlay in self.0.iter().rev() {
            if let Some(setting) = overlay.settings.flag(flag) {
                return Some(setting);
            }
            if overlay.sets(flag) {
                return None;
            }
        }
        return None;
    }
}

/// One overlay or a list; an overlay listed twice is an error at the second.
impl Parse for Overlays {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut overlays = Vec::<Overlay>::new();
        for overlay in zz::one_or_list::<Overlay>(input)? {
            if overlays.iter().any(|it| it.kind == overlay.kind) {
                return overlay.span.fail("duplicated overlay");
            }
            overlays.push(overlay);
        }
        return Ok(Self(overlays));
    }
}

/// What stands on an operator's right-hand side.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum RhsKind {
    /// The wrapper itself: `Add for Ty`.
    Same,
    /// A raw `u32` amount: a shift's bits.
    Amount,
    /// Any friend holding the capability, converted by the seal. Runtime
    /// operators admit these operands through a local eligibility trait.
    Friend(Capability),
    /// Nothing: a unary operator.
    Unary,
}

/// One right-hand side of an operator: who stands there, the arithmetic
/// that combines the raw values, and what the result is produced as. The
/// root's flags also say which forms it gets.
#[derive(Clone)]
pub(crate) struct Slot {
    pub(crate) rhs: RhsKind,
    pub(crate) arithmetic: Arithmetic,
    pub(crate) produce: Produce,
    /// `{Op}Assign`: a binary operator, the root has `assign` on, and the
    /// output is `Self`.
    pub(crate) assign: bool,
}

/// Every operator's right-hand sides: one ordered slot list per operator,
/// built once from the root configuration. Slot order is the same type
/// first, then the friends as the configuration keeps them.
#[derive(Default)]
pub(crate) struct Slots {
    rows: BTreeMap<Op, Vec<Slot>>,
}

impl Slots {
    /// `op`'s slots, in slot order; none when nothing generates `op`.
    pub(crate) fn of(
        &self,
        op: Op,
    ) -> &[Slot] {
        return self.rows.get(&op).map(Vec::as_slice).unwrap_or_default();
    }

    /// Whether some slot computes with `arithmetic`.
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
