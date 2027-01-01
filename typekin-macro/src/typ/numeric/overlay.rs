//! What each overlay means, such as `overlay = sequential`. An overlay chooses
//! how a type calculates, and turns groups of methods and operators on or off.
//!
//! There can be several, such as `overlay = [counter, checked]`. They work like
//! layers: a later one wins, but only for what it changes.

use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
    Parser as _,
};
use syn::spanned::Spanned as _;
use syn::{
    ItemStruct,
    Type,
    braced,
};
use testable::testable;

use crate::machinery::flags::FlagSettings;
use crate::machinery::friend::Capability;
use crate::machinery::hide::expand_hideable;
use crate::machinery::lib::{
    self as zz,
    Key,
    Named,
    Site,
    assert_in_order,
};
use crate::machinery::runner::{
    MkErr,
    snake_case_of,
};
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

/// An arithmetic of the facet crate (ADR 0038). A type names one of them, and
/// gets its operators from there.
#[testable(level = 1)]
pub(crate) struct FacetArith {
    pub(crate) name: &'static str,
    /// `None` for floats, which have only one.
    arithmetic: Option<Arithmetic>,
}

/// Every arithmetic of the facet crate.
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
    /// The facet crate's name for `arithmetic`.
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

/// A group of flags that an overlay turns on or off. This also replaces what an
/// earlier overlay said in its `with` or `without`.
enum FlagSay {
    On(&'static [NumericFlag]),
    Off(&'static [NumericFlag]),
}

impl FlagSay {
    fn setting(&self) -> (&'static [NumericFlag], bool) {
        return match self {
            Self::On(flags) => (flags, true),
            Self::Off(flags) => (flags, false),
        };
    }
}

/// Everything that an overlay changes (ADR 0014).
struct OverlaySpec {
    kind: OverlayKind,
    arithmetic: ArithmeticSay,
    flags: &'static [FlagSay],
    primitive: PrimitiveSay,
    /// Whether floats can use it.
    float: bool,
    /// Whether it returns errors instead of panicking (ADR 0008).
    checked: bool,
    /// How the value is stored (ADR 0012). `None` changes nothing.
    storage: Option<Storage>,
}

/// All operators and methods, and ordering.
const FULL: &[FlagSay] = &[
    FlagSay::On(NumericFlag::ADDITIVE_MATH),
    FlagSay::On(NumericFlag::RESTRICTED_OPERATORS),
    FlagSay::On(NumericFlag::RESTRICTED_METHODS),
    FlagSay::On(NumericFlag::ORDERING),
];

/// Only `+`, `-` and `-x`, and no ordering.
const CIRCULAR: &[FlagSay] = &[
    FlagSay::On(NumericFlag::ADDITIVE_MATH),
    FlagSay::Off(NumericFlag::RESTRICTED_OPERATORS),
    FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
    FlagSay::Off(NumericFlag::ORDERING),
];

/// An overlay that only chooses the storage.
const fn stored(
    kind: OverlayKind,
    storage: Storage,
) -> OverlaySpec {
    return OverlaySpec {
        kind,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[],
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
        flags: FULL,
        primitive: PrimitiveSay::All,
        float: true,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Circular,
        arithmetic: ArithmeticSay::Circular { precedes: true },
        flags: CIRCULAR,
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Delta,
        arithmetic: ArithmeticSay::Circular { precedes: false },
        flags: CIRCULAR,
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Sequential,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Checked),
        flags: &[
            FlagSay::On(NumericFlag::ADDITIVE_MATH),
            FlagSay::Off(NumericFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
            FlagSay::On(NumericFlag::ORDERING),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Wrapping,
        arithmetic: ArithmeticSay::Linear(Arithmetic::PrimitiveWrapping),
        flags: FULL,
        primitive: PrimitiveSay::All,
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Point,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[
            FlagSay::Off(NumericFlag::POINT_OFF),
            FlagSay::Off(NumericFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: true,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Nominal,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[
            FlagSay::Off(NumericFlag::ADDITIVE_MATH),
            FlagSay::Off(NumericFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
            FlagSay::Off(NumericFlag::ORDERING),
            FlagSay::Off(NumericFlag::FALLIBLE_CONVERSIONS),
            FlagSay::Off(NumericFlag::COUNTER),
            FlagSay::Off(NumericFlag::CLAMPED),
            FlagSay::Off(NumericFlag::NOMINAL_OFF),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Counter,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Checked),
        flags: &[
            FlagSay::Off(NumericFlag::ADDITIVE_MATH),
            FlagSay::Off(NumericFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
            FlagSay::On(NumericFlag::ORDERING),
            FlagSay::On(NumericFlag::COUNTER),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Limit,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[
            FlagSay::Off(NumericFlag::ADDITIVE_MATH),
            FlagSay::Off(NumericFlag::RESTRICTED_OPERATORS),
            FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
            FlagSay::Off(NumericFlag::FALLIBLE_CONVERSIONS),
        ],
        primitive: PrimitiveSay::Only(&[Capability::Rel]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Saturating,
        arithmetic: ArithmeticSay::Linear(Arithmetic::Saturating),
        flags: &[
            FlagSay::On(NumericFlag::ADDITIVE_MATH),
            FlagSay::On(&[
                NumericFlag::MathMul,
                NumericFlag::MathDiv,
            ]),
            FlagSay::Off(NumericFlag::UNSATURATED),
            FlagSay::Off(NumericFlag::RESTRICTED_METHODS),
            FlagSay::On(NumericFlag::ORDERING),
        ],
        primitive: PrimitiveSay::Only(&[]),
        float: false,
        checked: false,
        storage: None,
    },
    OverlaySpec {
        kind: OverlayKind::Checked,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[],
        primitive: PrimitiveSay::Inherit,
        float: true,
        checked: true,
        storage: None,
    },
    // `Cfg::settle_step` checks that the type can step and turns `range` on.
    OverlaySpec {
        kind: OverlayKind::Step,
        arithmetic: ArithmeticSay::Inherit,
        flags: &[],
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
        flags: &[],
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

impl Parse for OverlayKind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // `unsafe` is a keyword.
        let name = input.call(Ident::parse_any)?;
        return match Self::of(&snake_case_of(&name.to_string())) {
            Some(it) => Ok(it),
            None => name.fail("unknown overlay"),
        };
    }
}

/// An overlay as you wrote it, such as `sequential { with = display }`.
#[derive(Clone)]
pub(crate) struct Overlay {
    kind: OverlayKind,
    settings: FlagSettings<NumericFlag>,
    /// Where you wrote it. For `#[typekin::sequential]` that is the macro
    /// itself.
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

    fn parse_attr(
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

    /// Whether this is `checked`.
    pub(crate) fn checks(&self) -> bool {
        return self.kind.spec().checked;
    }

    /// Where you wrote it.
    pub(crate) fn span(&self) -> Span {
        return self.span;
    }

    pub(crate) fn accepts_float(&self) -> bool {
        return self.kind.spec().float;
    }

    pub(crate) fn settings(&self) -> &FlagSettings<NumericFlag> {
        return &self.settings;
    }

    /// Changes the flags and what the primitive can do: first as the overlay
    /// says, then as its own `with` and `without` say.
    pub(crate) fn apply(
        &self,
        flags: &mut NumericFlags,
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

    /// Whether the overlay itself turns `flag` on or off.
    fn sets(
        &self,
        flag: NumericFlag,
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

/// All overlays of a type, in the order you wrote them.
#[derive(Default, Clone)]
pub(crate) struct Overlays(Vec<Overlay>);

impl Overlays {
    pub(crate) fn one(it: Overlay) -> Self {
        return Self(vec![it]);
    }

    /// Adds the overlays that you wrote in a macro that already has one, such
    /// as `sequential`. You can write that one again, for example to give it a
    /// body. Besides it, only `unsafe` is allowed.
    pub(crate) fn extend_fixed(
        &mut self,
        written: Self,
    ) -> syn::Result<()> {
        let fixed = self.0[0].kind;
        for overlay in written.0 {
            match overlay.kind {
                kind if kind == fixed => self.0[0] = overlay,
                OverlayKind::Unsafe => self.0.push(overlay),
                _ => {
                    let name = fixed.name();
                    return overlay.span.fail(format!(
                        "`{name}` takes only the overlays `{name}` and `unsafe`"
                    ));
                }
            }
        }
        return Ok(());
    }

    /// The arithmetic of the last overlay that has one.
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
            .find_map(|it| Some((it.kind.spec().storage?, it.span)));
    }

    /// The first overlay that changes more than the storage.
    pub(crate) fn beyond_storage(&self) -> Option<&Overlay> {
        return self.0.iter().find(|it| it.kind.spec().storage.is_none());
    }

    /// Whether the type gets `precedes`.
    pub(crate) fn emits_precedes(&self) -> bool {
        return matches!(
            self.effective(),
            ArithmeticSay::Circular { precedes: true }
        );
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Overlay> {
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
            .find(|overlay| overlay.kind == kind)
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
                return other.contains(&overlay.kind)
                    || !matches!(
                        overlay.kind.spec().arithmetic,
                        ArithmeticSay::Inherit
                    );
            })
            .expect("a conflict has a contributing overlay")
            .span;
    }

    /// Whether you turned `flag` on or off in an overlay, and where. `None` if
    /// you didn't, or if a later overlay changed it again.
    pub(crate) fn explicit_flag(
        &self,
        flag: NumericFlag,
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

/// One overlay or a list. Each one can be there only once.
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

/// Reads the `overlay` of a type that is no number, such as a text. It can only
/// be `unsafe`, without a body. Returns whether it is there.
pub(crate) fn parse_unsafe_overlay(input: ParseStream) -> syn::Result<bool> {
    let overlays = input.parse::<Overlays>()?;
    for Overlay {
        kind,
        settings,
        span,
    } in overlays.iter()
    {
        if *kind != OverlayKind::Unsafe {
            return span.fail(format!(
                "only the `unsafe` overlay is supported here, not `{}`",
                kind.name(),
            ));
        }
        if let Some(span) = settings.first_span() {
            return span.fail(
                "`with` and `without` belong on the type itself here, not in \
                the `unsafe` overlay",
            );
        }
    }
    return Ok(overlays.iter().next().is_some());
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
