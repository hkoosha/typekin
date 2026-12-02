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
    TokenStream,
};
use quote::{
    ToTokens,
    quote,
};
use syn::Path;
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned as _;

use crate::integral::Niche;
use crate::integral_proof::ProveItem;
use crate::zz_conv::Produce;
use crate::zz_domain::{
    Const,
    Domain,
};
use crate::zz_domain_float::MathProvider;
use crate::zz_domain_int::ResolvedDomain;
use crate::zz_flags::{
    Flag,
    FlagGrammar,
    FlagRow,
    FlagSettings,
    Flags,
    KonstFlags,
};
use crate::zz_forward::Table;
use crate::zz_friend::{
    Capability,
    FACET_OPERATORS,
    FLOAT,
    Friend,
    INTEGRAL,
    check_typekin,
    check_via,
    check_within,
    upsert_friend,
};
use crate::zz_hide::{
    HideCfg,
    HideIn,
};
use crate::zz_lib::{
    Form,
    Key,
    Konst,
    KonstFamily,
    Konsts,
    Named,
    Removals,
    Site,
    ValidationCfg,
};
use crate::zz_names::NameKey;
use crate::zz_profile_integral::{
    Arithmetic,
    FacetCfg,
    Profile,
    ProfileKind,
    Profiles,
    RhsKind,
    Slot,
    Slots,
};
use crate::zz_rt::{
    RUNTIME_KONSTS,
    Rt,
    check_runtime_konsts,
};
use crate::zz_rt_rows::RowTrait;
use crate::zz_runner::{
    MkErr,
    snake_case_of,
};
use crate::zz_values::{
    FnName,
    Int,
    N,
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
    Width,
};
use crate::{
    marker_tree,
    zz_lib as zz,
};

/// The `with`/`without` grammar of an integral configuration level.
pub(crate) const GRAMMAR: FlagGrammar = FlagGrammar {
    konsts: Some(KonstFamily::Integral),
    removals: &[
        Form::Regular,
        Form::Checked,
    ],
};

/// The most values enum storage covers by default (ADR 0038, Q21).
const ENUM_STORAGE_DEFAULT: u128 = 256;

/// The most values enum storage covers with `with = enum_storage`.
const ENUM_STORAGE_MAX: u128 = 4096;

/// How many values `lo..=hi` holds, where that fits `u128`.
fn hull_values((lo, hi): (Int, Int)) -> Option<u128> {
    let span = match (lo, hi) {
        (Int::NonNegative(lo), Int::NonNegative(hi)) => hi.checked_sub(lo),
        (Int::Negative(lo), Int::NonNegative(hi)) => lo.checked_add(hi),
        (Int::Negative(lo), Int::Negative(hi)) => lo.checked_sub(hi),
        (Int::NonNegative(_), Int::Negative(_)) => None,
    };
    return span?.checked_add(1);
}

/// Niche storage's encoding of `subject` at `width` (ADR 0034): the
/// excluded value moved onto 0 is unsigned `MAX` or signed `-1` (`!raw`),
/// signed `MIN` (`raw ^ MIN`), else the value past the domain's hull, else
/// the excluded value next to a piece of the domain's form nearest to 0
/// (`raw.wrapping_sub(e)`); or what the domain lacks.
fn niche_code(
    domain: &ResolvedDomain,
    subject: N,
    width: Width,
) -> Result<Niche, String> {
    let (min, max) = subject.bounds_for_pointer_width(width);
    let excluded = |it: &Int| !domain.contains(*it, width);
    let minus_one = Int::Negative(1);
    if !subject.is_signed() && excluded(&max) {
        return Ok(Niche::Not);
    }
    if subject.is_signed() && excluded(&min) {
        return Ok(Niche::Flip);
    }
    if subject.is_signed() && excluded(&minus_one) {
        return Ok(Niche::Not);
    }
    let form = domain.values(width).map_err(|_| {
        return "an excluded `MAX`, `MIN` or `-1`, or a domain typekin can \
            list at every pointer width"
            .to_string();
    })?;
    let lo = form.pieces.iter().map(|it| it.lo).min();
    let hi = form.pieces.iter().map(|it| it.hi).max();
    if let Some(past) = hi.filter(|it| *it < max).and_then(Int::successor) {
        return Ok(Niche::Shift(past));
    }
    if let Some(below) = lo.filter(|it| min < *it).and_then(Int::predecessor) {
        return Ok(Niche::Shift(below));
    }
    // Within a residue, a piece's neighbors are excluded where they exist;
    // a residue without pieces holds the neighbors of the others' ends.
    let modulus = Int::NonNegative(form.modulus);
    let hole = form
        .pieces
        .iter()
        .flat_map(|it| {
            return [
                it.lo.predecessor(),
                it.hi.successor(),
                it.lo.checked_sub(modulus),
                it.hi.checked_add(modulus),
            ];
        })
        .flatten()
        .filter(|it| min <= *it && *it <= max && excluded(it))
        .min_by_key(|it| (it.magnitude(), it.is_negative()));
    return hole.map(Niche::Shift).ok_or_else(|| {
        return "a domain that excludes a value at every pointer width"
            .to_string();
    });
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum NonZeroPolicy {
    #[default]
    Infer,
    Require,
    Suppress,
}

/// The value field's numeric kind, fixed by the entry point before parsing.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Kind {
    #[default]
    Int,
    Float,
}

/// `panic_at = anything | arithmetic | overflow | nothing`: what generated
/// code may still panic on. Below `anything`, an operation that could fail
/// returns `Result<T, Option<Raw>>` (`error = Name`: `Result<T, Name>`):
/// `Some(raw)` for an invalid result, `None` when there is no result
/// (division by zero, checked overflow).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum PanicAt {
    /// Validation failures and arithmetic panic.
    #[default]
    Anything,
    /// Only Rust's arithmetic panics: division by zero and overflow.
    Arithmetic,
    /// Only Rust's `overflow-checks`, which release builds turn off.
    Overflow,
    /// Nothing panics.
    Nothing,
}

impl Named for PanicAt {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Anything, "anything"),
        (Self::Arithmetic, "arithmetic"),
        (Self::Overflow, "overflow"),
        (Self::Nothing, "nothing"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = PanicAt::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

impl PanicAt {
    /// Whether operations that could fail return `Result` instead of
    /// panicking.
    pub(crate) fn fallible(self) -> bool {
        return self != Self::Anything;
    }

    /// Whether division and remainder check for a zero divisor and
    /// `MIN / -1`.
    pub(crate) fn checks_division(self) -> bool {
        return matches!(self, Self::Overflow | Self::Nothing);
    }

    /// Whether overflow is checked rather than left to `overflow-checks`.
    pub(crate) fn checks_overflow(self) -> bool {
        return self == Self::Nothing;
    }
}

/// `enforcement = lax | invariant | strict`: who checks a failure that
/// panics, and when. A failure `panic_at` reports as `Err` is always checked
/// by typekin.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Enforcement {
    /// rustc's checks follow the build; typekin's own checks on infallible
    /// paths run only with `debug_assertions`.
    Lax,
    /// rustc's checks follow the build; typekin's own checks always run.
    #[default]
    Invariant,
    /// Typekin checks every precondition itself, before the operation, in
    /// every build.
    Strict,
}

impl Named for Enforcement {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Lax, "lax"),
        (Self::Invariant, "invariant"),
        (Self::Strict, "strict"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Enforcement::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// `unsafe_code = allow | deny`: whether generated code may use `unsafe`
/// where it buys an optimization no safe form gives (ADR 0039). `allow` is
/// the default, except under `enforcement = lax` and for floats.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum UnsafeCode {
    Allow,
    Deny,
}

impl Named for UnsafeCode {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Allow, "allow"),
        (Self::Deny, "deny"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = UnsafeCode::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// `round = half_away | floor | ceil`: how a `Rescale` friend's value
/// rounds where it falls between two integers of the target.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum Round {
    /// To the nearer integer, a tie away from zero.
    #[default]
    HalfAway,
    /// Toward negative infinity.
    Floor,
    /// Toward positive infinity.
    Ceil,
}

impl Named for Round {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::HalfAway, "half_away"),
        (Self::Floor, "floor"),
        (Self::Ceil, "ceil"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Round::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// What a form does with a body that may fail.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Translation {
    /// The body's value is the form's output: nothing can fail, or the
    /// form returns the `Result`.
    Pass,
    /// A failure panics.
    Unwrap,
}

/// How a form whose body `fails` (an invalid result, or none) turns it into
/// its output; `None` when no such form is generated. A failure panics at
/// `panic_at = anything`. Below it a form returns the `Result`, unless its
/// output is fixed (an assignment, `of`, `map`, `Step`): a function never
/// changes its signature with the level, so that form is left out.
pub(crate) fn translate(
    fails: bool,
    panic_at: PanicAt,
    fixed_output: bool,
) -> Option<Translation> {
    if !fails {
        return Some(Translation::Pass);
    }
    if !panic_at.fallible() {
        return Some(Translation::Unwrap);
    }
    return match fixed_output {
        true => None,
        false => Some(Translation::Pass),
    };
}

/// The settings that hold for a whole wrapper: `konst`, the resolved
/// `konst_*` settings, `panic_at`, `enforcement`, `error`, `unsafe_code`,
/// the failure messages' `noun` and `message`, `Rescale`'s `round`, and the
/// runtime's `rt_path`.
#[derive(Default)]
pub(crate) struct WrapperWide {
    pub(crate) konst: Konst,
    pub(crate) konsts: KonstFlags,
    /// `panic_at = ...`: what generated code may still panic on.
    pub(crate) panic_at: PanicAt,
    /// `enforcement = ...` with the span of its value; `None` is the
    /// default, `invariant`.
    pub(crate) enforcement: Option<(Enforcement, Span)>,
    /// `error = ...`: the error type of fallible results.
    pub(crate) error: zz::ErrorChoice,
    /// `unsafe_code = ...` with the span of its value; `None` is the
    /// default (`unsafe_code()`).
    pub(crate) unsafe_code: Option<(UnsafeCode, Span)>,
    /// `noun = "..."` and `message = "..."`.
    pub(crate) wording: zz::Wording,
    /// `round = ...` with the span of its value; `None` is the default,
    /// `half_away`.
    pub(crate) round: Option<(Round, Span)>,
    /// `rt_path = PATH`: where `with = rt` finds the runtime traits.
    pub(crate) rt_path: Option<Path>,
}

impl WrapperWide {
    /// Parses the value of a wrapper-wide key; `false` for any other key.
    fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::Konst => self.konst = rest.parse()?,
            Key::PanicAt => self.panic_at = zz::parse_choice(rest)?,
            Key::Enforcement => {
                let span = rest.span();
                self.enforcement = Some((zz::parse_choice(rest)?, span));
            }
            Key::Error => self.error = zz::parse_error(rest)?,
            Key::Noun | Key::Message => {
                return self.wording.parse_attr(attr, rest);
            }
            Key::UnsafeCode => {
                let span = rest.span();
                self.unsafe_code = Some((zz::parse_choice(rest)?, span));
            }
            Key::Round => {
                let span = rest.span();
                self.round = Some((zz::parse_choice(rest)?, span));
            }
            Key::RtPath => self.rt_path = Some(rest.parse()?),
            _ => return Ok(false),
        }

        return Ok(true);
    }

    /// Whether generated code may use `unsafe`: as written, else `allow`,
    /// except under `enforcement = lax`, whose checks do not run in every
    /// build.
    pub(crate) fn unsafe_code(&self) -> UnsafeCode {
        return match (self.unsafe_code, self.enforcement()) {
            (Some((it, _)), _) => it,
            (None, Enforcement::Lax) => UnsafeCode::Deny,
            (None, _) => UnsafeCode::Allow,
        };
    }

    /// What the settings rule out together: `lax` guards only checks that
    /// panic, below `panic_at = anything` every validation is reported
    /// instead, and `unsafe_code = allow` needs checks in every build.
    pub(crate) fn validate(&self) -> syn::Result<()> {
        if let Some((Enforcement::Lax, span)) = self.enforcement
            && self.panic_at.fallible()
        {
            return span.fail(format!(
                "enforcement = lax guards checks that panic; panic_at = {} \
                reports every validation failure, which leaves nothing to \
                guard",
                self.panic_at.name(),
            ));
        }
        if let Some((UnsafeCode::Allow, span)) = self.unsafe_code
            && self.enforcement() == Enforcement::Lax
        {
            return span.fail(
                "unsafe_code = allow rests on checks that run in every build; \
                enforcement = lax runs them only with debug assertions",
            );
        }
        return Ok(());
    }

    /// The `enforcement` level, `invariant` by default.
    pub(crate) fn enforcement(&self) -> Enforcement {
        return self
            .enforcement
            .map_or(Enforcement::Invariant, |(it, _)| it);
    }

    /// Takes the constness, `enforcement`, `unsafe_code`, and wording of
    /// the `outer` family this wrapper is nested in: each `konst_*` flag
    /// takes the outer value, and a disagreeing nested explicit setting
    /// fails at its span. `panic_at` stays: no outer family has one; so
    /// does `error`.
    /// Call after `Cfg::resolve`, which clears the konst flags.
    pub(crate) fn embed(
        &mut self,
        outer: &Self,
    ) -> syn::Result<()> {
        for flag in KonstFamily::Integral.konsts() {
            let required = outer
                .konsts
                .konst_for(&[flag], || outer.konst.enables(&[flag]));
            if let Some((value, span)) = self.konsts.get(flag)
                && value != required
            {
                return span.fail(
                    "this value is not compatible with own konst config of bitflag",
                );
            }
            self.konsts.insert(flag, required, Span::call_site());
        }
        self.konst = outer.konst;
        self.enforcement = outer.enforcement;
        self.unsafe_code = outer.unsafe_code;
        self.wording = outer.wording.clone();
        return Ok(());
    }
}

