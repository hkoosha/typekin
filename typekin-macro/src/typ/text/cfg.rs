//! The settings of `#[typekin::text]`.
//!
//! A text type holds a string that is always valid. What is valid can be said
//! in two ways:
//!
//! - `domain` is a list such as `{"tcp", "udp"}`, or calls your own functions.
//! - Rules such as `len = 1..=8` or `chars = ascii_digit`. They are in
//!   `constraints.rs`.
//!
//! Rules and your own functions can be combined. A list can't be combined with
//! rules, because it already contains every valid value.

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
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::{
    LitBool,
    LitStr,
    Path,
    Token,
};
use testable::testable;

use crate::domain::syntax::{
    EVERY,
    Function,
    parse_every,
    parse_function,
    starts_function,
};
use crate::machinery::carrier::items_name;
use crate::machinery::flags::{
    Flag,
    Flags,
    Group,
    Part,
    parse_without,
};
use crate::machinery::friend::{
    Declaration,
    Friend,
    TEXT,
};
use crate::machinery::hide::{
    HideCfg,
    HideIn,
};
use crate::machinery::lib as zz;
use crate::machinery::lib::{
    Key,
    Konst,
    Konsts,
    Named as _,
    assert_in_order,
};
use crate::machinery::names::NameKey;
use crate::machinery::runner::{
    MkErr,
    ToCollection,
};
use crate::machinery::values::FnName;
use crate::typ::numeric::overlay::Resolved;
use crate::typ::text::constraints::Constraints;
use crate::typ::text::owner::alloc_path;
use crate::typing::marker_tree;

/// A part of a text type.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextFlag {
    Debug,
    Display,
    /// `FromStr`, if the text can be made from a `&str`.
    FromStr,
    /// `==` between two texts, and with a `str`.
    PartialEq,
    Eq,
    Hash,
    /// Whether the generated code can run in constants (ADR 0010).
    Konst,
    Serialize,
    Deserialize,
    /// Generates the type of the error.
    Error,
    /// `Default`, which panics if `""` is not valid. For your own functions and
    /// `parsed`, because typekin doesn't know what they say about `""`.
    DefaultOrPanic,
    /// `Clone`, and also `Copy` for a `&'static str`.
    Clone,
}

impl Flag for TextFlag {
    const PARTS: &'static [Part<Self>] = &[
        Part::on(Self::Debug, "debug"),
        Part::on(Self::Display, "display"),
        Part::on(Self::FromStr, "from_str"),
        Part::on(Self::PartialEq, "partial_eq").of(Group::Equality),
        Part::on(Self::Eq, "eq").of(Group::Equality),
        Part::on(Self::Hash, "hash").of(Group::Equality),
        Part::on(Self::Konst, "konst"),
        Part::off(Self::Serialize, "serialize").of(Group::Serde),
        Part::off(Self::Deserialize, "deserialize").of(Group::Serde),
        Part::off(Self::Error, "error"),
        Part::off(Self::DefaultOrPanic, "default_or_panic"),
        Part::removable(Self::Clone, "clone"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<TextFlag as Flag>::PARTS, flag);

/// The `domain`.
#[derive(Clone)]
pub(crate) enum TextValidation {
    None,
    /// Your own functions, as in `self::is_slug(_) & self::is_free(_)`. All of
    /// them must return `true`.
    Callbacks(Vec<Function>),
    /// A list of all valid texts. It can be empty, and then nothing is valid.
    Values(Vec<LitStr>),
}

impl TextValidation {
    /// What is wrong with a text that is not valid, for error messages:
    /// `not in {"tcp", "udp"}` or `rejected by is_slug`.
    fn verdict(&self) -> Option<String> {
        return match self {
            Self::None => None,
            Self::Callbacks(callbacks) => Some(zz::rejected_by(callbacks)),
            Self::Values(values) => {
                let values = values
                    .iter()
                    .map(|it| format!("{:?}", it.value()))
                    .collect::<Vec<_>>();
                Some(format!("not in {{{}}}", values.join(", ")))
            }
        };
    }

    /// The `domain` as you wrote it.
    fn written(&self) -> Option<String> {
        return match self {
            Self::None => None,
            Self::Callbacks(callbacks) => {
                let calls = callbacks.iter().map(|it| {
                    return format!("{}(_)", it.written);
                });
                Some(calls.vec().join(" & "))
            }
            Self::Values(values) => {
                let values = values.iter().map(|it| it.token().to_string());
                Some(format!("{{{}}}", values.vec().join(", ")))
            }
        };
    }

