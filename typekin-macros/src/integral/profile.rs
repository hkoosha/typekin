use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
    Span,
};
use quote::ToTokens;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::{
    Path,
    braced,
};

use crate::integral::cfg::{
    GRAMMAR,
    IntegralFlag,
    IntegralFlags,
};
use crate::integral::conv::Produce;
use crate::zmachinery::zz_flags::FlagSettings;
use crate::zmachinery::zz_friend::{
    Capability,
    FACET,
    Friend,
};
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
    /// accepted domain: every result is valid (ADR 0055).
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
    /// Whether an `f32`/`f64` value field accepts the profile.
    pub(crate) float: bool,
    /// Whether a facet can select the profile.
    facet: bool,
    /// Whether the profile selects `Wrapping` storage.
    wrapping_storage: bool,
    /// Whether values wrap around: no linear ordering and no `range`.
    circular: bool,
    /// Whether `precedes` is generated.
    precedes: bool,
    /// Whether only its own macro selects the profile: `profile = NAME`
    /// rejects it.
    entry_only: bool,
}

/// Every profile's row, at its kind's index.
const PROFILES: [ProfileSpec; 11] = [
    ProfileSpec {
        kind: ProfileKind::Int,
        arithmetic: Some(Arithmetic::Primitive),
        preset_off: &[],
        preset_on: &[],
        float: true,
        facet: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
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
        float: false,
        facet: true,
        wrapping_storage: false,
        circular: true,
        precedes: true,
        entry_only: false,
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
        float: false,
        facet: true,
        wrapping_storage: false,
        circular: true,
        precedes: false,
        entry_only: false,
    },
    ProfileSpec {
        kind: ProfileKind::Sequential,
        arithmetic: Some(Arithmetic::Checked),
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
        ],
        preset_on: &[],
        float: false,
        facet: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
    },
    ProfileSpec {
        kind: ProfileKind::Wrapping,
        arithmetic: Some(Arithmetic::WrapperWrapping),
        preset_off: &[],
        preset_on: &[],
        float: false,
        facet: true,
        wrapping_storage: true,
        circular: false,
        precedes: false,
        entry_only: false,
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
        float: true,
        facet: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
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
        float: false,
        facet: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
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
        float: false,
        facet: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
    },
    // `int` without operators or fallible conversions: compared with the
    // primitive and converted losslessly, never computed. The restricted
    // math turns `self_friend_rel` off, so the preset turns it back on.
    ProfileSpec {
        kind: ProfileKind::Limit,
        arithmetic: None,
        preset_off: &[
            IntegralFlag::SATURATING_OFF,
            IntegralFlag::RESTRICTED_OPERATORS,
            IntegralFlag::ADDITIVE_MATH,
            IntegralFlag::FALLIBLE_CONVERSIONS,
        ],
        preset_on: &[IntegralFlag::SelfFriendRel],
        float: false,
        facet: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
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
        float: false,
        facet: false,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: true,
    },
    // Arithmetic that saturates at the accepted domain's bounds: `+`, `-`,
    // `*`, `/`, and `Neg`, never `%` or a bitwise operator (ADR 0055).
    ProfileSpec {
        kind: ProfileKind::Saturating,
        arithmetic: Some(Arithmetic::Saturating),
        preset_off: &[
            IntegralFlag::UNSATURATED,
            IntegralFlag::SATURATING_OFF,
        ],
        preset_on: &[],
        float: false,
        facet: true,
        wrapping_storage: false,
        circular: false,
        precedes: false,
        entry_only: false,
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

/// A profile name: `profile = NAME`, a facet, or a fixed-profile macro.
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
}

impl Profile {
    pub(crate) fn from_name(kind: ProfileKind) -> Self {
        return Self {
            kind,
            settings: FlagSettings::default(),
        };
    }

    pub(crate) fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::With => self.settings.parse(rest, true, &GRAMMAR)?,
            Key::Without => self.settings.parse(rest, false, &GRAMMAR)?,
            _ => return Ok(false),
        }

        return Ok(true);
    }

    pub(crate) fn arithmetic(&self) -> Option<Arithmetic> {
        return self.kind.spec().arithmetic;
    }

    pub(crate) fn accepts_float(&self) -> bool {
        return self.kind.spec().float;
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
        return self.arithmetic_or(Arithmetic::Primitive);
    }

    pub(crate) fn arithmetic_or(
        &self,
        fallback: Arithmetic,
    ) -> Arithmetic {
        return self
            .0
            .iter()
            .rev()
            .find_map(Profile::arithmetic)
            .unwrap_or(fallback);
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

impl Parse for Profiles {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        return Ok(Self(zz::one_or_list::<Profile>(input)?.collect()));
    }
}