/// The settings of `#[typekin::version]` (ADR 0050): the versions this
/// build reads, the version it writes, and the name of the error
/// `require_supported` returns. `supported` is the integral domain
/// language, but no validation: every raw value is a version.
#[derive(Clone, Default)]
pub(crate) struct VersionCfg {
    /// `supported = SET`.
    supported: Option<Domain>,
    /// `current = VALUE`: a constant of the domain language.
    current: Option<Const>,
    /// `error = Name`: the error's name, else `{Type}Unsupported`.
    pub(crate) error: Option<Ident>,
    /// `supported` and `current` resolved for the value type: by
    /// `Cfg::settle_version`.
    resolved: Option<(ResolvedDomain, [Int; Width::COUNT])>,
}

impl VersionCfg {
    /// Parses the value of `supported`, `current`, or `error`; `false` for
    /// any other key. `error` only names the generated error, which
    /// `require_supported` always returns, so `error = ()` is an error.
    fn parse_attr(
        &mut self,
        attr: Key,
        rest: ParseStream,
    ) -> syn::Result<bool> {
        match attr {
            Key::Supported => self.supported = Some(rest.parse()?),
            Key::Current => self.current = Some(rest.parse()?),
            Key::Error => {
                let span = rest.span();
                self.error = match zz::parse_error(rest)? {
                    zz::ErrorChoice::Named(name) => Some(name),
                    zz::ErrorChoice::Unit => {
                        return span.fail(
                            "`require_supported` always returns a generated \
                            error; `error = Name` names it",
                        );
                    }
                };
            }
            _ => return Ok(false),
        }
        return Ok(true);
    }

    /// `supported` and `current` are required.
    fn check_complete(&self) -> syn::Result<()> {
        if self.supported.is_none() {
            return Span::call_site().fail(
                "a version needs `supported = SET`, the versions this build \
                reads",
            );
        }
        if self.current.is_none() {
            return Span::call_site().fail(
                "a version needs `current = VALUE`, the version this build \
                writes",
            );
        }
        return Ok(());
    }

    /// Resolves `supported` for `raw` at every pointer width, and checks
    /// that `current` is a `raw` value in it there.
    fn settle(
        &mut self,
        raw: N,
    ) -> syn::Result<()> {
        let supported = self.supported.as_ref().expect("checked at parse");
        let current = self.current.as_ref().expect("checked at parse");
        let resolved = supported.resolve_as(
            raw,
            false,
            (
                "supported",
                "a version needs values this build does not read",
            ),
        )?;
        let values = current.int_values(raw)?;
        let text = supported.text();
        let verdicts = Width::ALL.map(|width| {
            let value = values[width.index()];
            let (min, max) = raw.bounds_for_pointer_width(width);
            if value < min || value > max {
                return Some(format!(
                    "`current` is not a {} value: {value}",
                    raw.name()
                ));
            }
            if !resolved.contains(value, width) {
                return Some(format!(
                    "`current` is not in `supported`: {value} is outside \
                    `{text}`"
                ));
            }
            return None;
        });
        if let Some(position) = verdicts.iter().position(Option::is_some) {
            let verdict =
                verdicts[position].clone().expect("a failing verdict");
            return match verdicts.iter().all(|it| *it == verdicts[position]) {
                true => current.span.fail(verdict),
                false => current.span.fail(format!(
                    "{verdict} at {}-bit pointer width",
                    Width::ALL[position]
                )),
            };
        }
        self.resolved = Some((resolved, values));
        return Ok(());
    }

    /// `supported` as written.
    pub(crate) fn supported_text(&self) -> &str {
        return self.supported.as_ref().map_or("", Domain::text);
    }

    /// `supported`, resolved for the value type.
    pub(crate) fn supported(&self) -> &ResolvedDomain {
        return &self.resolved.as_ref().expect("settled before emission").0;
    }

    /// `current` at each pointer width.
    pub(crate) fn current(&self) -> [Int; Width::COUNT] {
        return self.resolved.as_ref().expect("settled before emission").1;
    }
}

/// Who opens a slot.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Owner {
    /// The root of a wrapper without facets.
    Root,
    /// The root as the default facet: it takes the slots no facet claimed.
    Default,
    /// The facet at this index.
    Facet(usize),
}

/// A configuration level that opens operator slots: the root, or a facet
/// over it.
struct Level<'a> {
    flags: IntegralFlags,
    arithmetic: Arithmetic,
    produce: &'a Produce,
    owner: Owner,
}

impl Level<'_> {
    /// The level's slot of `operator` for `rhs`, with the forms its flags
    /// turn on; `None` when it opens none. An assignment needs a `Self`
    /// output. A facet opens a slot only for an operator it has on, while
    /// the root keeps an assignment whose operator is off.
    fn slot(
        &self,
        operator: &OpSpec,
        rhs: RhsKind,
    ) -> Option<Slot> {
        let flags = IntegralFlag::of_op(operator.op);
        let root = self.owner == Owner::Root;
        let regular = self.flags.has(flags.math);
        let assign = self.produce.is_self()
            && flags.assign.is_some_and(|flag| self.flags.has(flag));
        if !regular && !(root && assign) {
            return None;
        }
        return Some(Slot {
            rhs,
            arithmetic: self.arithmetic,
            produce: self.produce.clone(),
            regular,
            assign,
        });
    }
}

/// A facet slot while the facets resolve: who claimed it, and where.
struct Claim {
    slot: Slot,
    /// The right-hand type as written; `Self` for the wrapper itself.
    identity: String,
    owner: Owner,
    span: Span,
}

#[derive(Default)]
pub(crate) struct Cfg {
    pub(crate) wide: WrapperWide,
    root: FlagSettings<IntegralFlag>,
    /// `without = fn_{name}` from the profiles and the root.
    pub(crate) removals: Removals,
    pub(crate) get_raw: Option<Path>,
    /// The `Default` taken from the item's `#[derive]`, which typekin
    /// generates instead.
    pub(crate) derived_default: Option<Path>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) validation: ValidationCfg,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) flags: IntegralFlags,
    pub(crate) non_zero: NonZeroPolicy,
    wrapping_storage: bool,
    pub(crate) ty_out: Produce,
    pub(crate) profile: Profiles,
    pub(crate) facets: Vec<FacetCfg>,
    /// Every operator's slots: the facets' rows from `resolve`, the root's
    /// from `settle`.
    pub(crate) slots: Slots,
    facets_present: bool,
    /// Set by bitflag, whose named values are `const` items built through
    /// `_or_panic`: its validation must stay const-callable.
    pub(crate) const_validation_required: bool,
    /// Set by bitflag when the user declares the value type (`without =
    /// make_value`): typekin cannot add a derive to it.
    pub(crate) user_declared: bool,
    pub(crate) hide_in: crate::zz_hide::HideIn,
    /// `lit_name = ident`: overrides the literal macro's name.
    pub(crate) lit_name: Option<Ident>,
    /// `lit_path = crate::…::Type`: the path the literal macro expands to.
    pub(crate) lit_path: Option<Path>,
    /// `prove = [...]`: operations that must be proven closed.
    pub(crate) prove: Vec<ProveItem>,
    pub(crate) kind: Kind,
    /// `math = core | std | nightly` (floats only).
    pub(crate) math: MathProvider,
    /// The value field is not private, so code outside the generated API
    /// can store any value: generated code must not assume a valid one.
    pub(crate) visible_value: bool,
    math_span: Option<Span>,
    /// The verdict of failure messages when the validation's own would
    /// show a generated callback: packed sets it.
    pub(crate) verdict: Option<String>,
    /// Why the validation has no `Within` form when the validation's own
    /// reason would name a generated callback: packed sets it.
    pub(crate) opaque: Option<crate::zz_domain_within::Opaque>,
    /// `#[typekin::version]`'s own settings; `None` for every other entry
    /// point.
    pub(crate) version: Option<VersionCfg>,
}

impl Cfg {
    pub(crate) fn requires_non_zero_storage(&self) -> bool {
        return match self.non_zero {
            NonZeroPolicy::Infer => self.validation.domain_excludes_zero(),
            NonZeroPolicy::Require => true,
            NonZeroPolicy::Suppress => false,
        };
    }

    pub(crate) fn requires_wrapping_storage(&self) -> bool {
        return self.wrapping_storage;
    }

    pub(crate) fn facets_present(&self) -> bool {
        return self.facets_present;
    }

    /// The verdict of failure messages: the override, else validation's.
    pub(crate) fn verdict(&self) -> Option<String> {
        return self.verdict.clone().or_else(|| self.validation.verdict());
    }

    /// The failure messages of `ty`, whose raw type is `raw`.
    pub(crate) fn messages(
        &self,
        ty: &Ident,
        raw: Num,
    ) -> zz::Messages {
        let syntax = zz::Messages::raw_syntax(raw);
        let messages =
            zz::Messages::new(ty, self.verdict(), syntax, &self.wide.wording);
        return match &self.version {
            Some(version) => messages.with_supported(version.supported_text()),
            None => messages,
        };
    }

    /// The runtime this wrapper implements (`with = rt`, ADR 0051).
    pub(crate) fn rt(&self) -> Option<Rt> {
        return self
            .flags
            .has(IntegralFlag::Rt)
            .then(|| Rt::new(self.wide.rt_path.as_ref()));
    }

    /// An integral another family embeds (a bitflag's value type, a packed
    /// record) takes the outer `rt` and `rt_path`. The outer `konst`
    /// reaches every integral group (`WrapperWide::embed`), so a group the
    /// runtime provides follows `konst_rt` instead, unless the outer
    /// `explicit` settings say otherwise, which is an error.
    pub(crate) fn embed_rt(
        &mut self,
        rt: bool,
        rt_path: Option<Path>,
        explicit: &KonstFlags,
    ) -> syn::Result<()> {
        self.wide.rt_path = rt_path;
        if rt {
            self.flags.set(IntegralFlag::Rt, true);
            let konst_rt = self.konst_for(&[Konsts::Rt]);
            check_runtime_konsts(explicit, konst_rt)?;
            for konst in RUNTIME_KONSTS {
                self.wide.konsts.insert(*konst, konst_rt, Span::call_site());
            }
        }
        return self.check_rt();
    }

    /// `rt_path` only says where `with = rt` finds the runtime; under `rt`,
    /// a group the runtime provides is as `const` as its impls (`konst_rt`),
    /// so its own `konst_*` may not say otherwise.
    fn check_rt(&self) -> syn::Result<()> {
        if let Some(path) = &self.wide.rt_path
            && !self.flags.has(IntegralFlag::Rt)
        {
            return path.fail("`rt_path` needs `with = rt`");
        }
        if !self.flags.has(IntegralFlag::Rt) {
            return Ok(());
        }
        check_runtime_konsts(&self.wide.konsts, self.konst_for(&[Konsts::Rt]))?;
        for (form, function, span) in self.removals.iter() {
            let holder = Table::ALL.iter().find_map(|table| {
                let row = table.rows().iter().find(|it| it.name == function)?;
                return self
                    .rt_forwards(*table)
                    .then(|| RowTrait::of(*table, row))
                    .flatten();
            });
            if let Some(holder) = holder.map(|it| &it.wrapper) {
                return span.fail(format!(
                    "under `rt`, `{}{}` is a method of the runtime's `{}`, \
                    which `without` cannot remove",
                    form.prefix(),
                    function.name(),
                    holder.name,
                ));
            }
        }
        return Ok(());
    }

