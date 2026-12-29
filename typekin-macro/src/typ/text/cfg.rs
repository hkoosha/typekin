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
use crate::typ::numeric::cfg::UnsafeCode;
use crate::typ::text::constraints::Constraints;
use crate::typ::text::owner::alloc_path;
use crate::typing::marker_tree;
use crate::zmachinery::carrier::{
    HANDLE,
    items_name,
};
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::flags::{
    Flag,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zmachinery::friend::{
    Declaration,
    Friend,
    TEXT,
};
use crate::zmachinery::hide::{
    HideCfg,
    HideIn,
    Written,
};
use crate::zmachinery::lib as zz;
use crate::zmachinery::lib::{
    Form,
    Key,
    Konst,
    Konsts,
    Named as _,
    assert_in_order,
};
use crate::zmachinery::lit::LitCfg;
use crate::zmachinery::names::NameKey;
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
};
use crate::zmachinery::values::FnName;

/// Which flags are on.
pub(crate) type TextFlags = Flags<TextFlag>;

/// Everything that can be in `with = …` and `without = …`.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextFlag {
    Clone,
    Debug,
    /// `Default`, which panics if `""` is not valid. For your own functions and
    /// `parsed`, because typekin doesn't know what they say about `""`.
    DefaultOrPanic,
    Display,
    /// `FromStr`, if the text can be made from a `&str`.
    FromStr,
    Hash,
    /// Leaves out the `__` in front of generated names, so that the generated
    /// code is easier to read.
    HumanReadable,
    /// The macro for literals, such as `name!("abc")`. It is checked at compile
    /// time.
    LitMacro,
    /// Uses the traits of the facet crate (ADR 0038). Methods that can be
    /// `const` on stable are still methods of the type.
    External,
    Serde,
}

