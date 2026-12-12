use std::collections::BTreeMap;
use std::fmt::{
    Debug,
    Formatter,
};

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
    WrapperWrapping,
    Checked,
    /// The primitive's `saturating_*`, then clamped to the hull of the
    /// accepted domain: every result is valid (ADR 0016).
    Saturating,
}

impl Arithmetic {
    /// The arithmetic with the same results that `const` code can call:
    /// the operators of `Wrapping` are not const, the primitive's
    /// `wrapping_*` methods are.
    pub(crate) fn konst(self) -> Self {
        return match self {
            Self::WrapperWrapping => Self::PrimitiveWrapping,
            Self::Primitive
            | Self::PrimitiveWrapping
            | Self::Checked
            | Self::Saturating => self,
        };
    }
}

/// One of the runtime's arithmetic types (ADR 0038): the operators of an
/// `rt` wrapper compute as the one its `Aspects::Arith` names.
pub(crate) struct RuntimeArith {
    pub(crate) name: &'static str,
    /// The arithmetic it computes as; `None` for floats, whose one
    /// arithmetic is the operator itself.
    pub(crate) arithmetic: Option<Arithmetic>,
}

/// The runtime's arithmetic types. Both wrapping arithmetics are
/// `Wrapping`: the runtime reads `raw()` and never sees `Wrapping` storage.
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
        let arithmetic = arithmetic.map(Arithmetic::konst);
        return RUNTIME_ARITHS
            .iter()
            .find(|it| it.arithmetic == arithmetic)
            .expect("every arithmetic has a runtime type");
    }
}

/// What a profile is: one row of [`PROFILES`] per [`ProfileKind`].
pub(crate) struct ProfileSpec {
    kind: ProfileKind,
    /// The arithmetic the profile selects; `None` keeps the one selected
    /// before it.
    arithmetic: Option<Arithmetic>,
    /// Flags the preset turns off; layering the profile also resets their
    /// explicit settings.
    preset_off: &'static [&'static [IntegralFlag]],
    /// Flags the preset turns on; layering the profile also resets their
    /// explicit settings.
    preset_on: &'static [IntegralFlag],
    /// The capabilities the wrapper's own primitive gets without being
    /// declared a friend; `None` keeps those granted before it.
    primitive: Option<&'static [Capability]>,
    /// Whether an `f32`/`f64` value field accepts the profile.
    pub(crate) float: bool,
    /// Whether the profile selects `Wrapping` storage.
    wrapping_storage: bool,
    /// Whether values wrap around: no linear ordering and no `range`.
    circular: bool,
    /// Whether `precedes` is generated.
    precedes: bool,
    /// Whether only its own macro selects the profile: `profile = NAME`
    /// rejects it.
    entry_only: bool,
    /// Whether the profile reports every failure instead of panicking
    /// (`PanicAt::Nothing`, ADR 0008): `checked`, a modifier that selects
    /// no arithmetic and combines with any other profile.
    checked: bool,
}