    /// Whether `""` can be valid. For your own functions that is not known, so
    /// the answer is yes.
    fn admits_empty(&self) -> bool {
        return match self {
            Self::None | Self::Callbacks(_) => true,
            Self::Values(values) => {
                values.iter().any(|it| it.value().is_empty())
            }
        };
    }

    /// Your own functions, in the order you wrote them.
    pub(crate) fn callbacks(&self) -> &[Function] {
        return match self {
            Self::Callbacks(callbacks) => callbacks,
            Self::None | Self::Values(_) => &[],
        };
    }
}

/// All settings of a text type.
#[derive(Clone)]
pub(crate) struct Cfg {
    /// What can be used in constants. The part `konst` decides.
    pub(crate) konst: Konst,
    /// `std = false`: use `alloc` instead of `std`.
    pub(crate) std: bool,
    /// `tree = …`: marker types that are generated too.
    pub(crate) tree: Option<marker_tree::Cfg>,
    /// `domain = …`
    pub(crate) validation: TextValidation,
    /// The rules, such as `len` and `chars` (ADR 0032, ADR 0033).
    pub(crate) constraints: Constraints,
    /// `friend = …`: types that this one can be made of.
    pub(crate) friends: BTreeSet<Friend>,
    /// Which parts are on, the features that you wrote, and whether the
    /// generated code may use `unsafe`.
    pub(crate) overlay: Resolved<TextFlag>,
    /// The generated code goes into a private module of its own. This is always
    /// on. Only typekin's own tests can turn it off.
    pub(crate) hide_in: HideIn,
    /// Where you wrote the overlay `error`, which generates an error type.
    pub(crate) error: Option<Span>,
    /// `error_msg = …`: your own message for an invalid text.
    pub(crate) message: Option<String>,
}

impl Cfg {
    /// Whether this part is on.
    pub(crate) fn has(
        &self,
        part: TextFlag,
    ) -> bool {
        return self.overlay.flags.has(part);
    }

    /// Whether all of these can be used in constants.
    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self.konst.enables(flags);
    }

    /// The path of an item such as `String`, in `std` or in `alloc`.
    pub(crate) fn alloc_path(
        &self,
        path: TokenStream,
    ) -> TokenStream {
        return alloc_path(self.std, path);
    }

    /// Reads the `domain`.
    fn parse_domain(input: ParseStream) -> syn::Result<TextValidation> {
        if parse_every(input)? {
            return Ok(TextValidation::None);
        }
        if input.peek(syn::token::Brace) {
            return Ok(TextValidation::Values(Self::parse_values(input)?));
        }
        let mut callbacks = Vec::new();
        loop {
            if !starts_function(input) {
                return input.span().fail(
                    "a text `domain` is a set of literals, `{\"tcp\", \
                    \"udp\"}`, or functions joined by `&`, \
                    `self::is_slug(_)`",
                );
            }
            callbacks.push(parse_function(input)?);
            if !input.peek(Token![&]) || input.peek(Token![&&]) {
                break;
            }
            input.parse::<Token![&]>()?;
        }
        if !input.is_empty() && !input.peek(Token![,]) {
            return input.span().fail("expected `&` between functions");
        }
        return Ok(TextValidation::Callbacks(callbacks));
    }

    /// Reads a list such as `{"tcp", "udp"}`.
    fn parse_values(input: ParseStream) -> syn::Result<Vec<LitStr>> {
        let values = zz::set::<LitStr>(input)?.vec();

        let mut seen = BTreeSet::new();
        for value in &values {
            if !seen.insert(value.value()) {
                return value.fail("duplicated text literal");
            }
        }

        return Ok(values);
    }

    /// Stops the build if there is a list and also a rule. `span` is where the
    /// error points.
    fn check_domain_alone(
        &self,
        span: Span,
    ) -> syn::Result<()> {
        if matches!(self.validation, TextValidation::Values(_))
            && self.constraints.any()
        {
            span.fail(
                "this `domain` lists every value; it cannot be combined with \
                `len`, `chars`, `forbid`, `allow`, `case`, or `parsed`",
            )?;
        }
        return Ok(());
    }

