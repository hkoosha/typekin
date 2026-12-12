//! `#[typekin::duration(..)]`: a `core::time::Duration` held as a whole
//! number of one `unit`, whose count (a `u64`) an integral `domain`
//! validates (ADR 0035). The item keeps its `Duration` field; `count()`
//! derives the count from it, and every ingress (`try_from_count`,
//! `try_make`, friends' `of`, operators, `FromStr`, Serde) checks that the
//! duration is a whole number of units, that the count fits a `u64`, and
//! that the domain admits it.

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
    Literal,
    Span,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
    quote_spanned,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned as _;
use syn::{
    ItemStruct,
    Path,
    Type,
    Visibility,
};

use crate::domain::float::MathProvider;
use crate::domain::syntax::Domain;
use crate::domain::within::Opaque;
use crate::marker_tree;
use crate::zmachinery::rt::base::{
    BaseParts,
    DomainConsts,
    Rt,
};
use crate::zmachinery::zz_flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::zz_friend::{
    Capability,
    CapabilityPolicy,
    Construction,
    Friend,
    Protocol,
    ProtocolCapability,
    ProtocolFriend,
    Reporting,
    RuntimeProtocol,
    TryMakeWith,
    VIA_TARGET,
    any_friend_has,
    assert_copy,
    emit_protocol,
};
use crate::zmachinery::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
};
use crate::zmachinery::zz_lib::{
    self as zz,
    CLAMP_VIOLATED,
    Failure,
    FnAttrs,
    Key,
    Konst,
    NUMERIC_LINTS,
    Named,
    Output,
    ValidationCfg,
    derive_attr,
    lint_allows,
    lint_scope,
    reject_generics,
    repr_transparent,
};
use crate::zmachinery::zz_lit::{
    LitCfg,
    LitMacro,
};
use crate::zmachinery::zz_methods_duration::MathOp;
use crate::zmachinery::zz_names::{
    ItemName,
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_runner::{
    MkErr,
    snake_case_of,
};
use crate::zmachinery::zz_values::{
    Int,
    N,
    Num,
    Width,
    by_width_grouped,
};

/// The whole duration expansion: the struct first, then its generated code.
pub(crate) fn ekran(
    attr: Cfg,
    item: ItemStruct,
) -> syn::Result<TokenStream> {
    return DurationMaker::new(item, attr)?.ekran();
}

/// `unit = ...`: what one count of a duration is.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Unit {
    Nanos,
    Micros,
    Millis,
    Secs,
    Mins,
    Hours,
}

impl Named for Unit {
    const TABLE: &'static [(Self, &'static str)] = &[
        (Self::Nanos, "nanos"),
        (Self::Micros, "micros"),
        (Self::Millis, "millis"),
        (Self::Secs, "secs"),
        (Self::Mins, "mins"),
        (Self::Hours, "hours"),
    ];

    fn index(self) -> usize {
        return self as usize;
    }
}

// Every row of `TABLE` is at its variant's index.
const _: () = {
    let table = Unit::TABLE;
    let mut index = 0;
    while index < table.len() {
        assert!(table[index].0 as usize == index);
        index += 1;
    }
};

/// How a unit relates to a `Duration`'s seconds and nanoseconds.
#[derive(Clone, Copy)]
enum Scale {
    /// Below a second: this many nanoseconds per unit, a divisor of
    /// 1_000_000_000. A `Duration` can hold more of them than a `u64`.
    Sub(u32),
    /// A second or more: this many seconds per unit. Above one, a `u64`
    /// can count more of them than a `Duration` holds.
    Whole(u64),
}

const NANOS_PER_SEC: u32 = 1_000_000_000;

impl Unit {
    fn scale(self) -> Scale {
        return match self {
            Self::Nanos => Scale::Sub(1),
            Self::Micros => Scale::Sub(1_000),
            Self::Millis => Scale::Sub(1_000_000),
            Self::Secs => Scale::Whole(1),
            Self::Mins => Scale::Whole(60),
            Self::Hours => Scale::Whole(3_600),
        };
    }

    /// The largest count a `Duration` holds: `u64::MAX` below a minute.
    fn max_count(self) -> u64 {
        return match self.scale() {
            Scale::Sub(_) => u64::MAX,
            Scale::Whole(secs) => u64::MAX / secs,
        };
    }

    /// Some `Duration` is no whole number of this unit.
    fn fractions(self) -> bool {
        return !matches!(self.scale(), Scale::Sub(1));
    }

    /// Some `Duration` holds more of this unit than a `u64` counts.
    fn overflows(self) -> bool {
        return matches!(self.scale(), Scale::Sub(_));
    }