    /// Whether `rt` moves the forwards of `table` into the runtime's
    /// traits: those of its flag (`core_int`, `core_ascii`, `core_float`,
    /// `float_math`), where the traits' default bodies are the inline ones
    /// (`enforcement = invariant`, `panic_at = anything`). Elsewhere they
    /// stay inline.
    pub(crate) fn rt_forwards(
        &self,
        table: Table,
    ) -> bool {
        let flag = match table {
            Table::CoreInt => IntegralFlag::CoreInt,
            Table::CoreAscii => IntegralFlag::CoreAscii,
            Table::CoreFloat => IntegralFlag::CoreFloat,
            Table::FloatMath => IntegralFlag::FloatMath,
        };
        return self.rt_inline_bodies() && self.flags.has(flag);
    }

    /// Whether `rt` moves the `try_into_*` conversions into the runtime's
    /// `TryIntoPrim`: a type with both of their flags. They never panic, so
    /// no setting changes their bodies.
    pub(crate) fn rt_conversions(&self) -> bool {
        return self.flags.has(IntegralFlag::Rt)
            && self.flags.has(IntegralFlag::FnConvTryIntoLossless)
            && self.flags.has(IntegralFlag::FnConvTryIntoLossy);
    }

    /// Whether `rt` moves `next`, `saturating_next`, and `checked_next`
    /// into the runtime's `Counter`: all three, where its default bodies
    /// are the inline ones.
    pub(crate) fn rt_counter(&self) -> bool {
        return self.rt_inline_bodies()
            && self.flags.has(IntegralFlag::FnNext)
            && self.flags.has(IntegralFlag::FnSaturatingNext)
            && self.flags.has(IntegralFlag::FnCheckedNext);
    }

    /// `rt` where the generated bodies are the runtime's default methods:
    /// `enforcement = invariant` (`lax` and `strict` check otherwise) and
    /// `panic_at = anything` (below it, failures are results).
    fn rt_inline_bodies(&self) -> bool {
        return self.flags.has(IntegralFlag::Rt)
            && self.wide.enforcement() == Enforcement::Invariant
            && !self.wide.panic_at.fallible();
    }

    /// Whether same-type `==` is a derived `PartialEq`, so that constants
    /// of the type match as patterns; the wrapper is then not its own
    /// `Rel` friend, whose impls would overlap the derive. Not where
    /// typekin cannot derive it: on a generic wrapper the derive would bound
    /// the parameters, the user declares the item, a const `==` meets
    /// `Wrapping` storage, whose `PartialEq` is not const, or the field is a
    /// pattern type, which has no `PartialEq`. Those compare with
    /// themselves as a `Rel` friend.
    pub(crate) fn structural_eq(
        &self,
        generic: bool,
    ) -> bool {
        let konst_eq = self.konst_for(&[
            Konsts::PartialEq,
            Konsts::Comparison,
        ]);
        return self.flags.has(IntegralFlag::PartialEq)
            && !generic
            && !self.user_declared
            && !(konst_eq && self.wrapping_storage)
            && !self.flags.has(IntegralFlag::PatternStorage);
    }

    /// Whether typekin derives `Copy` and `Clone` on the item rather than
    /// writing them: not on a generic wrapper, where a derive would bound
    /// the parameters, nor on pattern storage, whose derived `Clone` would
    /// call the pattern type's `Clone`, which rustc 1.102 cannot
    /// instantiate (an internal compiler error).
    pub(crate) fn derives_copy_clone(
        &self,
        generic: bool,
    ) -> bool {
        return !generic && !self.flags.has(IntegralFlag::PatternStorage);
    }

    /// `#[derive(PartialEq)]` (`derive_const` where `==` is const) when
    /// same-type `==` is structural.
    pub(crate) fn derive_partial_eq(
        &self,
        generic: bool,
    ) -> Option<TokenStream> {
        if !self.structural_eq(generic) {
            return None;
        }
        let is_konst = self.konst_for(&[
            Konsts::PartialEq,
            Konsts::Comparison,
        ]);
        return Some(Konst::derive_when(
            is_konst,
            quote! { ::core::cmp::PartialEq },
        ));
    }

    fn validate_facet(it: &FacetCfg) -> syn::Result<()> {
        for profile in it.profile.iter() {
            Self::validate_facet_settings(profile.settings())?;
        }

        return Self::validate_facet_friends(&it.friends);
    }

    /// A facet level's settings: konst flags, removals, then the flags in
    /// name order.
    fn validate_facet_settings(
        settings: &FlagSettings<IntegralFlag>
    ) -> syn::Result<()> {
        if let Some(span) = settings.konsts().first_span() {
            return span.fail(
                "constness is wrapper-wide and cannot be configured inside a facet",
            );
        }
        if let Some(span) = settings.removals().first_span() {
            return span.fail(
                "function removals are wrapper-wide and cannot be \
                configured inside a facet",
            );
        }

        for (flag, _, span) in settings.flags_by_name() {
            if flag == IntegralFlag::NonZero {
                return span.fail(
                    "`non_zero` is wrapper-wide and cannot be configured inside a facet",
                );
            }

            if !IntegralFlag::FACET_OPERANDS.contains(&flag)
                && !IntegralFlag::FACET_ASSIGNMENTS.contains(&flag)
            {
                return span.fail(
                    "attribute is wrapper-wide or has no operand \
                    slot and cannot be configured inside a facet",
                );
            }
        }

        return Ok(());
    }

    /// Facet friends open operand slots only.
    fn validate_facet_friends(friends: &BTreeSet<Friend>) -> syn::Result<()> {
        for friend in friends {
            for capability in &friend.capabilities {
                if !FACET_OPERATORS
                    .iter()
                    .any(|(slot, _)| Capability::of(capability) == Some(*slot))
                {
                    return capability.fail(
                        "facet friends only support `Math` and `Bit` capabilities",
                    );
                }
            }
        }

        return Ok(());
    }

    pub(crate) fn resolved_facet_flags(
        baseline: &IntegralFlags,
        facet: &FacetCfg,
    ) -> IntegralFlags {
        let mut flags = *baseline;
        for profile in facet.profile.iter() {
            profile.apply(&mut flags);
            profile.settings().apply(&mut flags);
        }
        return flags;
    }

    /// One slot per operator of `kind` that `level` has on, for the
    /// right-hand type `ty` (`None`: the wrapper itself). An explicit facet
    /// rejects a claimed slot; the default facet keeps it.
    fn claim_slots(
        claims: &mut BTreeMap<Op, Vec<Claim>>,
        level: &Level,
        kind: OpKind,
        ty: Option<&Path>,
        conversion: Option<&Path>,
        span: Span,
    ) -> syn::Result<()> {
        let identity = ty.map_or_else(
            || "Self".to_string(),
            |ty| ty.to_token_stream().to_string(),
        );

        for operator in OPS.iter().filter(|it| it.kind == kind) {
            let rhs = RhsKind::Facet {
                ty: ty.cloned(),
                conversion: conversion.cloned(),
            };
            let Some(slot) = level.slot(operator, rhs)
            else {
                continue;
            };
            let row = claims.entry(operator.op).or_default();
            let previous = row.iter().find(|it| it.identity == identity);
            match (previous, level.owner) {
                (Some(previous), Owner::Facet(_)) => {
                    return span.fail_combi(
                        "duplicate explicit facet slot",
                        previous.span,
                        "the slot was first claimed here",
                    );
                }
                (Some(_), Owner::Root | Owner::Default) => {}
                (None, owner) => row.push(Claim {
                    slot,
                    identity: identity.clone(),
                    owner,
                    span,
                }),
            }
        }

        return Ok(());
    }

    /// A facet level's slots: each friend's capabilities in
    /// `FACET_OPERATORS` order, then `self_math` and `self_bit` at their
    /// spans.
    fn claim_level_slots(
        claims: &mut BTreeMap<Op, Vec<Claim>>,
        level: &Level,
        friends: &BTreeSet<Friend>,
        self_math: Option<Span>,
        self_bit: Option<Span>,
    ) -> syn::Result<()> {
        for friend in friends {
            let span = friend.ty.path().span();
            for (capability, kind) in FACET_OPERATORS {
                if friend.has(capability) {
                    Self::claim_slots(
                        claims,
                        level,
                        kind,
                        Some(friend.ty.path()),
                        friend.conv.as_ref(),
                        span,
                    )?;
                }
            }
        }

        // `FACET_OPERATORS` lists `Math` first.
        let self_slots = [
            self_math,
            self_bit,
        ];
        for ((_, kind), span) in FACET_OPERATORS.into_iter().zip(self_slots) {
            if let Some(span) = span {
                Self::claim_slots(claims, level, kind, None, None, span)?;
            }
        }

        return Ok(());
    }

    /// The facets' rows of the slot table: each explicit facet's slots in
    /// declaration order, then, as the default facet, the root's for what
    /// no facet claimed. In a row the same type comes first; the friends
    /// follow as claimed, in the order a level's friend set keeps them. A
    /// wrapper without facets has no such row: its rows come from the root
    /// once its flags are final (`settle_slots`).
    fn resolve_facets(&mut self) -> syn::Result<()> {
        self.slots = Slots::new(self.facets_present());
        if !self.slots.by_facets() {
            return Ok(());
        }

        let mut claims = BTreeMap::new();
        for (index, facet) in self.facets.iter().enumerate() {
            Self::validate_facet(facet)?;

            let level = Level {
                flags: Self::resolved_facet_flags(&self.flags, facet),
                arithmetic: facet
                    .profile
                    .arithmetic_or(self.profile.arithmetic()),
                produce: facet.ty_out.as_ref().unwrap_or(&self.ty_out),
                owner: Owner::Facet(index),
            };
            if level.arithmetic == Arithmetic::Saturating
                && let Some((flag, span)) =
                    IntegralFlag::UNSATURATED.iter().find_map(|&flag| {
                        return match facet.explicit_flag(flag) {
                            Some((true, span)) => Some((flag, span)),
                            _ => None,
                        };
                    })
            {
                return span.fail(unsaturated(flag));
            }
            let self_slot = |flag| {
                return match facet.explicit_flag(flag) {
                    Some((true, span)) => Some(span),
                    _ => None,
                };
            };
            Self::claim_level_slots(
                &mut claims,
                &level,
                &facet.friends,
                self_slot(IntegralFlag::SelfMath),
                self_slot(IntegralFlag::SelfBit),
            )?;
            Self::check_facet_assignments(
                &claims,
                &level,
                self.wide.panic_at,
                |flag| facet.explicit_flag(flag),
            )?;
        }

        let level = Level {
            flags: self.flags,
            arithmetic: self.profile.arithmetic(),
            produce: &self.ty_out,
            owner: Owner::Default,
        };
        let self_slot = |flag| self.flags.has(flag).then(Span::call_site);
        Self::claim_level_slots(
            &mut claims,
            &level,
            &self.friends,
            self_slot(IntegralFlag::SelfMath),
            self_slot(IntegralFlag::SelfBit),
        )?;
        Self::check_facet_assignments(
            &claims,
            &level,
            self.wide.panic_at,
            |flag| self.explicit_flag(flag),
        )?;

        for (op, mut row) in claims {
            row.sort_by_key(|claim| {
                return !matches!(
                    claim.slot.rhs,
                    RhsKind::Facet { ty: None, .. }
                );
            });
            let row = row.into_iter().map(|claim| claim.slot).collect();
            self.slots.set(op, row);
        }
        return self.check_facet_assignment_konst();
    }

    /// The root's rows of the slot table, built once its flags are final:
    /// every operator's in a wrapper without facets, else only those that
    /// facets do not dispatch (shifts and unary operators). A row is the
    /// same type (`self_math`, `self_bit`) and then the capability's
    /// friends, or a shift's amount. A `generic` wrapper has no same-type
    /// slot: a separate `Self` impl would overlap its friend impl, so it is
    /// its own `Math` or `Bit` friend instead.
    fn settle_slots(
        &mut self,
        generic: bool,
    ) {
        let level = Level {
            flags: self.flags,
            arithmetic: self.profile.arithmetic(),
            produce: &self.ty_out,
            owner: Owner::Root,
        };
        let same = |flag| {
            return (self.flags.has(flag) && !generic).then_some(RhsKind::Same);
        };
        for operator in OPS {
            if operator.kind.has_operand() && self.slots.by_facets() {
                continue;
            }
            let rhs = match operator.kind {
                OpKind::Arith => [
                    same(IntegralFlag::SelfMath),
                    Some(RhsKind::Friend(Capability::Math)),
                ],
                OpKind::Bitwise => [
                    same(IntegralFlag::SelfBit),
                    Some(RhsKind::Friend(Capability::Bit)),
                ],
                OpKind::Shift => [
                    None,
                    Some(RhsKind::Amount),
                ],
                OpKind::Unary => [
                    None,
                    Some(RhsKind::Unary),
                ],
            };
            let row = rhs
                .into_iter()
                .flatten()
                .filter_map(|rhs| level.slot(operator, rhs))
                .collect();
            self.slots.set(operator.op, row);
        }
    }

