use std::collections::BTreeSet;
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::quote;
use syn::Path;
use syn::parse::{
    Parse,
    ParseStream,
};

use crate::domain::float::MathProvider;
use crate::domain::int::ResolvedDomain;
use crate::domain::syntax::{
    Const,
    Domain,
};
use crate::integral::conv::Produce;
use crate::integral::flags::{
    IntegralFlag,
    IntegralFlags,
};
use crate::integral::profile::{
    Arithmetic,
    Profile,
    ProfileKind,
    Profiles,
    RhsKind,
    Slot,
    Slots,
};
use crate::integral::proof::ProveItem;
use crate::marker_tree;
use crate::zmachinery::rt::base::Rt;
use crate::zmachinery::zz_flags::{
    Flag,
    FlagSettings,
    needs,
};
use crate::zmachinery::zz_forward::Table;
use crate::zmachinery::zz_friend::{
    Capability,
    FLOAT,
    Friend,
    INTEGRAL,
    check_typekin,
    check_via,
    check_within,
    upsert_friend,
};
use crate::zmachinery::zz_hide::{
    HideCfg,
    HideIn,
};
use crate::zmachinery::zz_lib as zz;
use crate::zmachinery::zz_lib::{
    Key,
    Konst,
    Konsts,
    Named,
    Site,
    ValidationCfg,
};
use crate::zmachinery::zz_lit::LitCfg;
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    Int,
    N,
    Num,
    OPS,
    OpKind,
    OpSpec,
    Width,
};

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

/// What generated code may still panic on: `Nothing` under the `checked`
/// profile, else `Anything`.
/// At `nothing`, an operation that could fail returns
/// `Result<T, Option<Raw>>` (`error = Name`: `Result<T, Name>`): `Some(raw)`
/// for an invalid result, `None` when there is no result (division by zero,
/// checked overflow), and a function that would have to panic is left out.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) enum PanicAt {
    /// Validation failures and arithmetic panic.
    #[default]
    Anything,
    /// Nothing panics: every failure is reported.
    Nothing,
}

impl Named for PanicAt {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Anything, "anything"),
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
        return self == Self::Nothing;
    }
}

/// `unsafe_code = allow | deny`: whether generated code may use `unsafe`
/// where it buys an optimization no safe form gives (ADR 0011). `allow` is
/// the default, except for floats.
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

/// `storage = default | enum | narrow | niche | pattern`: what the private
/// value field holds. Omitted, typekin chooses: enum storage where its
/// default applies, else `default`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Storage {
    /// The primitive, or `NonZero` for a domain without zero; never enum
    /// storage.
    Default,
    /// An enum over the domain's hull, so that rustc and LLVM know it: up
    /// to `ENUM_STORAGE_MAX` values (`ENUM_STORAGE_DEFAULT` when chosen by
    /// typekin).
    Enum,
    /// The narrowest primitive of the raw type's signedness that holds the
    /// domain's hull: `size_of` changes.
    Narrow,
    /// `NonZero` with an excluded value moved onto 0 (ADR 0012): `Option`
    /// keeps the size, reads decode.
    Niche,
    /// A pattern type over the domain's hull (U6): nightly `pattern_types`,
    /// `unsafe_code = allow`.
    Pattern,
}