    /// Whether there is anything to check.
    pub(crate) fn has_validation(&self) -> bool {
        return !matches!(self.validation, TextValidation::None)
            || self.constraints.any();
    }

    /// Whether there is more than one possible reason for an error. Then the
    /// error type is an enum, and Serde says which one it was.
    pub(crate) fn reports_parts(&self) -> bool {
        return self.constraints.any() || self.validation.callbacks().len() > 1;
    }

    /// What is wrong with a text that is not valid, for error messages. An
    /// example is `not an IpAddr or rejected by len`.
    pub(crate) fn verdict(&self) -> Option<String> {
        if let TextValidation::Values(_) = &self.validation {
            return self.validation.verdict();
        }
        let parsed = self.constraints.parsed.as_ref().map(|it| it.verdict());
        let mut rejecting = self
            .constraints
            .rejecting_keys()
            .into_iter()
            .map(|it| it.name().to_string())
            .collect::<Vec<_>>();
        let callbacks = self.validation.callbacks();
        if !callbacks.is_empty() {
            rejecting.push(zz::callback_names(callbacks));
        }
        let rejecting = (!rejecting.is_empty())
            .then(|| format!("rejected by {}", rejecting.join(", ")));
        let parts = parsed.into_iter().chain(rejecting).collect::<Vec<_>>();
        return (!parts.is_empty()).then(|| parts.join(" or "));
    }

    /// All rules as text, such as `len = 1..=8, domain = self::is_slug(_)`. The
    /// type publishes this (ADR 0023).
    pub(crate) fn domain_dsl(&self) -> String {
        let mut arguments = self.constraints.written();
        let domain = match self.validation.written() {
            None if arguments.is_empty() => Some(EVERY.to_string()),
            domain => domain,
        };
        arguments.extend(domain.map(|it| format!("domain = {it}")));
        return arguments.join(", ");
    }