    /// Each assignment flag a facet level explicitly enables assigns through
    /// that level's slots of its operator, which must output `Self`, and
    /// only where a failure may panic: an assignment's output is fixed.
    fn check_facet_assignments(
        claims: &BTreeMap<Op, Vec<Claim>>,
        level: &Level,
        panic_at: PanicAt,
        explicit: impl Fn(IntegralFlag) -> Option<(bool, Span)>,
    ) -> syn::Result<()> {
        for operator in OPS.iter().filter(|it| it.kind.has_operand()) {
            let flags = IntegralFlag::of_op(operator.op);
            let Some(flag) = flags.assign
            else {
                continue;
            };
            let Some((true, span)) = explicit(flag)
            else {
                continue;
            };
            if translate(true, panic_at, true).is_none() {
                return span.fail(format!(
                    "{} cannot report failure; panic_at = {} removes \
                    assignment operators",
                    flag.name(),
                    panic_at.name(),
                ));
            }
            if !level.produce.is_self() {
                return span
                    .fail("produce cannot generate assignment operators");
            }
            let owned = claims.get(&operator.op).is_some_and(|row| {
                return row.iter().any(|claim| claim.owner == level.owner);
            });
            if !owned {
                let math = flags.math.name();
                return span.fail(format!(
                    "`{}` needs a `{math}` slot to assign through",
                    flag.name(),
                ));
            }
        }
        return Ok(());
    }

    /// A facet assignment forwards to its operator's dispatch, so it can be
    /// const only when that dispatch is. Only explicit `konst_*` settings
    /// can split them; the first one deciding the assignment is reported.
    fn check_facet_assignment_konst(&self) -> syn::Result<()> {
        for operator in OPS {
            if !self.slots.of(operator.op).iter().any(|slot| slot.assign) {
                continue;
            }
            let assign = operator.assign_konsts();
            if !self.konst_for(&assign) || self.konst_for(&operator.konsts()) {
                continue;
            }
            let span = assign
                .iter()
                .find_map(|flag| self.wide.konsts.get(*flag))
                .map_or_else(Span::call_site, |(_, span)| span);
            return span.fail(
                "a facet assignment forwards to its operator and can be \
                const only when the operator is",
            );
        }
        return Ok(());
    }

    pub(crate) fn explicit_flag(
        &self,
        flag: IntegralFlag,
    ) -> Option<(bool, Span)> {
        return self
            .root
            .flag(flag)
            .or_else(|| self.profile.explicit_flag(flag));
    }

    /// The span of an explicit setting of `flag`, else the call site.
    pub(crate) fn explicit_span(
        &self,
        flag: IntegralFlag,
    ) -> Span {
        return self
            .explicit_flag(flag)
            .map_or_else(Span::call_site, |(_, span)| span);
    }

    /// The first of `flags` explicitly turned on.
    fn first_explicit_on(
        &self,
        flags: &[IntegralFlag],
    ) -> Option<(IntegralFlag, Span)> {
        return flags.iter().find_map(|&flag| {
            return match self.explicit_flag(flag) {
                Some((true, span)) => Some((flag, span)),
                _ => None,
            };
        });
    }

    /// Turns `flags` off; an explicit request for one fails with `message`.
    pub(crate) fn deny_flags(
        &mut self,
        flags: &[IntegralFlag],
        message: impl Fn(IntegralFlag) -> String,
    ) -> syn::Result<()> {
        if let Some((flag, span)) = self.first_explicit_on(flags) {
            return span.fail(message(flag));
        }
        self.flags.clear(flags);
        return Ok(());
    }

    /// Kind-dependent configuration that does not depend on flag resolution.
    fn check_kind_settings(&self) -> syn::Result<()> {
        match self.kind {
            Kind::Int => {
                if let Some(span) = self.math_span {
                    return span.fail(
                        "math selects the float math provider; integer domain \
                        functions are always available",
                    );
                }
                if let Some((flag, span)) =
                    self.first_explicit_on(IntegralFlag::FLOAT_ONLY_FLAGS)
                {
                    let name = flag.name();
                    return span.fail(format!("{name} requires a float type"));
                }
            }
            Kind::Float => {
                if let Some((_, span)) = self.wide.unsafe_code {
                    return span.fail(
                        "float types generate no `unsafe` code; remove \
                        `unsafe_code`",
                    );
                }
                if let Some(refine) = &self.validation.refine {
                    return refine.span.fail(
                        "`refine` requires an integer type; narrow the float \
                        `domain` itself",
                    );
                }
                if !self.profile.iter().all(Profile::accepts_float)
                    || !self.facets.iter().all(|facet| {
                        return facet
                            .profile
                            .iter()
                            .all(Profile::accepts_float);
                    })
                {
                    return Span::call_site().fail(
                        "float types support only the int and point profiles",
                    );
                }
                if let Some((true, span)) =
                    self.explicit_flag(IntegralFlag::NonZero)
                {
                    return span.fail(
                        "non_zero requires an integer type; exclude zero with \
                        domain = !{0.0}",
                    );
                }
                if let Some((flag, span)) =
                    self.first_explicit_on(IntegralFlag::INT_ONLY_FLAGS)
                {
                    let name = flag.name();
                    return span
                        .fail(format!("{name} requires an integer type"));
                }
                for facet in &self.facets {
                    FLOAT.reject(&facet.friends)?;
                }
            }
        }
        return Ok(());
    }

    /// Float kind defaults, applied after the struct defaults and before
    /// profiles. Totality flags start on and are settled after the user's
    /// flags (`apply_float_totality`).
    fn apply_float_defaults(&mut self) {
        self.flags.clear(IntegralFlag::INT_ONLY_FLAGS);
        for &flag in IntegralFlag::FLOAT_DEFAULT_ON {
            self.flags.set(flag, true);
        }
        self.flags
            .set(IntegralFlag::FloatMath, self.math != MathProvider::Core);
    }