/// Every profile's row, at its kind's index.
const PROFILES: [ProfileSpec; 13] = [
    ProfileSpec {
        kind: ProfileKind::Int,
        arithmetic: Some(Arithmetic::Primitive),
        preset_off: &[],
        preset_on: &[],
        primitive: None,
        float: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    ProfileSpec {
        kind: ProfileKind::Circular,
        arithmetic: Some(Arithmetic::PrimitiveWrapping),
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ORDERING,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: true,
        precedes: true,
        entry_only: false,
        checked: false,
    },
    // `circular` with `precedes` off.
    ProfileSpec {
        kind: ProfileKind::Delta,
        arithmetic: Some(Arithmetic::PrimitiveWrapping),
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ORDERING,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: true,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    ProfileSpec {
        kind: ProfileKind::Sequential,
        arithmetic: Some(Arithmetic::Checked),
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    ProfileSpec {
        kind: ProfileKind::Wrapping,
        arithmetic: Some(Arithmetic::WrapperWrapping),
        preset_off: &[],
        preset_on: &[],
        primitive: None,
        float: false,
        wrapping_storage: true,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    ProfileSpec {
        kind: ProfileKind::Point,
        arithmetic: None,
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::POINT_OFF,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    ProfileSpec {
        kind: ProfileKind::Nominal,
        arithmetic: None,
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ORDERING,
            IntegralFlag::ADDITIVE_MATH,
            IntegralFlag::FALLIBLE_CONVERSIONS,
            IntegralFlag::NOMINAL_OFF,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    // `sequential` without operators, stepped by `next` from `FIRST`.
    ProfileSpec {
        kind: ProfileKind::Counter,
        arithmetic: Some(Arithmetic::Checked),
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ADDITIVE_MATH,
        ],
        preset_on: IntegralFlag::COUNTER,
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    // `int` without operators or fallible conversions: compared with the
    // primitive and converted losslessly, never computed.
    ProfileSpec {
        kind: ProfileKind::Limit,
        arithmetic: None,
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ADDITIVE_MATH,
            IntegralFlag::FALLIBLE_CONVERSIONS,
        ],
        preset_on: &[],
        primitive: Some(&[Capability::Rel]),
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    // `nominal` with linear ordering: versions compare. Only
    // `#[typekin::version]` selects it, which adds the supported set.
    ProfileSpec {
        kind: ProfileKind::Version,
        arithmetic: None,
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ADDITIVE_MATH,
            IntegralFlag::FALLIBLE_CONVERSIONS,
            IntegralFlag::NOMINAL_OFF,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: true,
        checked: false,
    },
    // Arithmetic that saturates at the accepted domain's bounds: `+`, `-`,
    // `*`, `/`, and `Neg`, never `%` or a bitwise operator (ADR 0016).
    ProfileSpec {
        kind: ProfileKind::Saturating,
        arithmetic: Some(Arithmetic::Saturating),
        preset_off: &[
            IntegralFlag::UNSATURATED,
            IntegralFlag::SATURATING_OFF,
        ],
        preset_on: &[],
        primitive: Some(&[]),
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
    // Every failure reported, none panicking: operators return `Result`,
    // arithmetic is checked in every build, and a form that would have to
    // panic is left out. It changes nothing else, so it stands beside any
    // profile, before or after.
    ProfileSpec {
        kind: ProfileKind::Checked,
        arithmetic: None,
        preset_off: &[],
        preset_on: &[],
        primitive: None,
        float: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: true,
    },
    // The nightly `Step` (ADR 0014): a modifier like `checked`, selecting
    // no arithmetic; `Cfg::settle_step` checks that the type can step and
    // turns `range` on.
    ProfileSpec {
        kind: ProfileKind::Step,
        arithmetic: None,
        preset_off: &[],
        preset_on: &[],
        primitive: None,
        float: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
        checked: false,
    },
];

// Every row of `PROFILES` is at its kind's index.
const _: () = {
    let mut index = 0;
    while index < PROFILES.len() {
        assert!(PROFILES[index].kind as usize == index);
        index += 1;
    }
};

/// A profile name: `profile = NAME` or a fixed-profile macro.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum ProfileKind {
    Int,
    Circular,
    Delta,
    Sequential,
    Wrapping,
    Point,
    Nominal,
    Counter,
    Limit,
    Version,
    Saturating,
    Checked,
    Step,
}

impl Named for ProfileKind {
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
        (Self::Version, "version"),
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
    let table = ProfileKind::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl ProfileKind {
    pub(crate) fn spec(self) -> &'static ProfileSpec {
        return &PROFILES[self as usize];
    }
}

impl Parse for ProfileKind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let name = input.parse::<Ident>()?;
        return match Self::of(&snake_case_of(&name.to_string())) {
            Some(it) => Ok(it),
            None => name.fail("unknown profile"),
        };
    }
}

/// A selected profile: its kind and the settings of its body.
#[derive(Clone)]
pub(crate) struct Profile {
    kind: ProfileKind,
    settings: FlagSettings<IntegralFlag>,
    /// Where the profile is named; a fixed-profile macro's is the call
    /// site.
    span: Span,
}

impl Profile {
    pub(crate) fn from_name(kind: ProfileKind) -> Self {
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

    pub(crate) fn arithmetic(&self) -> Option<Arithmetic> {
        return self.kind.spec().arithmetic;
    }

    /// Whether the profile reports every failure (`checked`).
    pub(crate) fn checks(&self) -> bool {
        return self.kind.spec().checked;
    }

    /// Where the profile is named.
    pub(crate) fn span(&self) -> Span {
        return self.span;
    }

    pub(crate) fn accepts_float(&self) -> bool {
        return self.kind.spec().float;
    }

    /// The capabilities the primitive gets from this profile, if it says.
    pub(crate) fn primitive(&self) -> Option<&'static [Capability]> {
        return self.kind.spec().primitive;
    }

    pub(crate) fn settings(&self) -> &FlagSettings<IntegralFlag> {
        return &self.settings;
    }

    /// Flags the preset turns off; layering the profile also resets their
    /// explicit settings.
    fn preset_off(&self) -> &'static [&'static [IntegralFlag]] {
        return self.kind.spec().preset_off;
    }

    /// Flags the preset turns on; layering the profile also resets their
    /// explicit settings.
    fn preset_on(&self) -> &'static [IntegralFlag] {
        return self.kind.spec().preset_on;
    }

    /// Applies the preset.
    pub(crate) fn apply(
        &self,
        it: &mut IntegralFlags,
    ) {
        for flags in self.preset_off() {
            it.clear(flags);
        }
        for flag in self.preset_on() {
            it.set(*flag, true);
        }
    }

    pub(crate) fn resets_flag(
        &self,
        flag: IntegralFlag,
    ) -> bool {
        return self.preset_off().iter().any(|flags| flags.contains(&flag))
            || self.preset_on().contains(&flag);
    }
}

impl Parse for Profile {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let mut profile = Self::from_name(input.parse()?);
        profile.span = span;
        if profile.kind.spec().entry_only {
            return span.fail(format!(
                "the {0} profile is its own macro; use #[typekin::{0}]",
                profile.kind.name(),
            ));
        }

        if input.peek(syn::token::Brace) {
            let content;
            let _ = braced!(content in input);
            zz::parse_inner(&content, Site::Root, |attr, rest| {
                return profile.parse_attr(attr, rest);
            })?;
        }

        return Ok(profile);
    }
}

#[derive(Default, Clone)]
pub(crate) struct Profiles(Vec<Profile>);

impl Profiles {
    pub(crate) fn one(it: Profile) -> Self {
        return Self(vec![it]);
    }

    fn effective(&self) -> Option<&Profile> {
        return self
            .0
            .iter()
            .rev()
            .find(|profile| profile.arithmetic().is_some());
    }

    pub(crate) fn arithmetic(&self) -> Arithmetic {
        return self
            .0
            .iter()
            .rev()
            .find_map(Profile::arithmetic)
            .unwrap_or(Arithmetic::Primitive);
    }

    pub(crate) fn requires_wrapping_storage(&self) -> bool {
        return self
            .effective()
            .is_some_and(|profile| profile.kind.spec().wrapping_storage);
    }

    pub(crate) fn is_circular(&self) -> bool {
        return self
            .effective()
            .is_some_and(|profile| profile.kind.spec().circular);
    }

    pub(crate) fn is_default(&self) -> bool {
        return self.0.is_empty();
    }

    pub(crate) fn emits_precedes(&self) -> bool {
        return self
            .effective()
            .is_some_and(|profile| profile.kind.spec().precedes);
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &Profile> {
        return self.0.iter();
    }

    /// Where the `step` profile is named, if it is.
    pub(crate) fn step_span(&self) -> Option<Span> {
        return self
            .0
            .iter()
            .find(|profile| profile.kind == ProfileKind::Step)
            .map(|profile| profile.span);
    }

    /// Where the last profile whose preset turns one of `flags` on is
    /// named, if one does.
    pub(crate) fn turning_on(
        &self,
        flags: &[IntegralFlag],
    ) -> Option<Span> {
        return self
            .0
            .iter()
            .rev()
            .find(|profile| {
                return profile.preset_on().iter().any(|it| flags.contains(it));
            })
            .map(|profile| profile.span);
    }

    /// The explicit setting of `flag` that survives the profiles in order:
    /// a profile whose preset resets `flag` drops earlier settings before
    /// its own apply.
    pub(crate) fn explicit_flag(
        &self,
        flag: IntegralFlag,
    ) -> Option<(bool, Span)> {
        let mut setting = None;
        for profile in self.iter() {
            if profile.resets_flag(flag) {
                setting = None;
            }
            if let Some(value) = profile.settings().flag(flag) {
                setting = Some(value);
            }
        }
        return setting;
    }
}

/// One profile or a list; a profile listed twice is an error at the second.
impl Parse for Profiles {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut profiles = Vec::<Profile>::new();
        for profile in zz::one_or_list::<Profile>(input)? {
            if profiles.iter().any(|it| it.kind == profile.kind) {
                return profile.span.fail("duplicated profile");
            }
            profiles.push(profile);
        }
        return Ok(Self(profiles));
    }
}

/// What stands on an operator's right-hand side.
#[derive(Clone)]
pub(crate) enum RhsKind {
    /// The wrapper itself: `Add for Ty`.
    Same,
    /// A raw `usize` amount: a shift's bits.
    Amount,
    /// Any friend holding the capability, converted by the seal: one
    /// `{Op}Rhs` impl over `T: Math + Seal`, and `Add<F> for Ty` for each
    /// such friend `F`.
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

impl Debug for Slot {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        let rhs = match &self.rhs {
            RhsKind::Same => "Self".to_string(),
            RhsKind::Amount => "usize".to_string(),
            RhsKind::Friend(capability) => capability.name().to_string(),
            RhsKind::Unary => "none".to_string(),
        };
        return f
            .debug_struct("Slot")
            .field("rhs", &rhs)
            .field("arithmetic", &self.arithmetic)
            .field("produce", &!self.produce.is_self())
            .field("assign", &self.assign)
            .finish();
    }
}

/// Every operator's right-hand sides: one ordered slot list per operator,
/// built once from the root configuration. Slot order is the same type
/// first, then the friends as the configuration keeps them.
#[derive(Debug, Default)]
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