    /// Stops the build if there would be a `Default` that is not valid. It
    /// always makes `""`. If typekin can't know whether that is valid,
    /// the overlay `default_or_panic` checks it when the program runs.
    pub(crate) fn check_default(
        &self,
        derive: Option<&Path>,
    ) -> syn::Result<()> {
        let opaque = !self.validation.callbacks().is_empty()
            || self.constraints.parsed.is_some();
        if self.has(TextFlag::DefaultOrPanic) {
            if let Some(derive) = derive {
                return derive.fail(
                    "`default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            let why = if !self.validation.admits_empty() {
                "`default_or_panic` would always panic: the domain does not \
                admit \"\""
            }
            else if !self.constraints.admits_empty() {
                "`default_or_panic` would always panic: `len` does not admit \
                \"\""
            }
            else if opaque {
                return Ok(());
            }
            else {
                "`default_or_panic` is for functions in the `domain` and for \
                `parsed`; the validation admits \"\", so use \
                `#[derive(Default)]`"
            };
            return self
                .overlay
                .features
                .fail_at(TextFlag::DefaultOrPanic, why);
        }
        let Some(derive) = derive
        else {
            return Ok(());
        };

        if !self.validation.admits_empty() {
            return derive.fail(
                "`Default` builds \"\", which the domain does not admit; add \
                \"\" to the domain or remove `Default`",
            );
        }
        if !self.constraints.admits_empty() {
            return derive.fail(
                "`Default` builds \"\", which `len` does not admit; remove \
                `Default`",
            );
        }
        if !self.validation.callbacks().is_empty() {
            return derive.fail(
                "`Default` cannot be derived with a function in the domain; \
                use `overlay = default_or_panic` for a `Default` that panics \
                when validation rejects \"\", or implement `Default` by hand",
            );
        }
        if self.constraints.parsed.is_some() {
            return derive.fail(
                "`Default` cannot be derived with `parsed`; use `overlay = \
                default_or_panic` for a `Default` that panics when \"\" does \
                not parse, or implement `Default` by hand",
            );
        }
        return Ok(());
    }

    /// The settings before anything is read.
    #[testable]
    fn new(
        konst: Konst,
        std: bool,
    ) -> Self {
        return Self {
            konst,
            std,
            tree: None,
            validation: TextValidation::None,
            constraints: Constraints::default(),
            friends: BTreeSet::new(),
            overlay: Resolved::default(),
            hide_in: Default::default(),
            error: None,
            message: None,
        };
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter.debug_struct("TextCfg").finish_non_exhaustive();
    }
}

impl HideCfg for Cfg {
    fn hide_in(&self) -> &HideIn {
        return &self.hide_in;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self::new(Konst::default(), true);
        let mut without = Flags::of(&[]);

        zz::parse_inner(input, zz::Site::Root, |attr, rest| {
            match attr {
                Key::Std => this.std = rest.parse::<LitBool>()?.value,
                Key::ErrorMsg => this.message = Some(zz::parse_message(rest)?),
                Key::Domain => {
                    let span = rest.span();
                    this.validation = Self::parse_domain(rest)?;
                    this.check_domain_alone(span)?;
                }
                key if Constraints::takes(key) => {
                    let span = rest.span();
                    this.constraints.parse_attr(key, rest)?;
                    this.check_domain_alone(span)?;
                }
                Key::Friend => TEXT.parse_into(
                    &mut this.friends,
                    Declaration::Friend,
                    rest,
                )?,
                Key::Mapped => TEXT.parse_into(
                    &mut this.friends,
                    Declaration::Mapped,
                    rest,
                )?,
                Key::Tree => {
                    this.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
                }
                Key::Overlay => this.overlay = rest.parse()?,
                Key::Without => without = parse_without(rest)?,
                _ => return Ok(false),
            }

            return Ok(true);
        })?;
        this.overlay.flags.remove(without);
        this.konst = Konst::of(this.has(TextFlag::Konst));
        let overlay = &this.overlay;
        this.error =
            overlay.features.span_if_on(TextFlag::Error, overlay.flags);
        this.constraints.check()?;

        return Ok(this);
    }
}

/// The names of generated items.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextName {
    /// `__Token`: an empty type that shows which type a friend of the facet
    /// module's traits belongs to (ADR 0038).
    Token,
    /// `EMPTY`: the empty text for `Default`.
    EmptyConst,
    /// A method that calls the same one of the string.
    Fn(FnName),
    /// `SlugError` for a type `Slug`: the type of the overlay `error`.
    Error,
    /// `raw`: returns the string.
    RawFn,
    /// `IMPLIED_0` and so on: whether every value of this friend is valid here.
    Implied(usize),
    /// The function that looks for the first character that is not allowed.
    CharacterScan,
    /// The function that finds out which character that is, and which rule it
    /// breaks. It is only called if there is an error.
    CharacterReport,
    /// The function that checks a whole text.
    Check,
    /// The same if the beginning is already known to be valid. Used when
    /// something is added to a text.
    CheckFrom,
    /// The same with Serde's error messages.
    CheckSerde,
    /// `parsed`: returns the text as the type of `parsed = …` (ADR 0033).
    Parsed,
    /// `__make_or_panic`: makes a value or panics. Only `lit!` calls it, and
    /// only in constants.
    MakeOrPanic,
    /// `__TextOwnerInto`: turns the value of a friend into the string type (ADR
    /// 0031).
    OwnerTrait,
    /// `NameItems` for a type `Name`: a helper type that holds generated
    /// functions (ADR 0026).
    Items,
}

impl NameKey for TextName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::Token => "__Token".to_string(),
            Self::EmptyConst => "EMPTY".to_string(),
            Self::Fn(function) => function.name().to_string(),
            Self::Error => format!("{}Error", owner.unraw()),
            Self::RawFn => "raw".to_string(),
            Self::Implied(index) => format!("IMPLIED_{index}"),
            Self::CharacterScan => "rejected_character".to_string(),
            Self::CharacterReport => "reported_character".to_string(),
            Self::Check => "check".to_string(),
            Self::CheckFrom => "check_from".to_string(),
            Self::CheckSerde => "check_serde".to_string(),
            Self::Parsed => "parsed".to_string(),
            Self::MakeOrPanic => "__make_or_panic".to_string(),
            Self::OwnerTrait => "__TextOwnerInto".to_string(),
            Self::Items => items_name(&owner.unraw().to_string()),
        };
    }

    /// `lit!` uses this name, in code outside of the private module.
    fn kept(self) -> bool {
        return matches!(self, Self::MakeOrPanic);
    }
}

impl From<FnName> for TextName {
    fn from(function: FnName) -> Self {
        return Self::Fn(function);
    }
}