    /// `Eq`, `Ord`, `Hash`, and `_cmp` need a domain that rejects NaN. They
    /// default off otherwise, and asking for them is an error.
    fn apply_float_totality(&mut self) -> syn::Result<()> {
        if !self.validation.admits_nan() {
            return Ok(());
        }
        let hint = match self.validation.domain.as_ref() {
            Some(_) => "it admits NaN; write (domain) & !is_nan",
            None => "add a domain that rejects NaN, such as !is_nan",
        };
        return self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!("{name} requires a NaN-free float type; {hint}");
        });
    }

    /// Settles what depends on the declaration: resolves the domain for
    /// the value type, checks that a primitive `produce` names it, then
    /// `Neg`'s, `core_ascii`'s, `proven`'s, and
    /// `AsRef`'s defaults, the root's slots (`generic`: the wrapper has
    /// generic parameters), and the `Default` typekin generates.
    pub(crate) fn settle(
        &mut self,
        raw: Num,
        generic: bool,
    ) -> syn::Result<()> {
        self.validation.resolve(raw, self.math)?;
        self.ty_out.check_raw(raw)?;
        for facet in &self.facets {
            if let Some(produce) = &facet.ty_out {
                produce.check_raw(raw)?;
            }
        }
        self.settle_neg(raw)?;
        self.settle_ascii(raw)?;
        self.settle_proven(raw)?;
        self.settle_as_ref(raw)?;
        self.settle_slots(generic);
        self.settle_default()?;
        let rejects =
            self.validation.has_validation() || self.wide.panic_at.fallible();
        zz::reject_needless_error(
            &self.wide.error,
            rejects,
            "a `domain`, a `valid` callback, or `panic_at` below `anything`",
        )?;
        return Ok(());
    }

    /// A version's `supported` and `current`, settled for the value type
    /// `raw` of the field typed `field` (ADR 0050): an unsigned integer.
    pub(crate) fn settle_version(
        &mut self,
        raw: Num,
        field: &syn::Type,
    ) -> syn::Result<()> {
        let Some(version) = &mut self.version
        else {
            return Ok(());
        };
        return match raw {
            Num::Int(raw) if !raw.is_signed() => version.settle(raw),
            _ => field.fail(
                "a version is an unsigned integer: u8, u16, u32, u64, u128, \
                or usize",
            ),
        };
    }

    /// What a version rules out once its flags are layered (ADR 0050):
    /// it needs `supported` and `current`, and it has no arithmetic, no
    /// steps, no `non_zero` validation, and no friend that computes.
    fn check_version(&mut self) -> syn::Result<()> {
        let Some(version) = &self.version
        else {
            return Ok(());
        };
        version.check_complete()?;
        self.deny_flags(IntegralFlag::ARITHMETIC, |flag| {
            return format!(
                "a version has no arithmetic; remove `with = {}`",
                flag.name()
            );
        })?;
        self.deny_flags(IntegralFlag::COUNTER, |flag| {
            return format!(
                "a version does not step; remove `with = {}`",
                flag.name()
            );
        })?;
        self.deny_flags(&[IntegralFlag::NonZero], |_| {
            return "a version accepts every raw value; `non_zero` would \
                reject 0"
                .to_string();
        })?;
        for friend in &self.friends {
            for capability in [
                Capability::Math,
                Capability::Bit,
            ] {
                if let Some(written) = friend.capability(capability) {
                    return written.fail(format!(
                        "a version has no arithmetic; give the friend `Make` \
                        or `Rel` instead of `{}`",
                        capability.name()
                    ));
                }
            }
        }
        return Ok(());
    }

    /// The `Default` typekin generates, decided once the domain is resolved.
    /// A consumed `#[derive(Default)]` builds the primitive's zero without a
    /// runtime check, so validation must admit it: a domain holding zero at
    /// every pointer width, and no callbacks. `with = default_or_panic`
    /// validates zero at runtime instead, which only callbacks need.
    fn settle_default(&self) -> syn::Result<()> {
        let zero = match self.kind {
            Kind::Int => "0",
            Kind::Float => "0.0",
        };
        let admitted = self.validation.domain_admits_zero();
        let callbacks = !self.validation.callbacks.is_empty();
        if self.flags.has(IntegralFlag::DefaultOrPanic) {
            let span = self.explicit_span(IntegralFlag::DefaultOrPanic);
            if let Some(derive) = &self.derived_default {
                return derive.fail(
                    "`with = default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            if !admitted {
                return span.fail(format!(
                    "`default_or_panic` would always panic: the domain does \
                    not admit {zero}"
                ));
            }
            if !callbacks {
                return span.fail(format!(
                    "`default_or_panic` is for `valid` callbacks; the domain \
                    admits {zero}, so use `#[derive(Default)]`"
                ));
            }
            return Ok(());
        }
        let Some(derive) = &self.derived_default
        else {
            return Ok(());
        };
        if !admitted {
            return derive.fail(format!(
                "`Default` builds {zero}, which the domain does not admit; \
                admit {zero} or remove `Default`"
            ));
        }
        if callbacks {
            return derive.fail(format!(
                "`Default` cannot be derived with a `valid` callback; use \
                `with = default_or_panic` for a `Default` that panics when \
                validation rejects {zero}, or implement `Default` by hand"
            ));
        }
        return Ok(());
    }

    /// `NonZero` storage lends `&raw` only by a pointer cast (ADR 0039,
    /// U7), so under `unsafe_code = deny` `AsRef` defaults off there, and
    /// asking for it is an error.
    fn settle_as_ref(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if !self.requires_non_zero_storage() || self.generates_unsafe(raw) {
            return Ok(());
        }
        return self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            return format!(
                "{name} cannot borrow the raw value of NonZero storage under \
                `unsafe_code = deny`; use `unsafe_code = allow` to borrow it \
                by a pointer cast, or `without = non_zero` to store the \
                primitive"
            );
        });
    }

    /// The hull `lo..=hi` enum storage covers, or `None` for another
    /// storage. Enum storage is the default where the domain's hull is the
    /// same at every pointer width, narrower than the raw type, and holds
    /// at most `ENUM_STORAGE_DEFAULT` values (`with = enum_storage`:
    /// `ENUM_STORAGE_MAX`). It needs the field to itself: a private field,
    /// no `Wrapping` storage, no hand-written field access. `AsRef<raw>`
    /// then defaults off, and asking for it is an error; an explicit
    /// `with = as_ref_` keeps the default storage primitive instead. Under
    /// `unsafe_code = deny` it is off by default: the safe construction's
    /// `match` can compile to a table. So it is under `enforcement = lax`,
    /// whose release builds keep values outside the domain, which the
    /// storage could not hold.
    pub(crate) fn settle_enum_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<(Int, Int)>> {
        let explicit = self.explicit_flag(IntegralFlag::EnumStorage);
        if !self.flags.has(IntegralFlag::EnumStorage) {
            return Ok(None);
        }
        let as_ref = self.explicit_flag(IntegralFlag::AsRef);
        let deny = self.wide.unsafe_code() == UnsafeCode::Deny;
        let lax = self.wide.enforcement() == Enforcement::Lax;
        if explicit.is_none() && (deny || lax || as_ref.is_some_and(|it| it.0))
        {
            return Ok(None);
        }
        let limit = match explicit {
            Some(_) => ENUM_STORAGE_MAX,
            None => ENUM_STORAGE_DEFAULT,
        };
        let hull = match self.enum_hull(raw, private, limit) {
            Ok(hull) => hull,
            Err(reason) => {
                return match explicit {
                    Some((_, span)) => {
                        span.fail(format!("enum storage needs {reason}"))
                    }
                    None => Ok(None),
                };
            }
        };
        self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            return format!(
                "{name} cannot borrow the raw value of enum storage; use \
                `without = enum_storage` to store the primitive"
            );
        })?;
        return Ok(Some(hull));
    }

    /// Whether generated code uses `unsafe` (ADR 0039): integers under
    /// `unsafe_code = allow`.
    pub(crate) fn generates_unsafe(
        &self,
        raw: Num,
    ) -> bool {
        return matches!(raw, Num::Int(_))
            && self.wide.unsafe_code() == UnsafeCode::Allow;
    }

    /// The hull reads may assume (U1): the domain's, where enum storage
    /// could cover it at any size and it is narrower than the raw type.
    pub(crate) fn assumed_hull(
        &self,
        raw: Num,
        private: bool,
    ) -> Option<(Int, Int)> {
        return self.enum_hull(raw, private, u128::MAX).ok();
    }

    /// The narrower primitive `with = narrow_storage` stores the value in:
    /// the narrowest of the raw type's signedness that holds the domain's
    /// hull at every pointer width. It needs what enum storage needs, is an
    /// alternative to it, and turns `AsRef<raw>` off as it does.
    pub(crate) fn settle_narrow_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<N>> {
        let Some((true, span)) =
            self.explicit_flag(IntegralFlag::NarrowStorage)
        else {
            return Ok(None);
        };
        self.sole_storage(IntegralFlag::NarrowStorage, span)?;
        let hull =
            self.enum_hull(raw, private, u128::MAX).or_else(|reason| {
                span.fail(format!("narrow storage needs {reason}"))
            })?;
        let Num::Int(int) = raw
        else {
            unreachable!("a hull is an integer's");
        };
        // Fixed widths only: a pointer-sized field would change size per
        // target.
        let narrow = N::items()
            .filter(|it| !matches!(it, N::USIZ | N::ISIZ))
            .filter(|it| {
                return it.is_signed() == int.is_signed()
                    && Width::ALL.into_iter().all(|width| {
                        let (lo, hi) = it.bounds_for_pointer_width(width);
                        return it.bits_for_pointer_width(width)
                            < int.bits_for_pointer_width(width)
                            && lo <= hull.0
                            && hull.1 <= hi;
                    });
            })
            .min_by_key(|it| it.bits_for_pointer_width(Width::W64));
        let Some(narrow) = narrow
        else {
            return span.fail(
                "narrow storage needs a hull that fits a narrower primitive",
            );
        };
        self.flags.set(IntegralFlag::EnumStorage, false);
        self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            return format!(
                "{name} cannot borrow the raw value of narrow storage; use \
                `without = narrow_storage` to store the primitive"
            );
        })?;
        return Ok(Some(narrow));
    }

    /// Fails at `span`, where `flag` asks for a storage, when another
    /// storage of `STORAGE_FLAGS` is asked for too.
    fn sole_storage(
        &self,
        flag: IntegralFlag,
        span: Span,
    ) -> syn::Result<()> {
        let words = |it: IntegralFlag| it.name().replace('_', " ");
        let other = IntegralFlag::STORAGE_FLAGS.iter().find(|&&it| {
            return it != flag
                && matches!(self.explicit_flag(it), Some((true, _)));
        });
        return match other {
            Some(&other) => span.fail(format!(
                "{} and {} are alternatives; choose one",
                words(flag),
                words(other),
            )),
            None => Ok(()),
        };
    }

    /// The hull `with = pattern_storage` stores the value over, as
    /// `pattern_type!(raw is lo..=hi)` (U6): it needs what enum storage
    /// needs, at any hull size, and `unsafe_code = allow`. It is an
    /// alternative to the other storages, turns default enum storage off
    /// and `AsRef<raw>` off as they do.
    pub(crate) fn settle_pattern_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<(Int, Int)>> {
        let Some((true, span)) =
            self.explicit_flag(IntegralFlag::PatternStorage)
        else {
            return Ok(None);
        };
        self.sole_storage(IntegralFlag::PatternStorage, span)?;
        if !self.generates_unsafe(raw) {
            let lax = match self.wide.enforcement() == Enforcement::Lax {
                true => ", which `enforcement = lax` rules out",
                false => "",
            };
            return span.fail(format!(
                "pattern storage needs `unsafe_code = allow`{lax}"
            ));
        }
        let hull =
            self.enum_hull(raw, private, u128::MAX).or_else(|reason| {
                span.fail(format!("pattern storage needs {reason}"))
            })?;
        self.flags.set(IntegralFlag::EnumStorage, false);
        self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            return format!(
                "{name} cannot borrow the raw value of pattern storage; use \
                `without = pattern_storage` to store the primitive"
            );
        })?;
        return Ok(Some(hull));
    }

    /// How `with = niche_storage` encodes the value at each pointer width
    /// (ADR 0034): in `NonZero`, with an excluded value moved onto 0. It
    /// needs a domain that admits 0 (one that excludes it has `NonZero`
    /// storage already) and excludes a value at every width, and the field
    /// to itself as enum storage does. It is an alternative to the other
    /// storages, turns default enum storage off and `AsRef<raw>` off as
    /// they do.
    pub(crate) fn settle_niche_storage(
        &mut self,
        raw: Num,
        private: bool,
    ) -> syn::Result<Option<[Niche; Width::COUNT]>> {
        let Some((true, span)) = self.explicit_flag(IntegralFlag::NicheStorage)
        else {
            return Ok(None);
        };
        self.sole_storage(IntegralFlag::NicheStorage, span)?;
        if self.requires_non_zero_storage() {
            return span.fail(
                "niche storage needs a domain that admits 0; this one \
                excludes 0, so `NonZero` storage already gives `Option` its \
                niche; remove `niche_storage`",
            );
        }
        let codes = self.niche_codes(raw, private).or_else(|reason| {
            span.fail(format!("niche storage needs {reason}"))
        })?;
        self.flags.set(IntegralFlag::EnumStorage, false);
        self.deny_flags(&[IntegralFlag::AsRef], |flag| {
            let name = flag.name();
            return format!(
                "{name} cannot borrow the raw value of niche storage; use \
                `without = niche_storage` to store the primitive"
            );
        })?;
        return Ok(Some(codes));
    }

    /// Niche storage's encoding at every pointer width, or what it lacks.
    fn niche_codes(
        &self,
        raw: Num,
        private: bool,
    ) -> Result<[Niche; Width::COUNT], String> {
        let Num::Int(int) = raw
        else {
            return Err("an integer type".to_string());
        };
        if !private {
            return Err("a private value field".to_string());
        }
        if self.wrapping_storage {
            return Err("a field outside `Wrapping` storage".to_string());
        }
        if self.get_raw.is_some() || !self.flags.has(IntegralFlag::FnOrPanic) {
            return Err("generated field access only".to_string());
        }
        let excluding = "a domain that excludes a value at every pointer width";
        let domain = self.validation.resolved().ok_or(excluding)?;
        let zero = Int::NonNegative(0);
        if Width::ALL.into_iter().any(|it| !domain.contains(zero, it)) {
            return Err("a domain that admits 0 at every pointer width".into());
        }
        let mut codes = [Niche::Not; Width::COUNT];
        for width in Width::ALL {
            codes[width.index()] = niche_code(domain, int, width)?;
        }
        return Ok(codes);
    }

    /// The hull enum storage would cover, or what it lacks.
    fn enum_hull(
        &self,
        raw: Num,
        private: bool,
        limit: u128,
    ) -> Result<(Int, Int), String> {
        let Num::Int(int) = raw
        else {
            return Err("an integer type".to_string());
        };
        if !private {
            return Err("a private value field".to_string());
        }
        if self.wrapping_storage {
            return Err("the primitive inside `Wrapping` storage".to_string());
        }
        if self.get_raw.is_some() || !self.flags.has(IntegralFlag::FnOrPanic) {
            return Err("generated field access only".to_string());
        }
        let same = "a domain with one hull at every pointer width";
        let domain = self.validation.resolved().ok_or(same)?;
        let hulls = Width::ALL.map(|width| {
            let form = domain.values(width).ok()?;
            let lo = form.pieces.iter().map(|it| it.lo).min()?;
            let hi = form.pieces.iter().map(|it| it.hi).max()?;
            return Some((lo, hi));
        });
        let Some(hull) = hulls[0]
        else {
            return Err(same.to_string());
        };
        if hulls.iter().any(|it| *it != Some(hull)) {
            return Err(same.to_string());
        }
        let full = Width::ALL
            .into_iter()
            .any(|width| int.bounds_for_pointer_width(width) == hull);
        if full {
            return Err("a domain narrower than the raw type".to_string());
        }
        let values = hull_values(hull).filter(|it| *it <= limit);
        if values.is_none() {
            return Err(format!("a hull of at most {limit} values"));
        }
        return Ok(hull);
    }

    /// Closure proofs (`proven`) are on by default for every integer; the
    /// budget (`Maker::proven`) then decides by the domain's interval
    /// count, which `with = proven` (implied by `prove = [..]`) raises.
    fn settle_proven(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if self.wide.panic_at.fallible() {
            let level = self.wide.panic_at.name();
            if let Some(item) = self.prove.first() {
                return item.name.fail(format!(
                    "panic_at = {level} validates every result and takes no \
                    `prove`"
                ));
            }
            return self.deny_flags(&[IntegralFlag::Proven], |_| {
                return format!(
                    "panic_at = {level} validates every result and takes no \
                    closure proofs"
                );
            });
        }
        if !matches!(raw, Num::Int(_)) {
            return Ok(());
        }
        let proven = match self.explicit_flag(IntegralFlag::Proven) {
            Some((false, span)) if !self.prove.is_empty() => {
                return span.fail(
                    "`prove` needs closure proofs; remove `without = proven`",
                );
            }
            Some((value, _)) => value,
            None => true,
        };
        self.flags.set(IntegralFlag::Proven, proven);
        return Ok(());
    }

    /// `Neg` exists for signed integers and floats. Unsigned types drop the
    /// default, and asking for it is an error.
    pub(crate) fn settle_neg(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if !matches!(raw, Num::Int(it) if !it.is_signed()) {
            return Ok(());
        }
        return self.deny_flags(IntegralFlag::NEG, |flag| {
            let name = flag.name();
            return format!("{name} requires a signed integer or float type");
        });
    }

    /// The ASCII forwards exist for `u8` only: asking for them on another
    /// type is an error.
    fn settle_ascii(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if raw == Num::Int(N::U008) {
            return Ok(());
        }
        return self.deny_flags(&[IntegralFlag::CoreAscii], |flag| {
            let name = flag.name();
            return format!("{name} requires a u8 type");
        });
    }

    /// A visible value field lets code outside the type store NaN, which
    /// would break `Eq`, `Ord`, and `Hash`; they default off, and asking for
    /// them is an error.
    pub(crate) fn require_private_totality(&mut self) -> syn::Result<()> {
        return self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!(
                "{name} on a float type requires a private value field"
            );
        });
    }

    pub(crate) fn resolve(&mut self) -> syn::Result<()> {
        self.wide.validate()?;
        self.check_kind_settings()?;
        self.resolve_non_zero();
        self.resolve_layers();
        self.settle_flags()?;
        self.check_rt()?;
        self.check_version()?;
        self.resolve_facet_layer()?;
        return Ok(());
    }

    /// The `non_zero` storage policy, which validation also needs.
    fn resolve_non_zero(&mut self) {
        self.non_zero = match self.explicit_flag(IntegralFlag::NonZero) {
            Some((true, _)) => NonZeroPolicy::Require,
            Some((false, _)) => NonZeroPolicy::Suppress,
            None => NonZeroPolicy::Infer,
        };
        self.validation
            .require_non_zero(self.non_zero == NonZeroPolicy::Require);
    }

    /// The flag layers in order: defaults, kind defaults, each profile
    /// (preset, then its settings), then the root settings.
    fn resolve_layers(&mut self) {
        self.flags = IntegralFlags::default();
        match self.kind {
            // Signedness is known once the value field is: `settle_neg`.
            Kind::Int => {
                for &flag in IntegralFlag::NEG {
                    self.flags.set(flag, true);
                }
            }
            Kind::Float => self.apply_float_defaults(),
        }
        self.wide.konsts = KonstFlags::default();
        self.removals = Removals::default();
        for profile in self.profile.iter() {
            profile.apply(&mut self.flags);
            profile.settings().layer(
                &mut self.flags,
                &mut self.wide.konsts,
                &mut self.removals,
            );
        }
        self.root.layer(
            &mut self.flags,
            &mut self.wide.konsts,
            &mut self.removals,
        );
    }

    /// What the layered flags rule out: float totality, linear ordering on
    /// circular profiles, `range`, and assignment under `produce`.
    fn settle_flags(&mut self) -> syn::Result<()> {
        if self.kind == Kind::Float {
            self.apply_float_totality()?;
        }

        if self.profile.is_circular() {
            self.deny_flags(IntegralFlag::ORDERING, |_| {
                return "circular profiles do not support linear ordering"
                    .to_string();
            })?;
            self.deny_flags(IntegralFlag::COUNTER, |flag| {
                return format!(
                    "{} steps through a linear order, which circular \
                    profiles lack",
                    flag.name(),
                );
            })?;
            self.deny_flags(IntegralFlag::CLAMPED, |flag| {
                return format!(
                    "{} clamps into a linear order, which circular profiles \
                    lack",
                    flag.name(),
                );
            })?;
        }

        if self.profile.arithmetic() == Arithmetic::Saturating {
            self.deny_flags(IntegralFlag::UNSATURATED, unsaturated)?;
        }

        if self.flags.has(IntegralFlag::Range) {
            let span = self.explicit_span(IntegralFlag::Range);
            if self.validation.has_validation() {
                return span
                    .fail("range requires an unvalidated integral type");
            }
            if self.profile.is_circular() {
                return span
                    .fail("range is incompatible with circular profiles");
            }
            let reports_overflow = match self.profile.arithmetic() {
                Arithmetic::Checked => self.wide.panic_at.fallible(),
                Arithmetic::Primitive => self.wide.panic_at.checks_overflow(),
                Arithmetic::PrimitiveWrapping
                | Arithmetic::WrapperWrapping
                | Arithmetic::Saturating => false,
            };
            if reports_overflow {
                return span.fail(format!(
                    "range cannot report failure; panic_at = {} reports \
                    overflow, which `Step::forward` cannot return",
                    self.wide.panic_at.name(),
                ));
            }
        }

        if !self.ty_out.is_self() {
            self.deny_flags(IntegralFlag::ASSIGN_FLAGS, |_| {
                return "produce cannot generate assignment operators"
                    .to_string();
            })?;
        }

        // A form whose output is fixed cannot report a failure.
        if translate(true, self.wide.panic_at, true).is_none() {
            self.settle_panic_at()?;
        }

        return Ok(());
    }

    /// What `panic_at` below `anything` rules out: assignment operators,
    /// which cannot report failure, and the panicking `default_or_panic`.
    fn settle_panic_at(&mut self) -> syn::Result<()> {
        let level = self.wide.panic_at.name();
        self.deny_flags(&[IntegralFlag::FloatMath], |flag| {
            return format!(
                "{} returns `Self` from results it would have to panic on; \
                panic_at = {level} leaves it out",
                flag.name(),
            );
        })?;
        self.deny_flags(&[IntegralFlag::DefaultOrPanic], |flag| {
            return format!(
                "{} panics when validation rejects the default, which \
                panic_at = {level} rules out",
                flag.name(),
            );
        })?;
        return self.deny_flags(IntegralFlag::ASSIGN_FLAGS, |flag| {
            return format!(
                "{} cannot report failure; panic_at = {level} removes \
                assignment operators",
                flag.name(),
            );
        });
    }

    /// The facets' slots, then the storage the profiles require.
    fn resolve_facet_layer(&mut self) -> syn::Result<()> {
        self.resolve_facets()?;
        if self.validation.has_validation() {
            self.flags.set(IntegralFlag::AutoOfRaw, false);
        }
        self.wrapping_storage = self.profile.requires_wrapping_storage()
            || self.facets.iter().any(FacetCfg::requires_wrapping_storage);
        return Ok(());
    }

    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self
            .wide
            .konsts
            .konst_for(flags, || self.wide.konst.enables(flags));
    }

    pub(crate) fn konst_friendship(&self) -> bool {
        if self.konst_for(&[Konsts::Friendship]) {
            return true;
        }

        return KonstFamily::Integral
            .konsts()
            .filter(|flag| *flag != Konsts::Friendship && !flag.is_stable())
            .any(|flag| self.konst_for(&[flag]));
    }

    /// Whether the private helpers that run validation (`_or_panic` and the
    /// arithmetic and bitwise helpers) are `const fn`.
    ///
    /// Constness follows the configuration only, never what validation
    /// calls (ADR 0015): the helpers are const when a const item consumes them.
    /// Every consumer (operators, assignments, `Step`, `of`/`make`, friend
    /// impls) uses a non-stable konst flag, which is exactly what
    /// `konst_friendship` tests, except `next`, which is const by the
    /// stable `konst_value`. Without validation the helpers only construct
    /// and stay const.
    pub(crate) fn helper_konst(&self) -> bool {
        return !self.validation.has_validation()
            || self.const_validation_required
            || self.konst_friendship()
            || (self.flags.has(IntegralFlag::FnNext)
                && self.konst_for(&[Konsts::Value]));
    }

    /// Whether the literal macro (`zz_lit`) is generated. It evaluates
    /// `try_make` in a `const`, so it needs a const `try_make`; by default it
    /// is generated exactly when there is something to check at compile time.
    pub(crate) fn lit_macro(&self) -> syn::Result<bool> {
        let const_try_make = self.flags.has(IntegralFlag::FnTryMake)
            && (!self.validation.has_validation()
                || self.konst_for(&[Konsts::TryMake]));
        let enabled = match self.explicit_flag(IntegralFlag::LitMacro) {
            Some((true, span)) if !const_try_make => {
                return span.fail(
                    "`lit_macro` needs a const `try_make`; remove \
                    `konst = none` or add `without = lit_macro`",
                );
            }
            Some((enabled, _)) => enabled,
            None => const_try_make && self.validation.has_validation(),
        };
        if !enabled {
            if let Some(name) = &self.lit_name {
                return name.fail("`lit_name` needs the literal macro");
            }
            if let Some(path) = &self.lit_path {
                return path.fail("`lit_path` needs the literal macro");
            }
        }
        return Ok(enabled);
    }

    /// The span of an explicit request for the literal macro: `with =
    /// lit_macro`, `lit_name`, or `lit_path`.
    pub(crate) fn lit_requested(&self) -> Option<Span> {
        if let Some((true, span)) = self.explicit_flag(IntegralFlag::LitMacro) {
            return Some(span);
        }
        return self.lit_name.as_ref().map(Ident::span).or_else(|| {
            self.lit_path.as_ref().map(syn::spanned::Spanned::span)
        });
    }

    /// Root friends: `Math` also grants `Make`, and `Bit` for integers;
    /// `Bit` and `Within` also grant `Make`.
    pub(crate) fn parse_friends(
        input: ParseStream,
        kind: Kind,
    ) -> syn::Result<BTreeSet<Friend>> {
        let friends = match kind {
            Kind::Int => INTEGRAL.parse_list(input)?,
            Kind::Float => FLOAT.parse_list(input)?,
        };
        check_via(&friends)?;
        check_within(&friends)?;
        check_typekin(&friends)?;
        return Ok(friends);
    }

    pub(crate) fn add_friend(
        &mut self,
        ty: &Ident,
        capabilities: impl IntoIterator<Item = Ident>,
        conv: Path,
    ) {
        upsert_friend(&mut self.friends, Friend::from(ty), |friend| {
            friend.capabilities.extend(capabilities);
            friend.conv = Some(conv);
        });
    }

    fn parse_attrs(
        &mut self,
        input: ParseStream,
        site: Site,
    ) -> syn::Result<()> {
        let fixed_profile = site == Site::FixedProfile;
        return zz::parse_inner(input, site, |attr, rest| {
            if let Some(version) = &mut self.version
                && version.parse_attr(attr, rest)?
            {
                return Ok(true);
            }
            if self.validation.parse_attr(attr, rest)?
                || self.wide.parse_attr(attr, rest)?
            {
                return Ok(true);
            }

            match attr {
                Key::With => self.root.parse(rest, true, &GRAMMAR)?,
                Key::Without => self.root.parse(rest, false, &GRAMMAR)?,
                Key::Friend => {
                    self.friends = Self::parse_friends(rest, self.kind)?;
                }
                Key::Math => {
                    self.math_span = Some(rest.span());
                    self.math = rest.parse()?;
                }
                Key::Tree => {
                    self.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
                }
                Key::HideIn => self.hide_in = rest.parse()?,
                Key::Facet => {
                    self.facets = zz::one_or_list::<FacetCfg>(rest)?.collect();
                    self.facets_present = true;
                }
                Key::Precedes if fixed_profile => {
                    if !self.profile.single_mut().parse_attr(attr, rest)? {
                        return Ok(false);
                    }
                }
                Key::GetRaw => self.get_raw = Some(rest.parse()?),
                Key::LitName => self.lit_name = Some(rest.parse()?),
                Key::LitPath => self.lit_path = Some(rest.parse()?),
                Key::Prove => {
                    self.prove = zz::one_or_list::<ProveItem>(rest)?.collect();
                }
                Key::Produce => self.ty_out = rest.parse()?,
                Key::Profile => self.profile = rest.parse()?,
                _ => return Ok(false),
            };

            return Ok(true);
        });
    }

    #[cfg(test)]
    pub(crate) fn parse_with_profile(
        input: ParseStream,
        profile: ProfileKind,
    ) -> syn::Result<Self> {
        return Self::parse_kind_with_profile(input, profile, Kind::Int);
    }

    /// `#[typekin::float]` configuration: the kind is fixed before any
    /// attribute is parsed, so friend expansion and flag defaults know it.
    pub(crate) fn parse_float(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self {
            kind: Kind::Float,
            ..Default::default()
        };
        this.parse_attrs(input, Site::Root)?;
        this.resolve()?;
        return Ok(this);
    }

    pub(crate) fn parse_kind_with_profile(
        input: ParseStream,
        profile: ProfileKind,
        kind: Kind,
    ) -> syn::Result<Self> {
        let site = match profile {
            ProfileKind::Version => Site::Version,
            _ => Site::FixedProfile,
        };
        let mut this = Self {
            profile: Profiles::one(Profile::from_name(profile)),
            kind,
            version: (site == Site::Version).then(VersionCfg::default),
            ..Default::default()
        };
        this.parse_attrs(input, site)?;
        this.resolve()?;
        return Ok(this);
    }

    pub(crate) fn parse_with_konst_unresolved(
        input: ParseStream
    ) -> syn::Result<Self> {
        let mut this = Self::without_konst();
        this.parse_attrs(input, Site::Nested)?;
        return Ok(this);
    }

    pub(crate) fn without_konst() -> Self {
        return Self {
            wide: WrapperWide {
                konst: Konst::None,
                ..Default::default()
            },
            ..Default::default()
        };
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        f: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return f
            .debug_struct("IntegralCfg")
            .field("konst", &self.wide.konst)
            .field("get_raw", &self.get_raw.to_token_stream().to_string())
            .field("validation", &self.validation)
            .field("friends", &self.friends)
            .field("non_zero", &self.non_zero)
            .field("ty_out", &!self.ty_out.is_self())
            .field("profile", &self.profile.arithmetic())
            .field("tree", &self.tree.is_some())
            .field("slots", &self.slots)
            .field("flags", &self.flags)
            .finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self::default();
        this.parse_attrs(input, Site::Root)?;
        this.resolve()?;
        return Ok(this);
    }
}