impl Flag for TextFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Clone, "clone"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::off(Self::DefaultOrPanic, "default_or_panic"),
        FlagRow::on(Self::Display, "display"),
        FlagRow::on(Self::FromStr, "from_str"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::off(Self::HumanReadable, "human_readable"),
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::on(Self::External, "external"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

assert_in_order!(<TextFlag as Flag>::ROWS, flag);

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
    /// `konst = …`: what can be used in constants.
    pub(crate) konst: Konst,
    /// Everything written in `with` and `without`.
    pub(crate) settings: FlagSettings<TextFlag>,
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
    /// Which flags are on, with the defaults.
    pub(crate) flags: TextFlags,
    /// The generated code goes into a private module of its own. This is always
    /// on. Only typekin's own tests can turn it off.
    pub(crate) hide_in: HideIn,
    /// All names in the attribute, as you wrote them.
    pub(crate) written: Written,
    /// `error = …`: the name of the error type.
    pub(crate) error: zz::ErrorChoice,
    /// `noun = …` and `message = …`: your own words for error messages.
    pub(crate) wording: zz::Wording,
    /// The path of the facet crate. `None` with `without = external`.
    pub(crate) facet: Option<Facet>,
    /// `unsafe_code = …`: whether the type may promise that its published
    /// domain is right. That is the only `unsafe` in a text type.
    pub(crate) unsafe_code: UnsafeCode,
    /// `lit_name` and `lit_path`: settings of the macro for literals.
    pub(crate) lit: LitCfg,
}

impl Cfg {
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

    /// Whether to generate the macro for literals. It runs at compile time. So
    /// by default it only exists if typekin itself can check everything. Your
    /// own functions may not be `const`, and `parsed` never is.
    pub(crate) fn lit_macro(&self) -> syn::Result<bool> {
        let konst = self.konst_for(&[Konsts::TextAccess]);
        let explicit = self.settings.flag(TextFlag::LitMacro);
        if let Some((true, span)) = explicit
            && konst
            && self.constraints.parsed.is_some()
        {
            return span.fail(
                "`lit_macro` checks the literal in a `const`, and `parsed` \
                calls `FromStr`, which is not const; remove `with = \
                lit_macro`",
            );
        }
        return self.lit.resolve(
            explicit,
            konst,
            "`lit_macro` needs a const literal check, which `konst = none` \
            turns off; change `konst` or add `without = lit_macro`",
            konst
                && self.has_validation()
                && self.validation.callbacks().is_empty()
                && self.constraints.parsed.is_none(),
        );
    }

    /// Stops the build if there would be a `Default` that is not valid. It
    /// always makes `""`. If typekin can't know whether that is valid,
    /// `with = default_or_panic` checks it when the program runs.
    pub(crate) fn check_default(
        &self,
        derive: Option<&Path>,
    ) -> syn::Result<()> {
        let opaque = !self.validation.callbacks().is_empty()
            || self.constraints.parsed.is_some();
        if let Some((true, span)) = self.settings.flag(TextFlag::DefaultOrPanic)
        {
            if let Some(derive) = derive {
                return derive.fail(
                    "`with = default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            if !self.validation.admits_empty() {
                return span.fail(
                    "`default_or_panic` would always panic: the domain does \
                    not admit \"\"",
                );
            }
            if !self.constraints.admits_empty() {
                return span.fail(
                    "`default_or_panic` would always panic: `len` does not \
                    admit \"\"",
                );
            }
            if opaque {
                return Ok(());
            }
            return span.fail(
                "`default_or_panic` is for functions in the `domain` and for \
                `parsed`; the validation admits \"\", so use \
                `#[derive(Default)]`",
            );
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
                use `with = default_or_panic` for a `Default` that panics \
                when validation rejects \"\", or implement `Default` by hand",
            );
        }
        if self.constraints.parsed.is_some() {
            return derive.fail(
                "`Default` cannot be derived with `parsed`; use `with = \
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
            settings: FlagSettings::default(),
            std,
            tree: None,
            validation: TextValidation::None,
            constraints: Constraints::default(),
            friends: BTreeSet::new(),
            flags: Default::default(),
            hide_in: Default::default(),
            written: Written::default(),
            error: zz::ErrorChoice::Unit,
            wording: zz::Wording::default(),
            facet: None,
            unsafe_code: UnsafeCode::default(),
            lit: LitCfg::default(),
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

    fn human_readable(&self) -> bool {
        return self.flags.has(TextFlag::HumanReadable);
    }

    fn written(&self) -> &Written {
        return &self.written;
    }
}

impl Parse for Cfg {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let mut this = Self::new(Konst::default(), true);
        this.written = Written::of(input);
        let mut external_path = None;

        zz::parse_inner(input, zz::Site::Root, |attr, rest| {
            match attr {
                Key::Std => this.std = rest.parse::<LitBool>()?.value,
                Key::Konst => {
                    this.konst = rest.parse()?;
                }
                Key::Error => this.error = zz::parse_error(rest)?,
                Key::UnsafeCode => this.unsafe_code = rest.parse()?,
                Key::Noun | Key::Message => {
                    return this.wording.parse_attr(attr, rest);
                }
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
                Key::ExternalPath => {
                    external_path = Some(rest.parse::<Path>()?)
                }
                Key::LitName | Key::LitPath => {
                    return this.lit.parse_attr(attr, rest);
                }
                Key::With => this.settings.parse(rest, true)?,
                Key::Without => this.settings.parse(rest, false)?,
                _ => return Ok(false),
            }

            return Ok(true);
        })?;
        this.settings.apply(&mut this.flags);
        this.constraints.check()?;
        this.facet = Facet::of(
            this.flags.has(TextFlag::External),
            external_path.as_ref(),
        )?;

        return Ok(this);
    }
}

/// The names of generated items.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextName {
    /// `__TextMake`: the trait of the friends.
    MakeTrait,
    /// `__Token`: used instead if the traits come from the facet crate (ADR
    /// 0038).
    Token,
    /// `EMPTY`: the empty text for `Default`.
    EmptyConst,
    /// A method that calls the same one of the string.
    Fn(Form, FnName),
    /// The error type, if you gave it a name.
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
    /// The check of the macro for literals. It returns a proof that the literal
    /// is valid.
    LiteralCheck,
    /// Makes a value from that proof.
    LiteralProven,
    /// The type of the proof. Only the check can make one.
    LiteralProof,
    /// `__TextOwnerInto`: turns the value of a friend into the string type (ADR
    /// 0031).
    OwnerTrait,
    /// `NameItems` for a type `Name`: a helper type that holds generated
    /// functions (ADR 0026).
    Items,
    /// `__TYPEKIN`: gives the macro for literals access to that helper type on
    /// stable.
    Handle,
}

impl NameKey for TextName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::MakeTrait => "__TextMake".to_string(),
            Self::Token => "__Token".to_string(),
            Self::EmptyConst => "EMPTY".to_string(),
            Self::Fn(form, function) => {
                format!("{}{}", form.prefix(), function.name())
            }
            Self::Error => format!("{}Error", owner.unraw()),
            Self::RawFn => "raw".to_string(),
            Self::Implied(index) => format!("IMPLIED_{index}"),
            Self::CharacterScan => "rejected_character".to_string(),
            Self::CharacterReport => "reported_character".to_string(),
            Self::Check => "check".to_string(),
            Self::CheckFrom => "check_from".to_string(),
            Self::CheckSerde => "check_serde".to_string(),
            Self::Parsed => "parsed".to_string(),
            Self::LiteralCheck => "literal".to_string(),
            Self::LiteralProven => "literal_proven".to_string(),
            Self::LiteralProof => format!("__{}Literal", owner.unraw()),
            Self::OwnerTrait => "__TextOwnerInto".to_string(),
            Self::Items => items_name(&owner.unraw().to_string()),
            Self::Handle => HANDLE.to_string(),
        };
    }

    /// Whether the name must stay reachable from outside, if the code is in
    /// another module.
    fn kept(self) -> bool {
        return self == Self::LiteralProof;
    }
}

impl From<FnName> for TextName {
    fn from(function: FnName) -> Self {
        return Self::Fn(Form::Regular, function);
    }
}

impl From<(Form, FnName)> for TextName {
    fn from((form, function): (Form, FnName)) -> Self {
        return Self::Fn(form, function);
    }
}