impl Named for Storage {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Default, "default"),
        (Self::Enum, "enum"),
        (Self::Narrow, "narrow"),
        (Self::Niche, "niche"),
        (Self::Pattern, "pattern"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Storage::TABLE;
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
/// its output; `None` when no such form is generated. Without `checked` a
/// failure panics. Under it a form returns the `Result`, unless its output
/// is fixed (an assignment, `of`, `map`, `Step`): a function never changes
/// its signature with `checked`, so that form is left out.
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

/// The settings that hold for a whole wrapper: `konst`, the `checked`
/// profile's `panic_at`, `error`, `unsafe_code`, `storage`, the failure
/// messages' `noun` and `message`, `Rescale`'s `round`, and the runtime's
/// `rt_path`.
#[derive(Default)]
pub(crate) struct WrapperWide {
    pub(crate) konst: Konst,
    /// What generated code may still panic on: `Nothing` under the
    /// `checked` profile, else `Anything` (no key sets it).
    pub(crate) panic_at: PanicAt,
    /// `error = ...`: the error type of fallible results.
    pub(crate) error: zz::ErrorChoice,
    /// `unsafe_code = ...` with the span of its value; `None` is the
    /// default (`unsafe_code()`).
    pub(crate) unsafe_code: Option<(UnsafeCode, Span)>,
    /// `storage = ...` with the span of its value; `None` lets typekin
    /// choose.
    pub(crate) storage: Option<(Storage, Span)>,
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
            Key::Error => self.error = zz::parse_error(rest)?,
            Key::Noun | Key::Message => {
                return self.wording.parse_attr(attr, rest);
            }
            Key::UnsafeCode => {
                self.unsafe_code = Some(zz::parse_spanned_choice(rest)?);
            }
            Key::Storage => {
                self.storage = Some(zz::parse_spanned_choice(rest)?)
            }
            Key::Round => self.round = Some(zz::parse_spanned_choice(rest)?),
            Key::RtPath => self.rt_path = Some(rest.parse()?),
            _ => return Ok(false),
        }

        return Ok(true);
    }

    /// Whether generated code may use `unsafe`: as written, else `allow`.
    pub(crate) fn unsafe_code(&self) -> UnsafeCode {
        return self.unsafe_code.map_or(UnsafeCode::Allow, |(it, _)| it);
    }

    /// Takes the constness, `unsafe_code`, and wording of the `outer`
    /// family this wrapper is nested in. `panic_at` stays: no outer family
    /// has a `checked` profile; so does `error`.
    pub(crate) fn embed(
        &mut self,
        outer: &Self,
    ) {
        self.konst = outer.konst;
        self.unsafe_code = outer.unsafe_code;
        self.wording = outer.wording.clone();
    }
}

/// The settings of `#[typekin::version]` (ADR 0017): the versions this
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

/// The root configuration as it opens operator slots.
struct Level<'a> {
    flags: IntegralFlags,
    arithmetic: Arithmetic,
    produce: &'a Produce,
}

impl Level<'_> {
    /// The root's slot of `operator` for `rhs`, where its `math_*` flag is
    /// on. Its assignment exists beside it: a binary operator with a `Self`
    /// output, while `assign` is on.
    fn slot(
        &self,
        operator: &OpSpec,
        rhs: RhsKind,
    ) -> Option<Slot> {
        if !self.flags.has(IntegralFlag::of_op(operator.op)) {
            return None;
        }
        let assign = operator.kind != OpKind::Unary
            && self.produce.is_self()
            && self.flags.has(IntegralFlag::Assign);
        return Some(Slot {
            rhs,
            arithmetic: self.arithmetic,
            produce: self.produce.clone(),
            assign,
        });
    }
}