/// Why `saturating` rejects an explicit `flag` of `UNSATURATED`.
fn unsaturated(flag: IntegralFlag) -> String {
    let what = match flag {
        IntegralFlag::MathRem | IntegralFlag::AssignRem => "a remainder",
        _ => "a bit pattern",
    };
    return format!(
        "`saturating` clamps results into the domain, which means nothing \
        for {what}; remove `with = {}`",
        flag.name(),
    );
}

// =============================================================================

impl IntegralFlag {
    pub(crate) const RESTRICTED_MATH_FLAGS: &'static [Self] = &[
        Self::SelfFriendMathOps,
        Self::SelfFriendMathBit,
        Self::SelfFriendRel,
        Self::SelfBit,
        Self::BitAccess,
        Self::CoreInt,
        Self::MathAnd,
        Self::MathDiv,
        Self::MathMul,
        Self::MathNot,
        Self::MathOr,
        Self::MathRem,
        Self::MathShl,
        Self::MathShr,
        Self::MathXor,
        Self::AssignAnd,
        Self::AssignDiv,
        Self::AssignMul,
        Self::AssignOr,
        Self::AssignRem,
        Self::AssignShl,
        Self::AssignShr,
        Self::AssignXor,
    ];

    /// The operators `saturating` has no form of: a clamped remainder or
    /// bit pattern means nothing. Its preset turns them off, and an
    /// explicit request is an error (ADR 0055).
    pub(crate) const UNSATURATED: &'static [Self] = &[
        Self::MathRem,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::MathNot,
        Self::MathShl,
        Self::MathShr,
        Self::AssignRem,
        Self::AssignAnd,
        Self::AssignOr,
        Self::AssignXor,
        Self::AssignShl,
        Self::AssignShr,
    ];

    /// What the `saturating` preset turns off beyond `UNSATURATED`: the
    /// surface `RESTRICTED_MATH_FLAGS` turns off besides operators, as
    /// `sequential` has it.
    pub(crate) const SATURATING_OFF: &'static [Self] = &[
        Self::SelfFriendMathOps,
        Self::SelfFriendMathBit,
        Self::SelfFriendRel,
        Self::SelfBit,
        Self::BitAccess,
        Self::CoreInt,
    ];

    /// The assignment operator flags.
    pub(crate) const ASSIGN_FLAGS: &'static [Self] = &[
        Self::AssignAdd,
        Self::AssignAnd,
        Self::AssignDiv,
        Self::AssignMul,
        Self::AssignOr,
        Self::AssignRem,
        Self::AssignShl,
        Self::AssignShr,
        Self::AssignSub,
        Self::AssignXor,
    ];

    /// Integer-only flags: off for floats, and an error when enabled there.
    pub(crate) const INT_ONLY_FLAGS: &'static [Self] = &[
        Self::BitAccess,
        Self::CoreInt,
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
        Self::EnumStorage,
        Self::NarrowStorage,
        Self::NicheStorage,
        Self::PatternStorage,
        Self::WithinSource,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::MathNot,
        Self::MathShl,
        Self::MathShr,
        Self::AssignAnd,
        Self::AssignOr,
        Self::AssignShl,
        Self::AssignShr,
        Self::AssignXor,
        Self::SelfBit,
        Self::SelfFriendMathBit,
        Self::FriendzoneFriendMathBit,
    ];

    /// The storages that replace the field's type, of which a wrapper takes
    /// one.
    pub(crate) const STORAGE_FLAGS: &'static [Self] = &[
        Self::EnumStorage,
        Self::NarrowStorage,
        Self::NicheStorage,
        Self::PatternStorage,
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

    /// What the `counter` preset turns on: the lowest value and the steps
    /// from it. Circular profiles, which have no linear order, deny them.
    pub(crate) const COUNTER: &'static [Self] = &[
        Self::First,
        Self::FnNext,
        Self::FnSaturatingNext,
        Self::FnCheckedNext,
    ];

    /// What computes a value from others: the operators and their
    /// assignments, same-type and primitive arithmetic, the `core_int`
    /// methods, and `Step`. A version has none of it (ADR 0050).
    pub(crate) const ARITHMETIC: &'static [Self] = &[
        Self::MathAdd,
        Self::MathSub,
        Self::MathMul,
        Self::MathDiv,
        Self::MathRem,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::MathShl,
        Self::MathShr,
        Self::MathNeg,
        Self::MathNot,
        Self::AssignAdd,
        Self::AssignSub,
        Self::AssignMul,
        Self::AssignDiv,
        Self::AssignRem,
        Self::AssignAnd,
        Self::AssignOr,
        Self::AssignXor,
        Self::AssignShl,
        Self::AssignShr,
        Self::SelfMath,
        Self::SelfBit,
        Self::SelfFriendMathOps,
        Self::SelfFriendMathBit,
        Self::CoreInt,
        Self::Range,
    ];

    /// The clamping constructors: on where the domain is one interval at
    /// every pointer width, an error where asked for otherwise.
    pub(crate) const CLAMPED: &'static [Self] = &[
        Self::FnMakeClamped,
        Self::FnFromF64Clamped,
    ];

    /// The arithmetic `RESTRICTED_MATH_FLAGS` leaves on: `+`, `-`, their
    /// assignments, and `Neg`. Counters only step by one; limits and
    /// nominal values are never computed.
    pub(crate) const ADDITIVE_MATH: &'static [Self] = &[
        Self::MathAdd,
        Self::MathSub,
        Self::AssignAdd,
        Self::AssignSub,
        Self::MathNeg,
    ];

    /// The conversions that report failure: `TryInto` and every
    /// `try_into_*`, also those of the lossless targets, which `into_*`
    /// covers.
    pub(crate) const FALLIBLE_CONVERSIONS: &'static [Self] = &[
        Self::TryInto,
        Self::FnConvTryIntoLossy,
        Self::FnConvTryIntoLossless,
    ];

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
        Self::AssignAdd,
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
    /// `Within` source constants, the counter API, and the clamping
    /// constructors). `raw()` stays.
    pub(crate) const NOMINAL_OFF: &'static [Self] = &[
        Self::FmtBinary,
        Self::FmtOctal,
        Self::FmtHexLower,
        Self::FmtHexUpper,
        Self::AsRef,
        Self::FromStr,
        Self::Map,
        Self::Into,
        Self::FnConvInto,
        Self::WithinSource,
        Self::First,
        Self::FnNext,
        Self::FnSaturatingNext,
        Self::FnCheckedNext,
        Self::FnMakeClamped,
        Self::FnFromF64Clamped,
    ];

    /// The flags a facet may set: its operand slots.
    pub(crate) const FACET_OPERANDS: &'static [Self] = &[
        Self::MathAdd,
        Self::MathSub,
        Self::MathMul,
        Self::MathDiv,
        Self::MathRem,
        Self::MathAnd,
        Self::MathOr,
        Self::MathXor,
        Self::SelfMath,
        Self::SelfBit,
    ];

    /// The assignment flags a facet may set: those of its operand operators
    /// (shifts are wrapper-wide).
    pub(crate) const FACET_ASSIGNMENTS: &'static [Self] = &[
        Self::AssignAdd,
        Self::AssignSub,
        Self::AssignMul,
        Self::AssignDiv,
        Self::AssignRem,
        Self::AssignAnd,
        Self::AssignOr,
        Self::AssignXor,
    ];

    /// The flags of `op`: its operator and its assignment.
    pub(crate) fn of_op(op: Op) -> OpFlags {
        let (math, assign) = match op {
            Op::Add => (Self::MathAdd, Some(Self::AssignAdd)),
            Op::Sub => (Self::MathSub, Some(Self::AssignSub)),
            Op::Mul => (Self::MathMul, Some(Self::AssignMul)),
            Op::Div => (Self::MathDiv, Some(Self::AssignDiv)),
            Op::Rem => (Self::MathRem, Some(Self::AssignRem)),
            Op::BitAnd => (Self::MathAnd, Some(Self::AssignAnd)),
            Op::BitOr => (Self::MathOr, Some(Self::AssignOr)),
            Op::BitXor => (Self::MathXor, Some(Self::AssignXor)),
            Op::Shl => (Self::MathShl, Some(Self::AssignShl)),
            Op::Shr => (Self::MathShr, Some(Self::AssignShr)),
            Op::Neg => (Self::MathNeg, None),
            Op::Not => (Self::MathNot, None),
        };
        return OpFlags { math, assign };
    }
}