    /// The `Duration` of `count` units, which the domain bounds to
    /// `max_count`: the multiplication of `mins` and `hours` never wraps.
    fn duration_of(
        self,
        count: &TokenStream,
    ) -> TokenStream {
        let function = |name: &str| format_ident!("{name}");
        let (constructor, argument) = match self {
            Self::Nanos => (function("from_nanos"), quote! { #count }),
            Self::Micros => (function("from_micros"), quote! { #count }),
            Self::Millis => (function("from_millis"), quote! { #count }),
            Self::Secs => (function("from_secs"), quote! { #count }),
            Self::Mins | Self::Hours => {
                let Scale::Whole(secs) = self.scale()
                else {
                    unreachable!("minutes and hours are whole seconds");
                };
                let secs = Literal::u64_unsuffixed(secs);
                (
                    function("from_secs"),
                    quote! { ::core::primitive::u64::wrapping_mul(#count, #secs) },
                )
            }
        };
        return quote! { ::core::time::Duration::#constructor(#argument) };
    }

    /// The count of a stored, valid `value`: it fits a `u64`, so the
    /// arithmetic never wraps and has no overflow check to panic on.
    fn count_of_valid(
        self,
        value: &TokenStream,
    ) -> TokenStream {
        let secs = quote! { ::core::time::Duration::as_secs(&#value) };
        let nanos = quote! { ::core::time::Duration::subsec_nanos(&#value) };
        return match self.scale() {
            Scale::Sub(1) => {
                let per_sec = Literal::u64_unsuffixed(NANOS_PER_SEC.into());
                quote! {
                    ::core::primitive::u64::wrapping_add(
                        ::core::primitive::u64::wrapping_mul(#secs, #per_sec),
                        #nanos as ::core::primitive::u64,
                    )
                }
            }
            Scale::Sub(nanos_per) => {
                let per_sec =
                    Literal::u64_unsuffixed((NANOS_PER_SEC / nanos_per).into());
                let nanos_per = Literal::u32_unsuffixed(nanos_per);
                quote! {
                    ::core::primitive::u64::wrapping_add(
                        ::core::primitive::u64::wrapping_mul(#secs, #per_sec),
                        (#nanos / #nanos_per) as ::core::primitive::u64,
                    )
                }
            }
            Scale::Whole(1) => secs,
            Scale::Whole(secs_per) => {
                let secs_per = Literal::u64_unsuffixed(secs_per);
                quote! { #secs / #secs_per }
            }
        };
    }
}

/// Why an ingress rejects a duration or a count, in the order it checks.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Rejection {
    /// The duration is no whole number of the unit.
    NotWhole,
    /// The duration holds more units than a `u64` counts.
    TooLong,
    /// The domain rejects the count.
    Invalid,
}

impl Rejection {
    /// The variant of `error = Name` that reports it.
    fn variant(self) -> Ident {
        let name = match self {
            Self::NotWhole => "NotWhole",
            Self::TooLong => "TooLong",
            Self::Invalid => "Invalid",
        };
        return format_ident!("{name}");
    }

    /// Its context is the rejected count, else the `Duration`'s `Debug`.
    fn counted(self) -> bool {
        return self == Self::Invalid;
    }
}

/// A `with`/`without` flag of `duration`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DurationFlag {
    Display,
    DomainConsts,
    FromStr,
    LitMacro,
    MathAdd,
    MathDiv,
    MathMul,
    MathSub,
    Rt,
    Serde,
}

impl Flag for DurationFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::off(Self::Display, "display"),
        FlagRow::on(Self::DomainConsts, "domain_consts"),
        FlagRow::off(Self::FromStr, "from_str"),
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::off(Self::MathAdd, "math_add"),
        FlagRow::off(Self::MathDiv, "math_div"),
        FlagRow::off(Self::MathMul, "math_mul"),
        FlagRow::off(Self::MathSub, "math_sub"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <DurationFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};

/// What a duration item may write itself, with the flag of typekin's own:
/// nothing, every trait it derives is typekin's.
const ITEM_ATTRS: [(zz::ItemAttr, DurationFlag); 0] = [];

/// The flag and the panic of a `MathOp` (`zz_methods_duration`).
impl MathOp {
    fn flag(self) -> DurationFlag {
        return match self {
            Self::Add => DurationFlag::MathAdd,
            Self::Sub => DurationFlag::MathSub,
            Self::Mul => DurationFlag::MathMul,
            Self::Div => DurationFlag::MathDiv,
        };
    }

    /// What its regular form panics with where the count operation has no
    /// result: overflow, or division by zero.
    fn failure(self) -> Failure {
        return match self {
            Self::Add | Self::Sub | Self::Mul => Failure::Overflow,
            Self::Div => Failure::Arithmetic,
        };
    }
}

/// A name a duration generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum DurationName {
    /// `__Seal`: the friend protocol's seal, converting into a `Duration`.
    SealTrait,
    /// `__Make`: friends `of` builds from.
    MakeTrait,
    /// `__Rel`: friends the type compares with.
    RelTrait,
    /// `__Token`: the protocol's seal under `with = rt` (ADR 0038).
    Token,
    /// `conv_{type}`: the seal's conversion.
    Conversion,
    /// `of`: construction from a `Make` friend.
    OfFn,
    /// `try_of`: construction from a `Make` friend reporting a rejection.
    TryOfFn,
    /// `count`: the count of units.
    CountFn,
    /// `raw`: the `Duration`, under this name on every duration.
    RawFn,
    /// `try_from_count`: validated construction from a count.
    TryFromCountFn,
    /// `try_make`: validated construction from a `Duration`.
    TryMakeFn,
    /// `from_count_clamped`: construction from a count clamped into the
    /// domain.
    FromCountClampedFn,
    /// `MIN`: the duration of the least valid count.
    MinConst,
    /// `MAX`: the duration of the greatest valid count.
    MaxConst,
    /// `DOMAIN`: the domain as written, in counts.
    DomainConst,
    /// `checked_{op}`: an operation's checked form.
    CheckedFn(MathOp),
    /// `_or_panic`: validation of a friend's `Duration` that panics.
    OrPanic,
    /// `_count_or_panic`: validation of an operation's count that panics.
    CountOrPanic,
    /// `error = Name`: the error of fallible results. Only a chosen name is
    /// generated.
    Error,
    /// `{Type}ParseError`: `FromStr::Err` under `error = Name`.
    ParseError,
    /// `{Type}CountError`: `try_from_count`'s error under `error = Name`,
    /// which carries at most the count, so its `Result` keeps the size of
    /// `Result<Self, u64>`.
    CountError,
    /// `{type}_serde`: the Serde `with` module for plain `Duration` fields.
    SerdeModule,
    /// `option`: its submodule for `Option<Duration>` fields.
    SerdeOption,
    /// `checked`: the module's validation of a `Duration` it serializes.
    SerdeChecked,
}

impl NameKey for DurationName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        let snake = snake_case_of(&owner.to_string());
        return match self {
            Self::SealTrait => "__Seal".to_string(),
            Self::MakeTrait => format!("__{}", Capability::Make.name()),
            Self::RelTrait => format!("__{}", Capability::Rel.name()),
            Self::Conversion => format!("conv_{snake}"),
            Self::Token => "__Token".to_string(),
            Self::OfFn => "of".to_string(),
            Self::TryOfFn => "try_of".to_string(),
            Self::CountFn => "count".to_string(),
            Self::RawFn => "raw".to_string(),
            Self::TryFromCountFn => "try_from_count".to_string(),
            Self::TryMakeFn => "try_make".to_string(),
            Self::FromCountClampedFn => "from_count_clamped".to_string(),
            Self::MinConst => "MIN".to_string(),
            Self::MaxConst => "MAX".to_string(),
            Self::DomainConst => "DOMAIN".to_string(),
            Self::CheckedFn(op) => format!("checked_{}", op.name()),
            Self::OrPanic => "_or_panic".to_string(),
            Self::CountOrPanic => "_count_or_panic".to_string(),
            Self::Error => format!("{}Error", owner.unraw()),
            Self::ParseError => format!("{}ParseError", owner.unraw()),
            Self::CountError => format!("{}CountError", owner.unraw()),
            Self::SerdeModule => format!("{snake}_serde"),
            Self::SerdeOption => "option".to_string(),
            Self::SerdeChecked => "checked".to_string(),
        };
    }
}

/// Duration friends: `Make` (`of`) and `Rel` (comparison), each converting
/// into a `Duration`.
const FRIENDS: CapabilityPolicy = CapabilityPolicy {
    accepts: &[
        Capability::Make,
        Capability::Rel,
    ],
    defaults: &[],
    implies: &[],
    rejects: &[],
    unknown: "unknown duration capability; duration friends are `Make` or \
        `Rel`",
    empty: "a duration friend without capabilities generates nothing; \
        declare `-> Make`, `-> Rel`, or both",
    typekin: Some("`typekin` friends need an integer or text target"),
    via: Some(VIA_TARGET),
};

/// The paths a duration's field may name its type by.
const DURATION_PATHS: [&[&str]; 3] = [
    &["Duration"],
    &[
        "core",
        "time",
        "Duration",
    ],
    &[
        "std",
        "time",
        "Duration",
    ],
];

/// `path` names `Duration`: bare, or by its `core` or `std` path.
fn is_duration(path: &Path) -> bool {
    let segments = path.segments.iter().collect::<Vec<_>>();
    if segments.iter().any(|it| !it.arguments.is_none()) {
        return false;
    }
    return DURATION_PATHS.iter().any(|names| {
        return names.len() == segments.len()
            && (names.len() > 1 || path.leading_colon.is_none())
            && names
                .iter()
                .zip(&segments)
                .all(|(name, it)| it.ident == name);
    });
}

#[derive(Clone, Default)]
pub(crate) struct Cfg {
    /// `unit = ...`, required.
    unit: Option<(Unit, Span)>,
    /// `domain = ...` over the count, a `u64`.
    validation: ValidationCfg,
    /// No `domain` is written: `validation` holds the implicit
    /// `..=max_count` of `mins` and `hours`, or nothing. `MIN`, `MAX`, and
    /// `DOMAIN` publish a written domain only.
    unwritten: bool,
    konst: Konst,
    settings: FlagSettings<DurationFlag>,
    flags: Flags<DurationFlag>,
    friends: BTreeSet<Friend>,
    hide_in: HideIn,
    /// `error = Name`.
    error: zz::ErrorChoice,
    /// `noun = "..."` and `message = "..."`.
    wording: zz::Wording,
    /// `lit_name` and `lit_path`.
    lit: LitCfg,
    /// The runtime of `with = rt`, at `rt_path = PATH` or `::typekin::rt`.
    rt: Option<Rt>,
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter
            .debug_struct("DurationCfg")
            .field("unit", &self.unit.map(|(unit, _)| unit))
            .field("validation", &self.validation)
            .field("konst", &self.konst)
            .field("flags", &self.flags)
            .field("friends", &self.friends)
            .finish();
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
        let mut rt_path = None;

        zz::parse_inner(input, zz::Site::Duration, |key, rest| {
            match key {
                Key::Unit => this.unit = Some(zz::parse_spanned_choice(rest)?),
                Key::Domain => this.validation.domain = Some(rest.parse()?),
                Key::Konst => this.konst = rest.parse()?,
                Key::Error => this.error = zz::parse_error(rest)?,
                Key::Noun | Key::Message => {
                    return this.wording.parse_attr(key, rest);
                }
                Key::Friend => this.friends = parse_friends(rest)?,
                Key::LitName | Key::LitPath => {
                    return this.lit.parse_attr(key, rest);
                }
                Key::RtPath => rt_path = Some(rest.parse::<Path>()?),
                Key::With => this.settings.parse(rest, true)?,
                Key::Without => this.settings.parse(rest, false)?,
                _ => return Ok(false),
            }
            return Ok(true);
        })?;
        if this.unit.is_none() {
            return Span::call_site().fail(format!(
                "`duration` needs `unit = ...`: {}",
                zz::expected_choice::<Unit>()
            ));
        }
        this.settings.apply(&mut this.flags);
        this.rt = Rt::of(this.flags.has(DurationFlag::Rt), rt_path.as_ref())?;

        return Ok(this);
    }
}

/// `friend = ...`: every friend is another type.
fn parse_friends(input: ParseStream) -> syn::Result<BTreeSet<Friend>> {
    let friends = FRIENDS.parse_list(input)?;
    for friend in &friends {
        let path = friend.ty.path();
        if path.is_ident("Self") {
            return path.fail(
                "a duration always compares with itself and builds from \
                itself; remove the friend",
            );
        }
    }
    return Ok(friends);
}

impl Cfg {
    fn unit(&self) -> Unit {
        let (unit, _) = self.unit.expect("`Cfg::parse` requires a unit");
        return unit;
    }

    /// Inherent value functions (`count`, `try_make`, `checked_add`, …).
    fn konst_value(&self) -> bool {
        return self.konst != Konst::None;
    }

    /// Trait impls (operators, `From`, the friend protocol): `nightly`.
    fn konst_trait(&self) -> bool {
        return self.konst == Konst::Nightly;
    }

    fn has(
        &self,
        flag: DurationFlag,
    ) -> bool {
        return self.flags.has(flag);
    }

    /// The math operations opted into, in `MathOp` order.
    fn math(&self) -> impl Iterator<Item = MathOp> + '_ {
        return MathOp::items().filter(|it| self.has(it.flag()));
    }

    /// Types the domain for the count and, for `mins` and `hours`, checks
    /// that it admits no count a `Duration` cannot hold. Without a domain,
    /// those units validate `..=max_count`; the others validate nothing.
    fn resolve(
        &mut self,
        ty: &Ident,
    ) -> syn::Result<()> {
        let (unit, span) = self.unit.expect("`Cfg::parse` requires a unit");
        let max = unit.max_count();
        self.unwritten = self.validation.domain.is_none();
        if self.unwritten && max < u64::MAX {
            let max = Literal::u64_unsuffixed(max);
            self.validation.domain =
                Some(syn::parse2::<Domain>(quote_spanned! { span=> ..=#max })?);
        }
        self.validation
            .resolve(Num::Int(N::U064), MathProvider::Core)?;
        if max == u64::MAX {
            return Ok(());
        }

        let domain = self.validation.domain.as_ref().expect("resolved above");
        return match self.validation.hull(N::U064, Width::W64) {
            Ok(Some((_, Int::NonNegative(highest))))
                if highest <= max.into() =>
            {
                Ok(())
            }
            Ok(None) => Ok(()),
            Ok(Some(_)) => domain.span.fail(format!(
                "the domain admits more {unit} than a Duration holds, \
                {max}; bound it with `..={max}`",
                unit = unit.name(),
            )),
            Err(opaque) => domain.span.fail(format!(
                "a Duration holds at most {max} {unit}, and typekin cannot \
                bound this domain: {}",
                Opaque::describe(&opaque, &ty.unraw().to_string()),
                unit = unit.name(),
            )),
        };
    }

    /// Whether the literal macro is generated: it evaluates
    /// `try_from_count` in a `const`, so it needs `konst`; by default it is
    /// generated exactly when the count is validated.
    fn lit_macro(&self) -> syn::Result<bool> {
        let konst = self.konst_value();
        return self.lit.resolve(
            self.settings.flag(DurationFlag::LitMacro),
            konst,
            "`lit_macro` needs a const `try_from_count`; remove `konst = \
            none` or add `without = lit_macro`",
            konst && self.validation.has_validation(),
        );
    }

    /// Whether the count is validated: a `domain`, or the implicit bound of
    /// `mins` and `hours`.
    fn validates(&self) -> bool {
        return self.validation.has_validation();
    }

    /// The rejections an ingress from a `Duration` can report, in order.
    fn rejections(&self) -> Vec<Rejection> {
        let unit = self.unit();
        return [
            (unit.fractions(), Rejection::NotWhole),
            (unit.overflows(), Rejection::TooLong),
            (self.validates(), Rejection::Invalid),
        ]
        .into_iter()
        .filter_map(|(on, it)| on.then_some(it))
        .collect();
    }
}

struct DurationMaker {
    item: ItemStruct,
    ty: Ident,
    unit: Unit,
    cfg: Cfg,
    names: ResolvedNames<DurationName>,
    messages: zz::Messages,
}

impl DurationMaker {
    fn new(
        item: ItemStruct,
        mut cfg: Cfg,
    ) -> syn::Result<Self> {
        reject_generics(
            &item.generics,
            "duration does not support generic structs",
        )?;
        check_field(&item)?;
        zz::check_attributes(
            &item,
            &zz::LINT_ATTRIBUTES,
            &ITEM_ATTRS,
            cfg.flags,
        )?;
        for friend in &cfg.friends {
            if friend.ty.path().is_ident(&item.ident) {
                return friend.ty.path().fail(
                    "a duration always compares with itself and builds from \
                    itself; remove the friend",
                );
            }
        }
        cfg.resolve(&item.ident)?;

        let mut names = Names::default();
        if let Some(name) = cfg.error.named() {
            names.choose(DurationName::Error, name.clone());
        }
        let names = names.resolve(item.ident.clone());
        let unit = cfg.unit();
        let messages = zz::Messages::new(
            &item.ident,
            cfg.validation.verdict(),
            zz::Messages::raw_syntax(Num::Int(N::U064)),
            &cfg.wording,
        )
        .valuing(unit.name());

        return Ok(Self {
            ty: item.ident.clone(),
            item,
            unit,
            cfg,
            names,
            messages,
        });
    }

    /// The static message of `rejection` (ADR 0007): the ingress message
    /// for the count, `{Type}: duration not a whole number of {unit}`, or
    /// `{Type}: duration longer than u64::MAX {unit}`; `message = ".."`
    /// replaces each, as it replaces every ingress rejection.
    fn message(
        &self,
        rejection: Rejection,
    ) -> String {
        let unit = self.unit.name();
        let verdict = match rejection {
            Rejection::Invalid => return self.messages.panic(Failure::Value),
            Rejection::NotWhole => format!("not a whole number of {unit}"),
            Rejection::TooLong => format!("longer than u64::MAX {unit}"),
        };
        return self.messages.rejection(Failure::Duration, &verdict);
    }

    /// `message` and `: `, which the context follows.
    fn head(
        &self,
        rejection: Rejection,
    ) -> String {
        return format!("{}: ", self.message(rejection));
    }

    /// `message(rejection)`, then `: ` and the context: the rejected
    /// `count`, else the `Debug` form of the rejected `value`.
    fn context(
        &self,
        rejection: Rejection,
        count: &TokenStream,
        value: &TokenStream,
    ) -> TokenStream {
        let head = self.head(rejection);
        return match rejection.counted() {
            true => quote! { ::core::format_args!("{}{}", #head, #count) },
            false => quote! { ::core::format_args!("{}{:?}", #head, #value) },
        };
    }

    /// The count's validation over `count`.
    fn validation(
        &self,
        count: &TokenStream,
    ) -> zz::Validation {
        return self.cfg.validation.emit(count);
    }

    /// The error of `error = Name`, else `None`.
    fn error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        return Some(self.names.get(DurationName::Error));
    }

    /// The error a `rejection` returns: the rejected `count` or `value`, or
    /// the variant of `error = Name` holding it.
    fn error_value(
        &self,
        rejection: Rejection,
        count: &TokenStream,
        value: &TokenStream,
    ) -> TokenStream {
        let rejected = match rejection.counted() {
            true => count,
            false => value,
        };
        return match self.error_name() {
            Some(name) => {
                let variant = rejection.variant();
                quote! { #name::#variant(#rejected) }
            }
            None => quote! { #rejected },
        };
    }

    /// Statements binding `count`, the count of the `Duration` `value`
    /// (secs and nanos bound first), or running `fail(rejection)`, a
    /// diverging statement, at the first rejection: not a whole number of
    /// units, more units than a `u64` counts, then the domain.
    fn checks(
        &self,
        value: &TokenStream,
        fail: impl Fn(Rejection) -> TokenStream,
    ) -> TokenStream {
        let secs = quote! { secs };
        let nanos = quote! { nanos };
        let count = quote! { __count };
        let not_whole = fail(Rejection::NotWhole);
        let counted = match self.unit.scale() {
            Scale::Sub(nanos_per) => {
                let too_long = fail(Rejection::TooLong);
                let per_sec =
                    Literal::u64_unsuffixed((NANOS_PER_SEC / nanos_per).into());
                let whole = match nanos_per {
                    1 => quote! { #nanos as ::core::primitive::u64 },
                    _ => {
                        let nanos_per = Literal::u32_unsuffixed(nanos_per);
                        quote! { (#nanos / #nanos_per) as ::core::primitive::u64 }
                    }
                };
                let fraction = (nanos_per != 1).then(|| {
                    let nanos_per = Literal::u32_unsuffixed(nanos_per);
                    return quote! {
                        if #nanos % #nanos_per != 0 {
                            #not_whole
                        }
                    };
                });
                quote! {
                    #fraction
                    let #count = match ::core::primitive::u64::checked_mul(#secs, #per_sec) {
                        ::core::option::Option::Some(__scaled) => {
                            match ::core::primitive::u64::checked_add(__scaled, #whole) {
                                ::core::option::Option::Some(__it) => __it,
                                ::core::option::Option::None => {
                                    #too_long
                                }
                            }
                        }
                        ::core::option::Option::None => {
                            #too_long
                        }
                    };
                }
            }
            Scale::Whole(1) => quote! {
                if #nanos != 0 {
                    #not_whole
                }
                let #count = #secs;
            },
            Scale::Whole(secs_per) => {
                let secs_per = Literal::u64_unsuffixed(secs_per);
                quote! {
                    if #nanos != 0 || #secs % #secs_per != 0 {
                        #not_whole
                    }
                    let #count = #secs / #secs_per;
                }
            }
        };
        let validation = self.validation(&count);
        let invalid = validation.checks().then(|| {
            let invalid = fail(Rejection::Invalid);
            return quote! {
                if !(#validation) {
                    #invalid
                }
            };
        });
        return quote! {
            let #secs = ::core::time::Duration::as_secs(&#value);
            let #nanos = ::core::time::Duration::subsec_nanos(&#value);
            #counted
            #invalid
        };
    }

    /// `try_from_count`'s error and `try_make`'s: the count and the
    /// `Duration`, or `{Type}CountError` and `Name` under `error = Name`.
    fn errors(&self) -> (TokenStream, TokenStream) {
        return match self.error_name() {
            Some(name) => {
                let count_error = self.names.get(DurationName::CountError);
                (quote! { #count_error }, quote! { #name })
            }
            None => (
                quote! { ::core::primitive::u64 },
                quote! { ::core::time::Duration },
            ),
        };
    }

    /// `try_from_count`'s body over `count`, which the runtime's
    /// `UnitDuration::try_from_count` shares.
    fn try_from_count_body(&self) -> TokenStream {
        let count = quote! { __count };
        let built = self.unit.duration_of(&count);
        let invalid_count = match self.error_name() {
            Some(_) => {
                let (count_error, _) = self.errors();
                let variant = Rejection::Invalid.variant();
                quote! { #count_error::#variant(#count) }
            }
            None => quote! { #count },
        };
        return self.validation(&count).construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(invalid_count),
            quote! { Self(#built) },
        );
    }

    /// `try_make`'s body over `value`, which the runtime's `try_construct`
    /// shares.
    fn try_make_body(&self) -> TokenStream {
        let count = quote! { __count };
        let value = quote! { __value };
        let checks = self.checks(&value, |rejection| {
            // Without `error = Name`, `try_make` returns the `Duration`
            // whatever rejected it.
            let error = match self.cfg.error.named() {
                Some(_) => self.error_value(rejection, &count, &value),
                None => value.clone(),
            };
            return quote! { return ::core::result::Result::Err(#error); };
        });
        return quote! {
            #checks
            return ::core::result::Result::Ok(Self(__value));
        };
    }

    /// `count`, `raw`, `try_from_count`, and `try_make`.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let konst = Konst::konst(self.cfg.konst_value());
        let count_fn = self.names.get(DurationName::CountFn);
        let raw_fn = self.names.get(DurationName::RawFn);
        let try_from_count = self.names.get(DurationName::TryFromCountFn);
        let try_make = self.names.get(DurationName::TryMakeFn);
        let unit = self.unit.name();
        let stored = self.unit.count_of_valid(&quote! { self.0 });
        let (count_error, duration_error) = self.errors();
        let from_count = self.try_from_count_body();
        let try_make_body = self.try_make_body();
        let count_doc = format!(" The number of {unit} this duration holds.");
        let try_from_count_doc = format!(
            " The duration of `__count` {unit}, when the domain admits the \
            count."
        );
        let try_make_doc = format!(
            " `__value`, when it is a whole number of {unit} the domain \
            admits; it is never rounded."
        );
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);

        return quote! {
            impl #ty {
                #[doc = #count_doc]
                #must_use
                #[inline(always)]
                pub #konst fn #count_fn(self) -> ::core::primitive::u64 {
                    return #stored;
                }

                /// The `Duration`.
                #must_use
                #[inline(always)]
                pub #konst fn #raw_fn(self) -> ::core::time::Duration {
                    return self.0;
                }

                #[doc = #try_from_count_doc]
                #[inline(always)]
                pub #konst fn #try_from_count(
                    __count: ::core::primitive::u64,
                ) -> ::core::result::Result<Self, #count_error> {
                    #from_count
                }

                #[doc = #try_make_doc]
                #[inline(always)]
                pub #konst fn #try_make(
                    __value: ::core::time::Duration,
                ) -> ::core::result::Result<Self, #duration_error> {
                    #try_make_body
                }
            }
        };
    }

    /// `DOMAIN`, the written domain in counts, and `MIN` and `MAX`, the
    /// durations of the least and the greatest valid count, built without
    /// validation (ADR 0035); `None` where the flag is off or, by default,
    /// no domain is written (the implicit bound of `mins` and `hours`
    /// publishes nothing). Where the domain has no form the flag is an
    /// error, as integral's is; an explicit `with = domain_consts` is also
    /// one without a written domain.
    fn domain_consts(&self) -> syn::Result<Option<DomainConsts>> {
        let flag = DurationFlag::DomainConsts;
        if !self.cfg.has(flag) {
            return Ok(None);
        }
        let explicit = match self.cfg.settings.flag(flag) {
            Some((true, span)) => Some(span),
            _ => None,
        };
        if self.cfg.unwritten {
            return match explicit {
                Some(span) => span.fail(DomainConsts::NO_DOMAIN),
                None => Ok(None),
            };
        }

        let validation = &self.cfg.validation;
        let mut hulls = [None; Width::COUNT];
        for width in Width::ALL {
            hulls[width.index()] = match validation.hull(N::U064, width) {
                Ok(hull) => hull,
                Err(why) => return self.domain_consts_error(&why, explicit),
            };
        }
        return Ok(Some(DomainConsts::new(
            validation.domain_text(),
            hulls,
            |count| self.of_count(count_of(count)),
        )));
    }

    /// `MIN` and `MAX` cannot be found: at an explicit `with`, else at the
    /// domain.
    fn domain_consts_error<T>(
        &self,
        why: &Opaque,
        explicit: Option<Span>,
    ) -> syn::Result<T> {
        let message = DomainConsts::refusal(&why.cause(), explicit.is_some());
        return match explicit {
            Some(span) => span.fail(message),
            None => self.cfg.validation.fail_at(message),
        };
    }

    /// `Self` of a valid `count`, built without validation.
    fn of_count(
        &self,
        count: u64,
    ) -> TokenStream {
        let count = Literal::u64_unsuffixed(count);
        let built = self.unit.duration_of(&quote! { #count });
        return quote! { Self(#built) };
    }

    /// `from_count_clamped(count) -> Self` (ADR 0035): `count` clamped
    /// into the domain, built without validation behind a `debug_assert!`,
    /// at each pointer width where the domain is one interval. Without a
    /// written domain it clamps to the implicit bound of `mins` and
    /// `hours`, and to nothing for the other units. Where the domain is no
    /// interval there is none.
    fn make_from_count_clamped(&self) -> syn::Result<TokenStream> {
        let name = self.names.get(DurationName::FromCountClampedFn);
        let Ok(hulls) = self.count_hulls()
        else {
            return Ok(TokenStream::new());
        };
        let konst = Konst::konst(self.cfg.konst_value());
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        let doc = self.clamped_doc();
        let proof = (!self.cfg.unwritten).then(|| {
            return quote! {
                #[doc = ""]
                #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            };
        });
        let count = quote! { __count };
        let built = self.unit.duration_of(&count);
        let construct = self.validation(&count).construct(
            zz::Check::DebugOnly(CLAMP_VIOLATED),
            zz::OnInvalid::Panic(CLAMP_VIOLATED.to_string()),
            quote! { Self(#built) },
        );
        return Ok(by_width_grouped(hulls)
            .into_iter()
            .map(|(cfg, (least, greatest))| {
                let below = (least > 0).then(|| {
                    let least = Literal::u64_unsuffixed(least);
                    return quote! {
                        if #count < #least {
                            #least
                        }
                        else
                    };
                });
                let above = (greatest < u64::MAX).then(|| {
                    let greatest = Literal::u64_unsuffixed(greatest);
                    return quote! {
                        if #count > #greatest {
                            #greatest
                        }
                        else
                    };
                });
                let clamp = (below.is_some() || above.is_some()).then(|| {
                    return quote! {
                        let #count = #below #above {
                            #count
                        };
                    };
                });
                return quote! {
                    #cfg
                    #[doc = #doc]
                    #proof
                    #must_use
                    #[inline(always)]
                    pub #konst fn #name(#count: ::core::primitive::u64) -> Self {
                        #clamp
                        #construct
                    }
                };
            })
            .collect());
    }

    /// The least and the greatest valid count at each pointer width, where
    /// the domain is one interval; every count without validation.
    fn count_hulls(&self) -> Result<[(u64, u64); Width::COUNT], String> {
        let hulls = self.cfg.validation.interval_hulls(N::U064, None)?;
        return Ok(hulls.map(|(least, greatest)| {
            return (count_of(least), count_of(greatest));
        }));
    }

    /// `from_count_clamped`'s documentation: what it clamps into.
    fn clamped_doc(&self) -> String {
        let unit = self.unit.name();
        if !self.cfg.unwritten {
            return format!(
                " The duration of `__count` {unit} clamped into the domain \
                `{}`: `__count` itself where it is valid, else the nearer end.",
                self.cfg.validation.domain_text(),
            );
        }
        return match self.unit.max_count() {
            u64::MAX => format!(" The duration of `__count` {unit}."),
            max => format!(
                " The duration of `__count` {unit}, at most {max}, the most a \
                `Duration` holds."
            ),
        };
    }

    /// `DOMAIN`, `MIN`, `MAX`, and `from_count_clamped`.
    fn make_bounds(
        &self,
        consts: Option<&DomainConsts>,
    ) -> syn::Result<TokenStream> {
        let constants = consts.map(|consts| {
            return consts.inherent(
                &self.names.get(DurationName::DomainConst),
                &self.names.get(DurationName::MinConst),
                &self.names.get(DurationName::MaxConst),
            );
        });
        let clamped = self.make_from_count_clamped()?;
        if constants.is_none() && clamped.is_empty() {
            return Ok(TokenStream::new());
        }
        let ty = &self.ty;
        return Ok(quote! {
            impl #ty {
                #constants
                #clamped
            }
        });
    }

    /// Under `rt`, the runtime's traits: `Typekin`, whose `try_construct`
    /// is `try_make`'s body, and `UnitDuration`, whose `count` and
    /// `try_from_count` are the inherent bodies and whose defaults are the
    /// `checked_*` operations; `const impl` under `konst = nightly`.
    fn make_rt(
        &self,
        consts: Option<&DomainConsts>,
    ) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let konst = Konst::konst(self.cfg.konst_trait());
        let (count_error, duration_error) = self.errors();
        let try_make = self.try_make_body();
        let parts = BaseParts {
            raw: quote! { ::core::time::Duration },
            error: duration_error,
            try_construct: (
                None,
                quote! {
                    let __value = __it;
                    #try_make
                },
            ),
            raw_body: quote! { return self.0; },
        };
        let base = rt.base_items(parts, &self.messages);
        let typekin = rt.item("Typekin");
        let unit_duration = rt.item("UnitDuration");
        let stored = self.unit.count_of_valid(&quote! { self.0 });
        let from_count = self.try_from_count_body();
        let bounded = consts.map(|consts| {
            return rt.bounded(consts, |path, items| {
                return quote! {
                    impl #path for #ty {
                        #items
                    }
                };
            });
        });
        return quote! {
            #konst impl #typekin for #ty {
                #base
            }

            #bounded

            #konst impl #unit_duration for #ty {
                type CountError = #count_error;

                #[inline(always)]
                fn count(self) -> ::core::primitive::u64 {
                    return #stored;
                }

                #[inline(always)]
                fn try_from_count(
                    __count: ::core::primitive::u64,
                ) -> ::core::result::Result<Self, #count_error> {
                    #from_count
                }
            }
        };
    }

    /// `_or_panic` for friends' `make` and `_count_or_panic` for operators:
    /// validation that panics with the rejection's static message.
    fn make_or_panic(&self) -> TokenStream {
        let ty = &self.ty;
        let count = quote! { __count };
        let value = quote! { __value };
        let or_panic = self.makes().then(|| {
            let name = self.names.get(DurationName::OrPanic);
            let konst = Konst::konst(self.cfg.konst_trait());
            let checks = self.checks(&value, |rejection| {
                let panic = zz::panic_with(&self.message(rejection));
                return quote! { #panic; };
            });
            return quote! {
                #[inline(always)]
                #[track_caller]
                #konst fn #name(
                    __value: ::core::time::Duration,
                ) -> Self {
                    #checks
                    return Self(__value);
                }
            };
        });
        let count_or_panic = self.cfg.math().next().is_some().then(|| {
            let name = self.names.get(DurationName::CountOrPanic);
            let konst = Konst::konst(self.cfg.konst_trait());
            let built = self.unit.duration_of(&count);
            let made = self.validation(&count).construct(
                zz::Check::Validate,
                zz::OnInvalid::Panic(self.message(Rejection::Invalid)),
                quote! { Self(#built) },
            );
            let FnAttrs { track_caller, .. } =
                FnAttrs::of(self.validation(&count).checks(), Output::Unmarked);
            return quote! {
                #[inline(always)]
                #track_caller
                #konst fn #name(__count: ::core::primitive::u64) -> Self {
                    #made
                }
            };
        });
        if or_panic.is_none() && count_or_panic.is_none() {
            return TokenStream::new();
        }
        return quote! {
            impl #ty {
                #or_panic
                #count_or_panic
            }
        };
    }

    /// `From<Self> for Duration`.
    fn make_conversions(&self) -> TokenStream {
        let ty = &self.ty;
        let konst = Konst::konst(self.cfg.konst_trait());
        return quote! {
            #konst impl ::core::convert::From<#ty> for ::core::time::Duration {
                #[inline(always)]
                fn from(__value: #ty) -> Self {
                    return __value.0;
                }
            }
        };
    }

    /// Each opted-in operation: the operator and its assignment, which
    /// panic where the count operation has no result or the domain rejects
    /// its result (`sequential`'s checked arithmetic), and `checked_{op}`,
    /// which returns `None` there.
    fn make_math(&self) -> TokenStream {
        return self.cfg.math().map(|op| self.make_op(op)).collect();
    }

    fn make_op(
        &self,
        op: MathOp,
    ) -> TokenStream {
        let ty = &self.ty;
        let count_fn = self.names.get(DurationName::CountFn);
        let try_from_count = self.names.get(DurationName::TryFromCountFn);
        let count_or_panic = self.names.get(DurationName::CountOrPanic);
        let checked = self.names.get(DurationName::CheckedFn(op));
        let operator = op.operator();
        let assign = format_ident!("{operator}Assign");
        let method = format_ident!("{}", op.name());
        let assign_method = format_ident!("{}_assign", op.name());
        let rhs_ty = op.rhs_ty();
        let count = quote! { Self::#count_fn };
        let no_result = zz::fail_on_none(
            op.computed(&count),
            &self.messages.panic(op.failure()),
        );
        let konst_trait = Konst::konst(self.cfg.konst_trait());
        let konst_value = Konst::konst(self.cfg.konst_value());
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        // Under `rt`, the runtime's `UnitDuration` has every checked form.
        let checked = self.cfg.rt.as_ref().is_none().then(|| {
            let doc = op.checked_doc();
            let body =
                op.checked_body(&count, &quote! { Self::#try_from_count });
            return quote! {
                impl #ty {
                    #[doc = #doc]
                    #must_use
                    #[inline(always)]
                    pub #konst_value fn #checked(
                        self,
                        __rhs: #rhs_ty,
                    ) -> ::core::option::Option<Self> {
                        #body
                    }
                }
            };
        });

        return quote! {
            #konst_trait impl ::core::ops::#operator<#rhs_ty> for #ty {
                type Output = Self;

                #[inline(always)]
                #[track_caller]
                fn #method(self, __rhs: #rhs_ty) -> Self {
                    let __count = #no_result;
                    return Self::#count_or_panic(__count);
                }
            }

            #konst_trait impl ::core::ops::#assign<#rhs_ty> for #ty {
                #[inline(always)]
                #[track_caller]
                fn #assign_method(&mut self, __rhs: #rhs_ty) {
                    *self = <Self as ::core::ops::#operator<#rhs_ty>>::#method(
                        *self,
                        __rhs,
                    );
                }
            }

            #checked
        };
    }

    /// Whether a friend holds `Make`, so `of` is generated.
    fn makes(&self) -> bool {
        return any_friend_has(&self.cfg.friends, Capability::Make);
    }

    /// The friend protocol (`Seal`, `Make`, `Rel`), `of` and `try_of`, and
    /// the `Rel` comparisons.
    fn make_friendship(&self) -> TokenStream {
        if self.cfg.friends.is_empty() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let or_panic = self.names.get(DurationName::OrPanic);
        let try_make = self.names.get(DurationName::TryMakeFn);
        let (_, error) = self.errors();
        let capabilities = [
            (Capability::Make, DurationName::MakeTrait),
            (Capability::Rel, DurationName::RelTrait),
        ]
        .into_iter()
        .filter(|(it, _)| any_friend_has(&self.cfg.friends, *it))
        .map(|(capability, name)| ProtocolCapability {
            capability,
            name: self.names.get(name),
        })
        .collect();
        let friends = self
            .cfg
            .friends
            .iter()
            .map(|friend| self.protocol_friend(friend))
            .collect();
        let protocol = emit_protocol(Protocol {
            target: quote! { #ty },
            generics: syn::Generics::default(),
            relation: syn::parse_quote! { ::core::time::Duration },
            seal: self.names.get(DurationName::SealTrait),
            conversion: self.names.get(DurationName::Conversion),
            capabilities,
            friends,
            emit_seal: true,
            target_conversion: None,
            construction: Some(Construction {
                or_panic: quote! { #ty::#or_panic },
                reporting: Reporting::Beside(quote! { #ty::#try_make }),
                error: Some(error),
            }),
            konst: self.cfg.konst_trait(),
            runtime: self.runtime(),
        });
        let of = self.make_of();
        let comparisons = self.make_rel();

        return quote! {
            #protocol
            #of
            #comparisons
        };
    }

    /// One friend of the protocol: its conversion into a `Duration` and its
    /// capability traits.
    fn protocol_friend(
        &self,
        friend: &Friend,
    ) -> ProtocolFriend {
        let capabilities = friend
            .capabilities
            .iter()
            .map(|written| {
                let capability = Capability::of(written)
                    .expect("duration capabilities are validated");
                let key = match capability {
                    Capability::Make => DurationName::MakeTrait,
                    _ => DurationName::RelTrait,
                };
                let mut name = self.names.get(key);
                name.set_span(written.span());
                return (name, capability);
            })
            .collect::<BTreeMap<_, _>>();
        let path = friend.ty.path();
        let value = match &friend.conv {
            Some(conv) => quote! { #conv(self) },
            None => quote! {
                ::core::convert::Into::<::core::time::Duration>::into(self)
            },
        };
        return ProtocolFriend {
            ty: syn::parse_quote! { #path },
            capabilities,
            conversion: Some(quote! { return #value; }),
            seal_cfg: TokenStream::new(),
            capability_cfgs: BTreeMap::new(),
            doc: None,
            make_with: None,
            try_make_with: TryMakeWith::Target,
            make_panics: true,
            try_make_panics: false,
            rescale: None,
            narrow: None,
        };
    }

    /// `of` and `try_of`, over the `Make` friends.
    fn make_of(&self) -> TokenStream {
        if !self.makes() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let is_konst = self.cfg.konst_trait();
        let konst = Konst::konst(is_konst);
        let (make, try_make) = match self.runtime() {
            Some(runtime) => {
                (runtime.path("Make", ty), runtime.path("TryMake", ty))
            }
            None => {
                let make = self.names.get(DurationName::MakeTrait);
                (quote! { #make }, quote! { #make })
            }
        };
        let of = self.names.get(DurationName::OfFn);
        let try_of = self.names.get(DurationName::TryOfFn);
        let (_, error) = self.errors();
        let bound = Konst::bound(is_konst, make.clone());
        let try_bound = Konst::bound(is_konst, try_make.clone());
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(true, Output::Value);

        return quote! {
            impl #ty {
                /// The duration of a `Make` friend; panics where it is no
                /// whole number of units the domain admits.
                #must_use
                #[inline(always)]
                #track_caller
                #[allow(private_bounds)]
                pub #konst fn #of<__T>(__it: __T) -> Self
                where
                    __T: #bound,
                {
                    return <__T as #make>::make(__it);
                }

                /// The duration of a `Make` friend, when it is a whole
                /// number of units the domain admits; `try_make`'s error
                /// otherwise.
                #[inline(always)]
                #[allow(private_bounds)]
                pub #konst fn #try_of<__T>(
                    __it: __T,
                ) -> ::core::result::Result<Self, #error>
                where
                    __T: #try_bound,
                {
                    return <__T as #try_make>::try_make(__it);
                }
            }
        };
    }

    /// The protocol under `with = rt`: the runtime's traits under the
    /// item's token (ADR 0038).
    fn runtime(&self) -> Option<RuntimeProtocol> {
        return self.cfg.rt.clone().map(|rt| {
            return RuntimeProtocol {
                rt,
                token: self.names.get(DurationName::Token),
            };
        });
    }

    /// `PartialEq<R>` and `PartialOrd<R>` for every `Rel` friend `R`, by
    /// its `Duration`, one impl per friend (ADR 0020), and on the left of
    /// each `Duration` friend.
    fn make_rel(&self) -> TokenStream {
        let ty = &self.ty;
        let (seal, conversion) = match self.runtime() {
            Some(runtime) => {
                (runtime.path("Seal", ty), format_ident!("conversion"))
            }
            None => {
                let seal = self.names.get(DurationName::SealTrait);
                (quote! { #seal }, self.names.get(DurationName::Conversion))
            }
        };
        let friends = self
            .cfg
            .friends
            .iter()
            .filter(|it| it.has(Capability::Rel))
            .map(|friend| {
                let rhs = friend.ty.path();
                // `Duration` is `Copy`; another friend's is asserted where
                // it is declared.
                let copy = (!is_duration(rhs)).then(|| {
                    let copy = assert_copy(&quote! { #rhs }, rhs.span());
                    return quote! { const _: () = #copy; };
                });
                let duration_left = is_duration(rhs).then(|| {
                    return quote! {
                        impl ::core::cmp::PartialEq<#ty> for ::core::time::Duration {
                            #[inline(always)]
                            fn eq(&self, __rhs: &#ty) -> ::core::primitive::bool {
                                return *self == __rhs.0;
                            }
                        }

                        impl ::core::cmp::PartialOrd<#ty> for ::core::time::Duration {
                            #[inline(always)]
                            fn partial_cmp(
                                &self,
                                __rhs: &#ty,
                            ) -> ::core::option::Option<::core::cmp::Ordering> {
                                return ::core::option::Option::Some(
                                    ::core::cmp::Ord::cmp(self, &__rhs.0),
                                );
                            }
                        }
                    };
                });
                return quote! {
                    #copy

                    impl ::core::cmp::PartialEq<#rhs> for #ty
                    where
                        #rhs: ::core::marker::Copy,
                    {
                        #[inline(always)]
                        fn eq(&self, __rhs: &#rhs) -> ::core::primitive::bool {
                            return self.0 == <#rhs as #seal>::#conversion(*__rhs);
                        }
                    }

                    impl ::core::cmp::PartialOrd<#rhs> for #ty
                    where
                        #rhs: ::core::marker::Copy,
                    {
                        #[inline(always)]
                        fn partial_cmp(
                            &self,
                            __rhs: &#rhs,
                        ) -> ::core::option::Option<::core::cmp::Ordering> {
                            let __rhs = <#rhs as #seal>::#conversion(*__rhs);
                            return ::core::option::Option::Some(
                                ::core::cmp::Ord::cmp(&self.0, &__rhs),
                            );
                        }
                    }

                    #duration_left
                };
            });

        return quote! {
            #(#friends)*
        };
    }

    /// `Display` writes the count, which `FromStr` reads.
    fn make_display(&self) -> TokenStream {
        if !self.cfg.has(DurationFlag::Display) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let count_fn = self.names.get(DurationName::CountFn);
        return quote! {
            impl ::core::fmt::Display for #ty {
                #[inline]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(
                        &Self::#count_fn(*self),
                        __formatter,
                    );
                }
            }
        };
    }

    /// `FromStr` reads a count as `u64` does, then validates it.
    fn make_from_str(&self) -> TokenStream {
        if !self.cfg.has(DurationFlag::FromStr) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let try_from_count = self.names.get(DurationName::TryFromCountFn);
        let (error, rejected) = match self.cfg.error.named() {
            Some(_) => {
                let name = self.names.get(DurationName::ParseError);
                (quote! { #name }, quote! { #name })
            }
            None => (quote! { () }, quote! { () }),
        };
        return quote! {
            impl ::core::str::FromStr for #ty {
                type Err = #error;

                #[inline]
                fn from_str(
                    __text: &::core::primitive::str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    let __count = match <::core::primitive::u64 as ::core::str::FromStr>::from_str(__text) {
                        ::core::result::Result::Ok(__it) => __it,
                        ::core::result::Result::Err(_) => {
                            return ::core::result::Result::Err(#rejected);
                        }
                    };
                    return match Self::#try_from_count(__count) {
                        ::core::result::Result::Ok(__it) => {
                            ::core::result::Result::Ok(__it)
                        }
                        ::core::result::Result::Err(_) => {
                            ::core::result::Result::Err(#rejected)
                        }
                    };
                }
            }
        };
    }

    /// `Serialize` writes the count; `Deserialize` reads a count and
    /// validates it, rejecting with the ingress message and the count.
    /// Under `rt`, both bodies are the runtime's (`rt::serde`).
    fn make_serde(&self) -> TokenStream {
        if !self.cfg.has(DurationFlag::Serde) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let (serialized, deserialized) = match self.cfg.rt.as_ref() {
            Some(rt) => {
                let serde = rt.item("serde");
                (
                    quote! { return #serde::serialize_count(self, __serializer); },
                    quote! { return #serde::deserialize_count(__deserializer); },
                )
            }
            None => self.serde_bodies(),
        };

        return zz::serde_impls(ty, &serialized, Some(&deserialized));
    }

    /// The inline bodies of `serialize` and `deserialize`.
    fn serde_bodies(&self) -> (TokenStream, TokenStream) {
        let count_fn = self.names.get(DurationName::CountFn);
        let count = quote! { __count };
        let built = self.unit.duration_of(&count);
        let rejected = self.context(Rejection::Invalid, &count, &count);
        let deserialized = self.validation(&count).construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(quote! {
                <__D::Error as ::serde::de::Error>::custom(#rejected)
            }),
            quote! { Self(#built) },
        );
        return (
            quote! {
                return ::serde::Serializer::serialize_u64(
                    __serializer,
                    Self::#count_fn(*self),
                );
            },
            quote! {
                let __count =
                    <::core::primitive::u64 as ::serde::Deserialize<'__de>>::deserialize(
                        __deserializer,
                    )?;
                #deserialized
            },
        );
    }

    /// The Serde `with` module beside the type, for a plain `Duration`
    /// field (`#[serde(with = "timeout_serde")]`) and an `Option<Duration>`
    /// one (`timeout_serde::option`): the type's format, and serializing
    /// validates as `try_make` does, so what it writes reads back. Declared
    /// with `visibility` outside the lint scope, which callers cannot name,
    /// so it carries the scope's lints itself.
    fn make_serde_module(
        &self,
        visibility: &Visibility,
    ) -> Option<(TokenStream, Ident)> {
        if !self.cfg.has(DurationFlag::Serde) {
            return None;
        }
        let ty = &self.ty;
        let module = self.names.get(DurationName::SerdeModule);
        let option = self.names.get(DurationName::SerdeOption);
        let checked = self.names.get(DurationName::SerdeChecked);
        let raw_fn = self.names.get(DurationName::RawFn);
        let value = quote! { __value };
        let count = quote! { __count };
        let checks = self.checks(&value, |rejection| {
            let message = self.context(rejection, &count, &value);
            return quote! {
                return ::core::result::Result::Err(
                    <__E as ::serde::ser::Error>::custom(#message),
                );
            };
        });
        let allows = lint_allows(NUMERIC_LINTS);
        let doc = format!(
            " Serde `with` functions that read and write a plain `Duration` \
            as [`{ty}`] does: its count. Serializing fails where `{ty}` \
            would reject the duration. `option` does the same for an \
            `Option<Duration>`.",
            ty = ty.unraw(),
        );

        let tokens = quote! {
            #[doc = #doc]
            #allows
            #visibility mod #module {
                /// `__value` as a valid duration of the type, else the
                /// rejection with its context.
                #[inline(always)]
                fn #checked<__E>(
                    __value: &::core::time::Duration,
                ) -> ::core::result::Result<super::#ty, __E>
                where
                    __E: ::serde::ser::Error,
                {
                    let __value = *__value;
                    #checks
                    return ::core::result::Result::Ok(super::#ty(__value));
                }

                /// Writes the count of `__value`.
                #[inline(always)]
                pub fn serialize<__S>(
                    __value: &::core::time::Duration,
                    __serializer: __S,
                ) -> ::core::result::Result<__S::Ok, __S::Error>
                where
                    __S: ::serde::Serializer,
                {
                    let __value = #checked::<__S::Error>(__value)?;
                    return <super::#ty as ::serde::Serialize>::serialize(
                        &__value,
                        __serializer,
                    );
                }

                /// Reads a count and validates it.
                #[inline(always)]
                pub fn deserialize<'__de, __D>(
                    __deserializer: __D,
                ) -> ::core::result::Result<::core::time::Duration, __D::Error>
                where
                    __D: ::serde::Deserializer<'__de>,
                {
                    let __value =
                        <super::#ty as ::serde::Deserialize<'__de>>::deserialize(
                            __deserializer,
                        )?;
                    return ::core::result::Result::Ok(super::#ty::#raw_fn(__value));
                }

                /// The same format for an `Option<Duration>`.
                pub mod #option {
                    /// Writes the count of a duration, or none.
                    #[inline(always)]
                    pub fn serialize<__S>(
                        __value: &::core::option::Option<::core::time::Duration>,
                        __serializer: __S,
                    ) -> ::core::result::Result<__S::Ok, __S::Error>
                    where
                        __S: ::serde::Serializer,
                    {
                        return match __value {
                            ::core::option::Option::Some(__value) => {
                                let __value = super::#checked::<__S::Error>(__value)?;
                                ::serde::Serializer::serialize_some(
                                    __serializer,
                                    &__value,
                                )
                            }
                            ::core::option::Option::None => {
                                ::serde::Serializer::serialize_none(__serializer)
                            }
                        };
                    }

                    /// Reads a count and validates it, or none.
                    #[inline(always)]
                    pub fn deserialize<'__de, __D>(
                        __deserializer: __D,
                    ) -> ::core::result::Result<
                        ::core::option::Option<::core::time::Duration>,
                        __D::Error,
                    >
                    where
                        __D: ::serde::Deserializer<'__de>,
                    {
                        let __value = <::core::option::Option<super::super::#ty>
                            as ::serde::Deserialize<'__de>>::deserialize(
                            __deserializer,
                        )?;
                        return ::core::result::Result::Ok(match __value {
                            ::core::option::Option::Some(__value) => {
                                ::core::option::Option::Some(
                                    super::super::#ty::#raw_fn(__value),
                                )
                            }
                            ::core::option::Option::None => {
                                ::core::option::Option::None
                            }
                        });
                    }
                }
            }
        };
        return Some((tokens, module));
    }

    /// The error types of `error = Name`, declared with `visibility` beside
    /// the type, and their names: the enum of `try_from_count` and
    /// `try_make`, and `{Type}ParseError` for `FromStr`.
    fn make_errors(
        &self,
        visibility: &Visibility,
    ) -> (TokenStream, Vec<ItemName>) {
        let Some(name) = self.error_name()
        else {
            return (TokenStream::new(), Vec::new());
        };
        let count_error = self.names.get(DurationName::CountError);
        let mut names = vec![
            self.names.item(DurationName::Error),
            self.names.item(DurationName::CountError),
        ];
        let enumeration =
            self.error_enum(&name, visibility, &self.cfg.rejections());
        let count_rejections = match self.cfg.validates() {
            true => vec![Rejection::Invalid],
            false => Vec::new(),
        };
        let count_enumeration =
            self.error_enum(&count_error, visibility, &count_rejections);
        let parse = self.cfg.has(DurationFlag::FromStr).then(|| {
            let name = self.names.get(DurationName::ParseError);
            names.push(self.names.item(DurationName::ParseError));
            return zz::unit_parse_error(
                &name,
                visibility,
                &self.ty,
                &self.messages,
                self.cfg.konst_value(),
            );
        });
        return (
            quote! {
                #enumeration
                #count_enumeration
                #parse
            },
            names,
        );
    }

    /// An error enum with one variant per `rejection`, in order:
    /// `NotWhole(Duration)`, `TooLong(Duration)`, `Invalid(u64)`. Without
    /// rejections it is uninhabited.
    fn error_enum(
        &self,
        name: &Ident,
        visibility: &Visibility,
        rejections: &[Rejection],
    ) -> TokenStream {
        let arms = rejections.iter().map(|&rejection| {
            let variant = rejection.variant();
            let (payload, doc, format) = match rejection {
                Rejection::NotWhole => (
                    quote! { ::core::time::Duration },
                    "The duration is no whole number of units.",
                    quote! { "{:?}" },
                ),
                Rejection::TooLong => (
                    quote! { ::core::time::Duration },
                    "The duration holds more units than a `u64` counts.",
                    quote! { "{:?}" },
                ),
                Rejection::Invalid => (
                    quote! { ::core::primitive::u64 },
                    "The domain rejects the count.",
                    quote! { "{}" },
                ),
            };
            return zz::ErrorArm {
                declaration: quote! {
                    #[doc = #doc]
                    #variant(#payload),
                },
                pattern: quote! { Self::#variant(_) },
                message: self.message(rejection),
                display: quote! { Self::#variant(__value) },
                context: Some(quote! {
                    ::core::write!(__formatter, #format, __value)
                }),
            };
        });
        return zz::ErrorEnum {
            name,
            visibility,
            doc: &format!(" Why a [`{}`] could not be built.", self.ty.unraw()),
            derive: Some(zz::error_derive(true)),
            konst: self.cfg.konst_value(),
            message_doc: quote! {
                /// What failed, naming the type and its validation.
            },
            debug: None,
            deref: true,
            arms: arms.collect(),
        }
        .tokens();
    }

    /// The literal macro, when generated: `timeout!(500)` checks the count
    /// with `try_from_count` in a `const`.
    fn lit_macro(
        &self,
        visibility: &Visibility,
    ) -> syn::Result<Option<LitMacro>> {
        if !self.cfg.lit_macro()? {
            return Ok(None);
        }
        let lit = LitMacro::new(
            &self.ty,
            &self.item.generics,
            visibility,
            &self.cfg.lit,
            &self.messages,
        )?;
        return Ok(Some(
            lit.constructing_with(self.names.get(DurationName::TryFromCountFn)),
        ));
    }

    fn ekran(self) -> syn::Result<TokenStream> {
        let mut item = self.item.clone();
        let mut envelope = Envelope::new(&self.cfg.hide_in, &item, &item.vis);
        envelope.prepare(&mut item, None::<&marker_tree::Cfg>)?;
        let lit = self.lit_macro(envelope.declared())?;
        let lit_guard = lit
            .as_ref()
            .map(|lit| lit.guard(TokenStream::new(), &self.ty, None::<Ident>));
        let lit_definition =
            lit.as_ref().map(|lit| envelope.lit_definition(lit));
        let beside = envelope.beside();
        let (errors, error_names) = self.make_errors(&beside);
        for name in error_names {
            envelope.export(envelope.declared().clone(), name)?;
        }
        let serde_module = match self.make_serde_module(&beside) {
            Some((it, name)) => {
                envelope.export(
                    envelope.declared().clone(),
                    ItemName::derived(name),
                )?;
                Some(it)
            }
            None => None,
        };
        let domain_consts = self.domain_consts()?;
        let generated = [
            self.make_core(),
            self.make_bounds(domain_consts.as_ref())?,
            self.make_rt(domain_consts.as_ref()),
            self.make_or_panic(),
            self.make_conversions(),
            self.make_math(),
            self.make_friendship(),
            self.make_display(),
            self.make_from_str(),
            self.make_serde(),
        ]
        .into_iter()
        .collect::<TokenStream>();
        let scope = lint_scope(NUMERIC_LINTS, generated);

        let repr = repr_transparent();
        let derive = derive_attr(quote! {
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::fmt::Debug,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::core::cmp::PartialOrd,
            ::core::cmp::Ord,
            ::core::hash::Hash
        });

        return Ok(envelope.finish(
            quote! { #repr #derive },
            item,
            quote! {
                #errors
                #serde_module
                #lit_definition
                #lit_guard
                #scope
            },
        ));
    }
}

/// A count of the resolved `u64` domain.
fn count_of(value: Int) -> u64 {
    let Int::NonNegative(value) = value
    else {
        unreachable!("a count is unsigned");
    };
    return u64::try_from(value).expect("a count fits a u64");
}

/// A tuple struct with one private field of type `Duration`.
fn check_field(item: &ItemStruct) -> syn::Result<()> {
    let shape =
        "expected a tuple struct with exactly one `core::time::Duration` field";
    let field = zz::sole_field(item, shape)?;
    if !matches!(zz::peeled(&field.ty), Type::Path(path) if path.qself.is_none() && is_duration(&path.path))
    {
        return field.ty.fail(shape);
    }
    if !matches!(field.vis, Visibility::Inherited) {
        return field.vis.fail(
            "the field of a duration must be private: a visible field \
            could hold a duration the domain rejects",
        );
    }
    return Ok(());
}