// =============================================================================

#[derive(Clone)]
pub(crate) struct FacetCfg {
    pub(crate) profile: Profiles,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) ty_out: Option<Produce>,
}

impl Debug for FacetCfg {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f
            .debug_struct("FacetCfg")
            .field("profile", &self.profile.arithmetic())
            .field("friends", &self.friends)
            .field(
                "ty_out",
                &self.ty_out.as_ref().is_some_and(|it| !it.is_self()),
            )
            .finish();
    }
}

impl Parse for FacetCfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let span = input.span();
        let kind = input.parse::<ProfileKind>()?;
        if !kind.spec().facet {
            return span.fail(format!(
                "a {} facet has no operators to select",
                kind.name()
            ));
        }
        let mut profile = Profile::from_name(kind);
        let mut friends = BTreeSet::new();
        let mut ty_out = None;

        if input.peek(syn::token::Brace) {
            let content;
            let _ = braced!(content in input);
            zz::parse_inner(&content, Site::Facet, |attr, rest| {
                if profile.parse_attr(attr, rest)? {
                    return Ok(true);
                }

                match attr {
                    Key::Friend => {
                        // Facets select Math and Bit operations independently.
                        friends = FACET.parse_list(rest)?;
                    }
                    Key::Produce => ty_out = Some(rest.parse()?),
                    _ => return Ok(false),
                }

                return Ok(true);
            })?;
        }

        return Ok(Self {
            profile: Profiles::one(profile),
            friends,
            ty_out,
        });
    }
}

impl FacetCfg {
    pub(crate) fn requires_wrapping_storage(&self) -> bool {
        return self.profile.requires_wrapping_storage();
    }

    pub(crate) fn explicit_flag(
        &self,
        flag: IntegralFlag,
    ) -> Option<(bool, Span)> {
        return self.profile.explicit_flag(flag);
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
    /// A facet slot, dispatched through its operator's `{Op}Rhs` trait: one
    /// right-hand type (`None`: the wrapper itself) and the conversion its
    /// friend declares.
    Facet {
        ty: Option<Path>,
        conversion: Option<Path>,
    },
    /// Nothing: a unary operator.
    Unary,
}

/// One right-hand side of an operator: who stands there, the arithmetic
/// that combines the raw values, and what the result is produced as. Its
/// owner (the root or a facet) also says which forms it gets.
#[derive(Clone)]
pub(crate) struct Slot {
    pub(crate) rhs: RhsKind,
    pub(crate) arithmetic: Arithmetic,
    pub(crate) produce: Produce,
    /// The operator itself: its owner has the `math_*` flag on.
    pub(crate) regular: bool,
    /// `{Op}Assign`: its owner has the `assign_*` flag on and the output
    /// is `Self`.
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
            RhsKind::Facet { ty: Some(ty), .. } => {
                format!("facet {}", ty.to_token_stream())
            }
            RhsKind::Facet { ty: None, .. } => "facet Self".to_string(),
            RhsKind::Unary => "none".to_string(),
        };
        return f
            .debug_struct("Slot")
            .field("rhs", &rhs)
            .field("arithmetic", &self.arithmetic)
            .field("produce", &!self.produce.is_self())
            .field("regular", &self.regular)
            .field("assign", &self.assign)
            .finish();
    }
}

/// Every operator's right-hand sides: one ordered slot list per operator,
/// built once from the facets or from the root configuration. Slot order is
/// the same type first, then friends and facet slots as the configuration
/// keeps them.
#[derive(Debug, Default)]
pub(crate) struct Slots {
    by_facets: bool,
    rows: BTreeMap<Op, Vec<Slot>>,
}

impl Slots {
    /// An empty table; `by_facets` says which path the wrapper takes.
    pub(crate) fn new(by_facets: bool) -> Self {
        return Self {
            by_facets,
            rows: BTreeMap::new(),
        };
    }

    /// Whether facets build the slots of the operators that take a value.
    /// Otherwise, the root does, as it always does for shifts and unary
    /// operators.
    pub(crate) fn by_facets(&self) -> bool {
        return self.by_facets;
    }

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