/// The integral flags of one operator.
pub(crate) struct OpFlags {
    /// `math_*`: generates the operator.
    pub(crate) math: IntegralFlag,
    /// `assign_*`: generates the assignment operator; the unary operators
    /// have none.
    pub(crate) assign: Option<IntegralFlag>,
}

/// A name integral and float generate.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum IntegralName {
    SealTrait,
    MakeTrait,
    MathTrait,
    BitTrait,
    RelTrait,
    /// `Within`: the trait whose infallible `make` `of` calls where `Make`
    /// reports failure.
    WithinTrait,
    /// `Rescale`: the trait whose infallible `make` `rescale` calls.
    RescaleTrait,
    /// `{Op}Rhs`: a facet's right-hand-side trait.
    RhsTrait(Op),
    /// `conv_{snake}`: the seal's conversion.
    Conversion,
    /// `make`: the value-type constructor `auto_of_raw` generates.
    MakeFn,
    /// `of`: the friend constructor.
    OfFn,
    /// `try_of`: the friend constructor reporting failure.
    TryOfFn,
    /// `_or_panic`: the validating, panicking constructor.
    OrPanic,
    /// `_or_err`: validates an operation's `Option` of a raw result.
    OrErr,
    /// `_try_make`: validates a friend's raw value and reports a
    /// rejection, where `make` panics on it (`Make::try_make`).
    TryMakeFriendFn,
    /// `into_{type}`: a lossless conversion.
    Into(Num),
    /// `try_into_{type}`: a checked conversion.
    TryInto(Num),
    /// `byte{i}`, `word{i}`, `dword{i}`, `qword{i}`: the `index`th part of
    /// type `part` (`u8` … `u64`).
    BitPart(N, usize),
    /// `lo{bits}`: the low half, of type `half`.
    LowHalf(N),
    /// `hi{bits}`: the high half, of type `half`.
    HighHalf(N),
    /// A forward, keyed as `without = fn_*` is.
    Fn(FnName),
    /// `checked_{name}`: a forward's checked form where core has none,
    /// keyed as `without = fn_checked_*` is.
    CheckedFn(FnName),
    /// `_within`: the constructor for proven `Within` sources.
    WithinFn,
    /// `__TYPEKIN_WITHIN_PROOF_{n}`: the `n`th `Within` friend's proof.
    WithinProof(usize),
    /// `__TYPEKIN_WITHIN_V1_RAW`: a source's signedness and bit width.
    WithinRaw,
    /// `__TYPEKIN_WITHIN_V1_FORM`: a source's form, if it has one.
    WithinForm,
    /// `__TYPEKIN_WITHIN_V1_WHY`: why a source has no form.
    WithinWhy,
    /// `__TYPEKIN_WITHIN_V1_TABLE`: an 8-bit source's validation table.
    WithinTable,
    /// `__typekin_within_v1_raw`: a source's raw value.
    WithinRawFn,
    /// `__typekin_within_v1_read`: a source built from a raw value that
    /// another typekin type stored, `None` where validation rejects it.
    /// `enforcement = lax` validates it only with debug assertions.
    WithinReadFn,
    /// `__TYPEKIN_WITHIN_V1_LAX`: whether a source's validation is `lax`,
    /// so that it holds unchecked values in release builds.
    WithinLax,
    /// `__TYPEKIN_IMPLIED_{n}`: which checks the `n`th `typekin` friend's
    /// domain implies.
    TypekinImplied(usize),
    /// `_typekin_{n}`: the constructor of the `n`th `typekin` friend.
    TypekinFn(usize),
    /// `_typekin_try_{n}`: its constructor reporting a rejection, where
    /// `_typekin_{n}` panics on it.
    TypekinTryFn(usize),
    /// `__TYPEKIN_REFINE_PROOF`: the proof that `refine`'s callbacks reject
    /// every value its set admits outside `domain`.
    RefineProof,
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
    /// `CURRENT`: the version this build writes.
    CurrentConst,
    /// `SUPPORTED`: the versions this build reads, as written.
    SupportedConst,
    /// `is_supported`: whether this build reads a version.
    IsSupportedFn,
    /// `require_supported`: a version this build reads, or its error.
    RequireSupportedFn,
    /// `{Type}Unsupported`: `require_supported`'s error; `error = Name`
    /// chooses it.
    Unsupported,
    /// `rescale`: the constructor from a `Rescale` friend.
    RescaleFn,
    /// `_rescaled`: the constructor of rescaled values, which skips
    /// validation.
    RescaledFn,
    /// `__TYPEKIN_RESCALE_{n}`: the `n`th `Rescale` friend's source and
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
            Self::SealTrait => "Seal".to_string(),
            Self::MakeTrait => Capability::Make.name().to_string(),
            Self::MathTrait => Capability::Math.name().to_string(),
            Self::BitTrait => Capability::Bit.name().to_string(),
            Self::RelTrait => Capability::Rel.name().to_string(),
            Self::WithinTrait => Capability::Within.name().to_string(),
            Self::RhsTrait(operator) => {
                format!("{}Rhs", operator.spec().trait_name)
            }
            Self::Conversion => {
                format!("conv_{}", snake_case_of(&owner.to_string()))
            }
            Self::MakeFn => "make".to_string(),
            Self::OfFn => "of".to_string(),
            Self::TryOfFn => "try_of".to_string(),
            Self::OrPanic => "_or_panic".to_string(),
            Self::OrErr => "_or_err".to_string(),
            Self::TryMakeFriendFn => "_try_make".to_string(),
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
            Self::LowHalf(half) => {
                format!("lo{}", half.bits_for_pointer_width(Width::W64))
            }
            Self::HighHalf(half) => {
                format!("hi{}", half.bits_for_pointer_width(Width::W64))
            }
            Self::Fn(function) => function.name().to_string(),
            Self::CheckedFn(function) => format!("checked_{}", function.name()),
            Self::WithinFn => "_within".to_string(),
            Self::WithinProof(index) => {
                format!("__TYPEKIN_WITHIN_PROOF_{index}")
            }
            Self::WithinRaw => "__TYPEKIN_WITHIN_V1_RAW".to_string(),
            Self::WithinForm => "__TYPEKIN_WITHIN_V1_FORM".to_string(),
            Self::WithinWhy => "__TYPEKIN_WITHIN_V1_WHY".to_string(),
            Self::WithinTable => "__TYPEKIN_WITHIN_V1_TABLE".to_string(),
            Self::WithinRawFn => "__typekin_within_v1_raw".to_string(),
            Self::WithinReadFn => "__typekin_within_v1_read".to_string(),
            Self::WithinLax => "__TYPEKIN_WITHIN_V1_LAX".to_string(),
            Self::TypekinImplied(index) => {
                format!("__TYPEKIN_IMPLIED_{index}")
            }
            Self::TypekinFn(index) => format!("_typekin_{index}"),
            Self::TypekinTryFn(index) => format!("_typekin_try_{index}"),
            Self::RefineProof => "__TYPEKIN_REFINE_PROOF".to_string(),
            Self::FirstConst => "FIRST".to_string(),
            Self::MinConst => "MIN".to_string(),
            Self::MaxConst => "MAX".to_string(),
            Self::DomainConst => "DOMAIN".to_string(),
            Self::NextFn => "next".to_string(),
            Self::SaturatingNextFn => "saturating_next".to_string(),
            Self::CheckedNextFn => "checked_next".to_string(),
            Self::CurrentConst => "CURRENT".to_string(),
            Self::SupportedConst => "SUPPORTED".to_string(),
            Self::IsSupportedFn => "is_supported".to_string(),
            Self::RequireSupportedFn => "require_supported".to_string(),
            Self::Unsupported => format!("{}Unsupported", owner.unraw()),
            Self::RescaleTrait => Capability::Rescale.name().to_string(),
            Self::RescaleFn => "rescale".to_string(),
            Self::RescaledFn => "_rescaled".to_string(),
            Self::RescaleHulls(index) => format!("__TYPEKIN_RESCALE_{index}"),
            Self::MakeClampedFn => "make_clamped".to_string(),
            Self::FromF64ClampedFn => "from_f64_clamped".to_string(),
            Self::Error => format!("{}Error", owner.unraw()),
            Self::ParseError => format!("{}ParseError", owner.unraw()),
            Self::StorageEnum => format!("__{}Storage", owner.unraw()),
        };
    }

    fn avoids_generics(self) -> bool {
        return matches!(
            self,
            Self::SealTrait
                | Self::MakeTrait
                | Self::MathTrait
                | Self::BitTrait
                | Self::RelTrait
                | Self::WithinTrait
                | Self::RescaleTrait
                | Self::RhsTrait(_)
                | Self::StorageEnum
        );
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
    AutoOfRaw,
    Assertions,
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
    CoreInt,
    /// The `u8` ASCII forwards (`is_ascii_digit`, `to_ascii_uppercase`, …).
    CoreAscii,
    Into,
    Map,
    Ord,
    PartialEq,
    PartialOrd,
    Repr,
    Serde,
    TryInto,
    LitMacro,
    NonZero,
    Proven,
    /// Storage as an enum over the domain's hull, so that rustc and LLVM
    /// know it: on up to `ENUM_STORAGE_DEFAULT` values, `with` raises the
    /// limit to `ENUM_STORAGE_MAX`.
    EnumStorage,
    /// Storage as the narrowest primitive of the raw type's signedness
    /// that holds the domain's hull: `size_of` changes, so only on request.
    NarrowStorage,
    /// `NonZero` storage of the value with an excluded value moved onto 0
    /// (ADR 0034): `Option` keeps the size, reads decode.
    NicheStorage,
    /// Storage as a pattern type over the domain's hull (U6): nightly
    /// `pattern_types`, `unsafe_code = allow`.
    PatternStorage,
    /// A checked form (`checked_*`) for every operation, also those that
    /// cannot fail.
    CheckedAll,
    /// Publishes the hidden constants `Within` targets read.
    WithinSource,
    /// `FIRST`, the lowest valid value.
    First,
    /// `next`: `self + 1`, checked and validated.
    FnNext,
    /// `saturating_next`: `next`, or `self` where `next` fails.
    FnSaturatingNext,
    /// `checked_next`: `next`, or `None` where `next` fails.
    FnCheckedNext,
    /// `MIN`, `MAX`, and `DOMAIN`: the domain as constants, where there is
    /// one; `MIN` and `MAX` where they are found at expansion.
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
    AssignAdd,
    AssignAnd,
    AssignDiv,
    AssignMul,
    AssignOr,
    AssignRem,
    AssignShl,
    AssignShr,
    AssignSub,
    AssignXor,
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
    SelfFriendMake,
    SelfFriendMathBit,
    SelfFriendMathOps,
    SelfFriendRel,
    FriendSeal,
    FriendzoneFriendMake,
    FriendzoneFriendMathBit,
    FriendzoneFriendMathOps,
    FriendzoneFriendRel,
    FriendzoneSeal,
    SelfMath,
    SelfBit,
    FnConvInto,
    FnConvOf,
    FnConvRaw,
    FnConvTryIntoLossy,
    FnConvTryIntoLossless,
    FnOrPanic,
    FnTryMake,
    /// The runtime traits' impls (ADR 0051).
    Rt,
}