#[derive(Default)]
pub(crate) struct Cfg {
    pub(crate) wide: WrapperWide,
    /// A packed record's integral core: no `of` and `try_of`, so no `Make`
    /// friendship of the record with itself (`packed::integral_cfg`).
    pub(crate) without_of: bool,
    /// The capabilities the wrapper's own primitive gets without being
    /// declared a friend: `Math`, `Bit` (integers), and `Rel`, as the
    /// profiles leave them. A declared friend adds to them.
    pub(crate) primitive: &'static [Capability],
    root: FlagSettings<IntegralFlag>,
    /// The first explicit `with` settlement turned off, and why
    /// (`deny_flags`); `check_denied` reports it at the flag.
    denied: Option<(Span, String)>,
    /// The `Default` taken from the item's `#[derive]`, which typekin
    /// generates instead.
    pub(crate) derived_default: Option<Path>,
    pub(crate) tree: Option<marker_tree::Cfg>,
    pub(crate) validation: ValidationCfg,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) flags: IntegralFlags,
    pub(crate) non_zero: NonZeroPolicy,
    pub(crate) wrapping_storage: bool,
    pub(crate) ty_out: Produce,
    pub(crate) profile: Profiles,
    /// Every operator's slots, from `settle`.
    pub(crate) slots: Slots,
    /// Set by bitflag, whose named values are `const` items built through
    /// `_or_panic`: its validation must stay const-callable.
    pub(crate) const_validation_required: bool,
    /// Set by bitflag when the user declares the value type (`without =
    /// make_value`): typekin cannot add a derive to it.
    pub(crate) user_declared: bool,
    pub(crate) hide_in: crate::zmachinery::zz_hide::HideIn,
    /// `lit_name` and `lit_path`.
    pub(crate) lit: LitCfg,
    /// `prove = [...]`: operations that must be proven closed.
    pub(crate) prove: Vec<ProveItem>,
    pub(crate) kind: Kind,
    /// `math = core | std | nightly` (floats only).
    pub(crate) math: MathProvider,
    /// The value field is not private: code outside the generated API can
    /// store any raw value in it (`owns_value`).
    pub(crate) visible_value: bool,
    math_span: Option<Span>,
    /// The verdict of failure messages when the validation's own would
    /// show a generated callback: packed sets it.
    pub(crate) verdict: Option<String>,
    /// What the type's text holds when it is no raw number: bitflag's
    /// `{Enum} names and hex bits`, which its value type's messages name.
    pub(crate) syntax: Option<String>,
    /// Why the validation has no `Within` form when the validation's own
    /// reason would name a generated callback: packed sets it.
    pub(crate) opaque: Option<crate::domain::within::Opaque>,
    /// `#[typekin::version]`'s own settings; `None` for every other entry
    /// point.
    pub(crate) version: Option<VersionCfg>,
    /// The runtime this wrapper implements (`with = rt`, ADR 0038), at
    /// `rt_path` or `::typekin::rt`.
    pub(crate) rt: Option<Rt>,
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

    /// Whether the value field holds only values typekin validated: it is
    /// private, the item is hidden (ADR 0013), and typekin declares it (a
    /// bitflag value type the user declares is not). Whatever trusts a
    /// stored value reads this: the storage's assumed hull (U1) and
    /// rewritten storage (enum, narrow, niche, pattern), unchecked
    /// arithmetic (U3), closure and structural proofs (`_proven` and the
    /// checks they remove), the bounds `Maker::held` converts within, the
    /// published `Within` form and table, and the float queries a domain
    /// decides.
    pub(crate) fn owns_value(&self) -> bool {
        return !self.visible_value
            && !self.user_declared
            && self.hide_in != HideIn::Off;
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
        let syntax = self
            .syntax
            .clone()
            .unwrap_or_else(|| zz::Messages::raw_syntax(raw));
        let messages =
            zz::Messages::new(ty, self.verdict(), syntax, &self.wide.wording);
        return match &self.version {
            Some(version) => messages.with_supported(version.supported_text()),
            None => messages,
        };
    }

    /// An integral another family embeds (a bitflag's value type, a packed
    /// record) takes the outer `rt` and `rt_path`.
    pub(crate) fn embed_rt(
        &mut self,
        rt: bool,
        rt_path: Option<Path>,
    ) -> syn::Result<()> {
        self.wide.rt_path = rt_path;
        if rt {
            self.flags.set(IntegralFlag::Rt, true);
        }
        return self.settle_rt();
    }

    /// The runtime this wrapper implements (`with = rt`, ADR 0038).
    /// `rt_path` only says where `with = rt` finds the runtime.
    fn settle_rt(&mut self) -> syn::Result<()> {
        let enabled = self.flags.has(IntegralFlag::Rt);
        self.rt = Rt::of(enabled, self.wide.rt_path.as_ref())?;
        if !enabled {
            return Ok(());
        }
        return Ok(());
    }

    /// Whether `rt` moves the forwards of `table` into the runtime's
    /// traits: those of its flag (`core_int`, `core_ascii`, `core_float`,
    /// `float_math`), where the traits' default bodies are the inline ones
    /// (without `checked`). Elsewhere they stay inline.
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
    /// `TryIntoPrim`: a type with `try_into`. They never panic, so no
    /// setting changes their bodies.
    pub(crate) fn rt_conversions(&self) -> bool {
        return self.flags.has(IntegralFlag::Rt)
            && self.flags.has(IntegralFlag::TryInto);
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
    /// no `checked` (at `nothing`, failures are results).
    fn rt_inline_bodies(&self) -> bool {
        return self.flags.has(IntegralFlag::Rt)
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
            && self.storage_span(Storage::Pattern).is_none();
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
        return !generic && self.storage_span(Storage::Pattern).is_none();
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

    /// The root's rows of the slot table, built once its flags are final:
    /// for every operator, the same type (`self_math`, `self_bit`) and then
    /// the capability's friends, or a shift's amount. A `generic` wrapper
    /// has no same-type slot: a separate `Self` impl would overlap its
    /// friend impl, so it is its own `Math` or `Bit` friend instead.
    fn settle_slots(
        &mut self,
        generic: bool,
    ) {
        let level = Level {
            flags: self.flags,
            arithmetic: self.profile.arithmetic(),
            produce: &self.ty_out,
        };
        let same = |flag| {
            return (self.flags.has(flag) && !generic).then_some(RhsKind::Same);
        };
        for operator in OPS {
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
        if !OPS
            .iter()
            .any(|it| self.slots.of(it.op).iter().any(|slot| slot.assign))
        {
            self.deny_flags(&[IntegralFlag::Assign], |_| {
                return "assign adds an assignment beside each binary operator \
                    with a `Self` output, and this configuration generates \
                    none"
                    .to_string();
            });
        }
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

    /// Turns `flags` off for `message(flag)`. Settlement turns a flag that
    /// `with` can name off only through here, so that `check_denied`
    /// reports an explicit `with` of one; an explicit `without` of an
    /// absent flag stays accepted (ADR 0022).
    pub(crate) fn deny_flags(
        &mut self,
        flags: &[IntegralFlag],
        message: impl Fn(IntegralFlag) -> String,
    ) {
        if self.denied.is_none()
            && let Some((flag, span)) = self.first_explicit_on(flags)
        {
            self.denied = Some((span, message(flag)));
        }
        self.flags.clear(flags);
    }

    /// The pass after resolution, after settlement for the declaration,
    /// and before emission: the first explicit `with` that settlement
    /// turned off is an error at the flag, with its reason.
    pub(crate) fn check_denied(&self) -> syn::Result<()> {
        return match &self.denied {
            Some((span, reason)) => span.fail(reason),
            None => Ok(()),
        };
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
                if let Some(profile) =
                    self.profile.iter().find(|it| !it.accepts_float())
                {
                    return profile.span().fail(
                        "float types support only the int, point, and \
                        checked profiles",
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
                if let Some((storage, span)) = self.wide.storage
                    && storage != Storage::Default
                {
                    return span.fail(format!(
                        "storage = {} requires an integer type",
                        storage.name()
                    ));
                }
                if let Some((flag, span)) =
                    self.first_explicit_on(IntegralFlag::INT_ONLY_FLAGS)
                {
                    let name = flag.name();
                    return span
                        .fail(format!("{name} requires an integer type"));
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
    fn apply_float_totality(&mut self) {
        if !self.validation.admits_nan() {
            return;
        }
        let hint = match self.validation.domain.as_ref() {
            Some(_) => "it admits NaN; write (domain) & !is_nan",
            None => "add a domain that rejects NaN, such as !is_nan",
        };
        self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!("{name} requires a NaN-free float type; {hint}");
        });
    }

    /// Settles what depends on the declaration: resolves the domain for
    /// the value type, checks that a primitive `produce` names it, then
    /// `Neg`'s, `bit_access`'s, `core_ascii`'s, `proven`'s, and `AsRef`'s
    /// defaults, the root's slots (`generic`: the wrapper has generic
    /// parameters), and the `Default` typekin generates.
    pub(crate) fn settle(
        &mut self,
        raw: Num,
        generic: bool,
    ) -> syn::Result<()> {
        self.validation.resolve(raw, self.math)?;
        self.ty_out.check_raw(raw)?;
        self.settle_neg(raw)?;
        self.settle_bit_access(raw);
        self.settle_ascii(raw);
        self.settle_proven(raw)?;
        self.settle_as_ref(raw);
        self.settle_slots(generic);
        self.check_denied()?;
        self.settle_default()?;
        let rejects =
            self.validation.has_validation() || self.wide.panic_at.fallible();
        zz::reject_needless_error(
            &self.wide.error,
            rejects,
            "a `domain`, a `valid` callback, or the `checked` profile",
        )?;
        return Ok(());
    }

    /// A version's `supported` and `current`, settled for the value type
    /// `raw` of the field typed `field` (ADR 0017): an unsigned integer.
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

    /// What a version rules out once its flags are layered (ADR 0017):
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
        });
        self.flags.clear(IntegralFlag::COUNTER);
        self.deny_flags(&[IntegralFlag::NonZero], |_| {
            return "a version accepts every raw value; `non_zero` would \
                reject 0"
                .to_string();
        });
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

    /// Closure proofs (`proven`) are on by default for every integer; the
    /// budget (`Maker::proven`) then decides by the domain's interval
    /// count, which `max_proof_budget` (implied by `prove = [..]`) raises.
    fn settle_proven(
        &mut self,
        raw: Num,
    ) -> syn::Result<()> {
        if self.wide.panic_at.fallible() {
            if let Some(item) = self.prove.first() {
                return item.name.fail(
                    "the `checked` profile validates every result and takes \
                    no `prove`",
                );
            }
            self.deny_flags(IntegralFlag::PROOFS, |_| {
                return "the `checked` profile validates every result and \
                    takes no closure proofs"
                    .to_string();
            });
            return Ok(());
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
        if !proven
            && let Some((true, span)) =
                self.explicit_flag(IntegralFlag::MaxProofBudget)
        {
            return span.fail(
                "`max_proof_budget` needs closure proofs; remove `without = \
                proven`",
            );
        }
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
        self.flags.clear(IntegralFlag::NEG);
        return Ok(());
    }

    /// The bit-access items split an unsigned value into parts: signed
    /// types turn them off, and asking for them is an error.
    fn settle_bit_access(
        &mut self,
        raw: Num,
    ) {
        if !matches!(raw, Num::Int(it) if it.is_signed()) {
            return;
        }
        self.deny_flags(&[IntegralFlag::BitAccess], |flag| {
            return format!(
                "{} splits an unsigned value into parts; {} is signed",
                flag.name(),
                raw.name(),
            );
        });
    }

    /// The ASCII forwards exist for `u8` only: asking for them on another
    /// type is an error.
    fn settle_ascii(
        &mut self,
        raw: Num,
    ) {
        if raw == Num::Int(N::U008) {
            return;
        }
        self.deny_flags(&[IntegralFlag::CoreAscii], |flag| {
            let name = flag.name();
            return format!("{name} requires a u8 type");
        });
    }

    /// A visible value field lets code outside the type store NaN, which
    /// would break `Eq`, `Ord`, and `Hash`; they default off, and asking for
    /// them is an error.
    pub(crate) fn require_private_totality(&mut self) {
        self.deny_flags(IntegralFlag::TOTALITY_FLAGS, |flag| {
            let name = flag.name();
            return format!(
                "{name} on a float type requires a private value field"
            );
        });
    }

    pub(crate) fn resolve(&mut self) -> syn::Result<()> {
        if self.profile.iter().any(Profile::checks) {
            self.wide.panic_at = PanicAt::Nothing;
        }
        self.check_kind_settings()?;
        self.resolve_non_zero();
        self.resolve_layers();
        self.settle_flags()?;
        self.settle_rt()?;
        self.check_version()?;
        self.resolve_storage_layer();
        return self.check_denied();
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
        self.primitive = match self.kind {
            Kind::Int => &[
                Capability::Math,
                Capability::Bit,
                Capability::Rel,
            ],
            Kind::Float => &[
                Capability::Math,
                Capability::Rel,
            ],
        };
        for profile in self.profile.iter() {
            profile.apply(&mut self.flags);
            profile.settings().apply(&mut self.flags);
            if let Some(primitive) = profile.primitive() {
                self.primitive = primitive;
            }
        }
        self.root.apply(&mut self.flags);
    }

    /// What the layered flags rule out: float totality, linear ordering and
    /// the counter API on circular profiles, a trait whose required trait
    /// is off (`REQUIRES`), `range`, and assignment under `produce`.
    fn settle_flags(&mut self) -> syn::Result<()> {
        if self.kind == Kind::Float {
            self.apply_float_totality();
        }

        if self.profile.is_circular() {
            // Only a listed profile turns the counter API on.
            if IntegralFlag::COUNTER.iter().any(|it| self.flags.has(*it))
                && let Some(counter) =
                    self.profile.turning_on(IntegralFlag::COUNTER)
            {
                return counter.fail(
                    "the counter API steps through a linear order, which \
                    circular profiles lack; remove this profile or the \
                    circular one",
                );
            }
            self.deny_flags(IntegralFlag::ORDERING, |_| {
                return "circular profiles do not support linear ordering"
                    .to_string();
            });
            // No linear order to clamp into.
            self.flags.clear(IntegralFlag::CLAMPED);
        }

        while let Some((flag, needed)) =
            self.flags.unmet(IntegralFlag::REQUIRES)
        {
            self.deny_flags(&[flag], |_| needs(flag, needed));
        }

        if self.profile.arithmetic() == Arithmetic::Saturating {
            self.flags.clear(IntegralFlag::UNSATURATED);
        }

        self.settle_nightly()?;
        self.settle_step()?;

        if !self.ty_out.is_self() {
            self.deny_flags(&[IntegralFlag::Assign], |_| {
                return "produce cannot generate assignment operators"
                    .to_string();
            });
        }

        // A form whose output is fixed cannot report a failure.
        if translate(true, self.wide.panic_at, true).is_none() {
            self.settle_panic_at();
        }

        return Ok(());
    }

    /// What `with = nightly` turns on for floats: the float math provider
    /// `::core::fNN::math`, with `float_math` unless turned off. Without a
    /// provider, `float_math` is an error at the flag.
    fn settle_nightly(&mut self) -> syn::Result<()> {
        if self.kind != Kind::Float {
            return Ok(());
        }
        if self.flags.has(IntegralFlag::Nightly) {
            if let Some(span) = self.math_span {
                return span.fail(
                    "`with = nightly` reads float math from \
                    `::core::fNN::math`; remove `math`",
                );
            }
            self.math = MathProvider::Nightly;
            if self.explicit_flag(IntegralFlag::FloatMath).is_none() {
                self.flags.set(IntegralFlag::FloatMath, true);
            }
        }
        if self.math == MathProvider::Core {
            self.deny_flags(&[IntegralFlag::FloatMath], |flag| {
                return format!(
                    "{} needs a math provider; add `math = std` or \
                    `with = nightly`",
                    flag.name(),
                );
            });
        }
        return Ok(());
    }

    /// The `step` profile: `Step` (the preset flag `range`) on a linear
    /// integer under `with = nightly`, without callbacks, whose step cannot
    /// report failure (`Step::forward` cannot return what the `checked`
    /// profile reports). `Maker::plan_step` checks that the domain is one
    /// interval. Without the profile there is no `Step`.
    fn settle_step(&mut self) -> syn::Result<()> {
        let Some(span) = self.profile.step_span()
        else {
            return Ok(());
        };
        if !self.flags.has(IntegralFlag::Nightly) {
            return span.fail(
                "the `step` profile implements the nightly `Step`; add \
                `with = nightly`",
            );
        }
        if self.profile.is_circular() {
            return span.fail(
                "the `step` profile needs linear values; circular profiles \
                wrap around",
            );
        }
        if let Some(callback) = self.validation.callbacks.first() {
            return callback.fail(
                "the `step` profile steps through the domain, which a \
                `valid` callback leaves unknown",
            );
        }
        let arithmetic = self.profile.arithmetic();
        let fails = match arithmetic {
            Arithmetic::Checked | Arithmetic::Primitive => true,
            Arithmetic::Saturating => false,
            Arithmetic::PrimitiveWrapping | Arithmetic::WrapperWrapping => {
                self.validation.has_validation()
            }
        };
        if fails && self.wide.panic_at.fallible() {
            return span.fail(
                "the `step` profile cannot report failure; the `checked` \
                profile reports a step past the domain or the type, which \
                `Step::forward` cannot return",
            );
        }
        self.flags.set(IntegralFlag::Range, true);
        return Ok(());
    }

    /// What the `checked` profile rules out: assignment operators, which
    /// cannot report failure, `float_math`, and the panicking
    /// `default_or_panic`.
    fn settle_panic_at(&mut self) {
        self.deny_flags(&[IntegralFlag::FloatMath], |flag| {
            return format!(
                "{} returns `Self` from results it would have to panic on; \
                the `checked` profile leaves it out",
                flag.name(),
            );
        });
        self.deny_flags(&[IntegralFlag::DefaultOrPanic], |flag| {
            return format!(
                "{} panics when validation rejects the default, which the \
                `checked` profile rules out",
                flag.name(),
            );
        });
        self.deny_flags(&[IntegralFlag::Assign], |flag| {
            return format!(
                "{} cannot report failure; the `checked` profile removes \
                assignment operators",
                flag.name(),
            );
        });
    }

    /// The storage the profiles require.
    fn resolve_storage_layer(&mut self) {
        self.wrapping_storage = self.profile.requires_wrapping_storage();
    }

    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self.wide.konst.enables(flags);
    }

    /// `konst_for` of a function that calls the `valid` callbacks: not
    /// `const` under `konst = read` where there are callbacks (ADR 0010).
    pub(crate) fn konst_validating(
        &self,
        flags: &[Konsts],
    ) -> bool {
        let callbacks = !self.validation.callbacks.is_empty();
        return self.konst_for(flags) && !self.wide.konst.read_skips(callbacks);
    }

    /// Whether the friend protocol is `const`: every nightly group is, so
    /// only under `konst = nightly`.
    pub(crate) fn konst_friendship(&self) -> bool {
        return self.wide.konst == Konst::Nightly;
    }

    /// Whether the private helpers that run validation (`_or_panic` and the
    /// arithmetic and bitwise helpers) are `const fn`.
    ///
    /// Constness follows the configuration only, never what validation
    /// calls (ADR 0010): the helpers are const when a const item consumes them.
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
                && self.konst_validating(&[Konsts::Value]));
    }

    /// Whether the literal macro (`zz_lit`) is generated. It evaluates
    /// `try_make` in a `const`, so it needs a const `try_make`; by default it
    /// is generated exactly when there is something to check at compile time.
    pub(crate) fn lit_macro(&self) -> syn::Result<bool> {
        let const_try_make = !self.validation.has_validation()
            || self.konst_validating(&[Konsts::TryMake]);
        return self.lit.resolve(
            self.explicit_flag(IntegralFlag::LitMacro),
            const_try_make,
            "`lit_macro` needs a const `try_make`, which `konst = none`, and \
            `konst = read` beside `valid` callbacks, turn off; change \
            `konst` or add `without = lit_macro`",
            const_try_make && self.validation.has_validation(),
        );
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
                Key::With => self.root.parse(rest, true)?,
                Key::Without => self.root.parse(rest, false)?,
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
                Key::LitName | Key::LitPath => {
                    return self.lit.parse_attr(attr, rest);
                }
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