impl Flag for IntegralFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::off(Self::Range, "range"),
        FlagRow::on(Self::AsRef, "as_ref_"),
        FlagRow::on(Self::AutoOfRaw, "auto_of_raw"),
        FlagRow::on(Self::Assertions, "assertions"),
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
        FlagRow::on(Self::CoreInt, "core_int"),
        FlagRow::off(Self::CoreAscii, "core_ascii"),
        FlagRow::on(Self::Into, "into"),
        FlagRow::on(Self::Map, "map"),
        FlagRow::on(Self::Ord, "ord"),
        FlagRow::on(Self::PartialEq, "partial_eq"),
        FlagRow::on(Self::PartialOrd, "partial_ord"),
        FlagRow::on(Self::Repr, "repr"),
        FlagRow::off(Self::Serde, "serde"),
        FlagRow::on(Self::TryInto, "try_into"),
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::off(Self::NonZero, "non_zero"),
        FlagRow::off(Self::Proven, "proven"),
        FlagRow::on(Self::EnumStorage, "enum_storage"),
        FlagRow::off(Self::NarrowStorage, "narrow_storage"),
        FlagRow::off(Self::NicheStorage, "niche_storage"),
        FlagRow::off(Self::PatternStorage, "pattern_storage"),
        FlagRow::off(Self::CheckedAll, "checked_all"),
        FlagRow::on(Self::WithinSource, "within_source"),
        FlagRow::off(Self::First, "first"),
        FlagRow::off(Self::FnNext, "fn_next"),
        FlagRow::off(Self::FnSaturatingNext, "fn_saturating_next"),
        FlagRow::off(Self::FnCheckedNext, "fn_checked_next"),
        FlagRow::on(Self::DomainConsts, "domain_consts"),
        FlagRow::on(Self::FnMakeClamped, "fn_make_clamped"),
        FlagRow::on(Self::FnFromF64Clamped, "fn_from_f64_clamped"),
        FlagRow::off(Self::MathNeg, "math_neg"),
        FlagRow::off(Self::CoreFloat, "core_float"),
        FlagRow::off(Self::FloatMath, "float_math"),
        FlagRow::off(Self::FmtExpLower, "fmt_exp_lower"),
        FlagRow::off(Self::FmtExpUpper, "fmt_exp_upper"),
        FlagRow::off(Self::Sum, "sum"),
        FlagRow::off(Self::Product, "product"),
        FlagRow::on(Self::AssignAdd, "assign_add"),
        FlagRow::on(Self::AssignAnd, "assign_and"),
        FlagRow::on(Self::AssignDiv, "assign_div"),
        FlagRow::on(Self::AssignMul, "assign_mul"),
        FlagRow::on(Self::AssignOr, "assign_or"),
        FlagRow::on(Self::AssignRem, "assign_rem"),
        FlagRow::on(Self::AssignShl, "assign_shl"),
        FlagRow::on(Self::AssignShr, "assign_shr"),
        FlagRow::on(Self::AssignSub, "assign_sub"),
        FlagRow::on(Self::AssignXor, "assign_xor"),
        FlagRow::on(Self::MathAdd, "math_add"),
        FlagRow::on(Self::MathAnd, "math_and"),
        FlagRow::on(Self::MathDiv, "math_div"),
        FlagRow::on(Self::MathMul, "math_mul"),
        FlagRow::on(Self::MathNot, "math_not"),
        FlagRow::on(Self::MathOr, "math_or"),
        FlagRow::on(Self::MathRem, "math_rem"),
        FlagRow::on(Self::MathShl, "math_shl"),
        FlagRow::on(Self::MathShr, "math_shr"),
        FlagRow::on(Self::MathSub, "math_sub"),
        FlagRow::on(Self::MathXor, "math_xor"),
        FlagRow::on(Self::SelfFriendMake, "self_friend_make"),
        FlagRow::on(Self::SelfFriendMathBit, "self_friend_math_bit"),
        FlagRow::on(Self::SelfFriendMathOps, "self_friend_math_ops"),
        FlagRow::on(Self::SelfFriendRel, "self_friend_rel"),
        FlagRow::on(Self::FriendSeal, "friend_seal"),
        FlagRow::on(Self::FriendzoneFriendMake, "friendzone_friend_make"),
        FlagRow::on(
            Self::FriendzoneFriendMathBit,
            "friendzone_friend_math_bit",
        ),
        FlagRow::on(
            Self::FriendzoneFriendMathOps,
            "friendzone_friend_math_ops",
        ),
        FlagRow::on(Self::FriendzoneFriendRel, "friendzone_friend_rel"),
        FlagRow::on(Self::FriendzoneSeal, "friendzone_seal"),
        FlagRow::on(Self::SelfMath, "self_math"),
        FlagRow::on(Self::SelfBit, "self_bit"),
        FlagRow::on(Self::FnConvInto, "fn_conv_into"),
        FlagRow::on(Self::FnConvOf, "fn_conv_of"),
        FlagRow::on(Self::FnConvRaw, "fn_conv_raw"),
        FlagRow::on(Self::FnConvTryIntoLossy, "fn_conv_try_into_lossy"),
        FlagRow::on(Self::FnConvTryIntoLossless, "fn_conv_try_into_lossless"),
        FlagRow::on(Self::FnOrPanic, "fn_or_panic"),
        FlagRow::on(Self::FnTryMake, "fn_try_make"),
        FlagRow::off(Self::Rt, "rt"),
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
