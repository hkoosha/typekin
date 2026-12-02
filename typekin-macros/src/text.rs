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
use quote::{
    ToTokens as _,
    format_ident,
    quote,
};
use syn::ext::IdentExt as _;
use syn::parse::{
    Parse,
    ParseStream,
};
use syn::spanned::Spanned;
use syn::{
    Fields,
    ItemStruct,
    LitBool,
    LitStr,
    Path,
    Type,
};

use crate::integral_cfg::Enforcement;
use crate::text_constraints::{
    CharRule,
    Constraints,
    Rejection,
};
use crate::text_owner::{
    TextOwner,
    alloc_path,
};
use crate::zz_flags::{
    Flag,
    FlagGrammar,
    FlagRow,
    FlagSettings,
    Flags,
};
use crate::zz_friend::{
    Capability,
    Friend,
    TEXT,
    check_typekin,
};
use crate::zz_hide::{
    Envelope,
    HideCfg,
    HideIn,
};
use crate::zz_lib::{
    Failure,
    FnAttrs,
    Form,
    Forward,
    Key,
    Konst,
    KonstFamily,
    Konsts,
    Named as _,
    Output,
    TEXT_LINTS,
    derive_attr,
    lint_allows,
    lint_scope,
    reject_generics,
    repr_transparent,
};
use crate::zz_lit::LitMacro;
use crate::zz_methods_text::{
    Precheck,
    TextGroup,
    TextSite,
};
use crate::zz_names::{
    NameKey,
    Names,
    ResolvedNames,
};
use crate::zz_rt::{
    BaseParts,
    Rt,
    check_runtime_konsts,
};
use crate::zz_runner::{
    MkErr,
    ToCollection,
};
use crate::zz_values::FnName;
use crate::{
    marker_tree,
    zz_lib as zz,
};

/// The whole text expansion: the struct first, then its generated code.
pub(crate) fn ekran(
    attr: Cfg,
    item: ItemStruct,
) -> syn::Result<TokenStream> {
    return TextMaker::new(item, attr)?.ekran();
}

pub(crate) type TextFlags = Flags<TextFlag>;

/// A text `with`/`without` flag.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextFlag {
    Clone,
    Debug,
    /// `Default` through `try_make`, panicking when validation rejects
    /// `""`: for `valid` callbacks, which typekin cannot decide.
    DefaultOrPanic,
    Display,
    /// `FromStr` through `try_make`, for an owner built from a `&str`.
    FromStr,
    Hash,
    /// The literal macro (`zz_lit`): `name!("lit")`, checked at compile
    /// time. Its default is `Cfg::lit_macro`'s.
    LitMacro,
    Repr,
    /// The runtime's traits (ADR 0051): `Typekin`, `Text`, and `TextEdit`
    /// instead of the inherent `String` methods.
    Rt,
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
        FlagRow::off(Self::LitMacro, "lit_macro"),
        FlagRow::on(Self::Repr, "repr"),
        FlagRow::off(Self::Rt, "rt"),
        FlagRow::off(Self::Serde, "serde"),
    ];

    fn index(self) -> u32 {
        return self as u32;
    }
}

// Every row of `ROWS` is at its variant's index.
const _: () = {
    let rows = <TextFlag as Flag>::ROWS;
    let mut index = 0;
    while index < rows.len() {
        assert!(rows[index].flag as usize == index);
        index += 1;
    }
};

/// The `with`/`without` grammar of a text configuration.
const GRAMMAR: FlagGrammar = FlagGrammar {
    konsts: Some(KonstFamily::Text),
    removals: &[
        Form::Regular,
        Form::Try,
    ],
};

/// A text `valid` callback: `check`, a `fn(&str) -> bool`, or
/// `check -> Reason`, a `fn(&str) -> Result<(), Reason>` with `Reason:
/// Display`, whose reason the generated error carries and typekin's Serde
/// rejection appends (ADR 0035, G4). Typekin cannot see a callback's
/// signature, so the reason type is written here.
#[derive(Clone)]
struct TextCallback {
    path: Path,
    reason: Option<Type>,
}

impl Parse for TextCallback {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let path = input.parse()?;
        let reason = match input.peek(syn::Token![->]) {
            true => {
                input.parse::<syn::Token![->]>()?;
                Some(input.parse()?)
            }
            false => None,
        };
        return Ok(Self { path, reason });
    }
}

impl TextCallback {
    /// Whether the callback admits `value`, a `&str`.
    fn condition(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let path = &self.path;
        return match self.reason {
            None => quote! { #path(#value) },
            Some(_) => {
                quote! { ::core::result::Result::is_ok(&#path(#value)) }
            }
        };
    }

    /// [`Self::condition`] in a `const fn`, which cannot drop a reason
    /// that needs a destructor: the result is forgotten instead (it holds
    /// nothing on success).
    fn const_condition(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let path = &self.path;
        return match self.reason {
            None => quote! { #path(#value) },
            Some(_) => quote! {
                {
                    let result = #path(#value);
                    let admitted = ::core::result::Result::is_ok(&result);
                    ::core::mem::forget(result);
                    admitted
                }
            },
        };
    }
}

/// `const fn same(lhs: &str, rhs: &str) -> bool`: `str`'s `==`, which is
/// not `const` on stable, as a byte loop.
fn same_fn() -> TokenStream {
    return quote! {
        const fn same(lhs: &str, rhs: &str) -> bool {
            let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
            if lhs.len() != rhs.len() {
                return false;
            }
            let mut index = 0;
            while index < lhs.len() {
                if lhs[index] != rhs[index] {
                    return false;
                }
                index += 1;
            }
            return true;
        }
    };
}

/// `valid = check` or `valid = [a, check -> Reason]`. Every callback that
/// names a reason names the same type: the generated error carries one.
fn parse_callbacks(input: ParseStream) -> syn::Result<Vec<TextCallback>> {
    let callbacks = zz::one_or_list::<TextCallback>(input)?.vec();
    let mut reasons = callbacks.iter().filter_map(|it| it.reason.as_ref());
    if let Some(first) = reasons.next() {
        let first_text = first.to_token_stream().to_string();
        if let Some(other) =
            reasons.find(|it| it.to_token_stream().to_string() != first_text)
        {
            return other.fail(format!(
                "every reason callback of a text type names the same reason \
                type, which its error carries; the first names `{}`",
                first_text.replace(' ', ""),
            ));
        }
    }
    return Ok(callbacks);
}

/// What a text value must satisfy: `valid = [..]` callbacks or a
/// `domain = {..}` of literals. `Parse` rejects both together.
#[derive(Clone)]
enum TextValidation {
    None,
    Callbacks(Vec<TextCallback>),
    /// `domain = {}` stays valid: it admits no value.
    Values(Vec<LitStr>),
}

impl Debug for TextValidation {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return match self {
            Self::None => formatter.write_str("None"),
            Self::Callbacks(callbacks) => formatter
                .debug_tuple("Callbacks")
                .field(&callbacks.len())
                .finish(),
            Self::Values(values) => formatter
                .debug_tuple("Values")
                .field(&values.len())
                .finish(),
        };
    }
}

impl TextValidation {
    /// What validation demands, for failure messages: `rejected by
    /// {callbacks}` or `not in {"tcp", "udp"}`, each member in `str`'s
    /// `Debug` form whatever its literal's (ADR 0035); `None` without
    /// validation.
    fn verdict(&self) -> Option<String> {
        return match self {
            Self::None => None,
            Self::Callbacks(callbacks) => {
                let paths = callbacks
                    .iter()
                    .map(|it| it.path.clone())
                    .collect::<Vec<_>>();
                Some(format!("rejected by {}", zz::callback_names(&paths)))
            }
            Self::Values(values) => {
                let values = values
                    .iter()
                    .map(|it| format!("{:?}", it.value()))
                    .collect::<Vec<_>>();
                Some(format!("not in {{{}}}", values.join(", ")))
            }
        };
    }

    /// The reason type the callbacks name, if any does.
    fn reason(&self) -> Option<&Type> {
        return self.callbacks().iter().find_map(|it| it.reason.as_ref());
    }

    /// The `valid` callbacks, in declaration order.
    fn callbacks(&self) -> &[TextCallback] {
        return match self {
            Self::Callbacks(callbacks) => callbacks,
            Self::None | Self::Values(_) => &[],
        };
    }
}

/// What failed, for the code that reports it: a constraint, or a `valid`
/// callback with its reason (`None` for a `bool` one).
enum Part {
    Constraint(Rejection),
    Callback(Option<TokenStream>),
}

/// What a variant of the generated error carries.
enum Payload {
    /// `{ length: usize }`.
    Length,
    /// `{ character: char, offset: usize }`.
    Character,
    /// A value of the consumer's type, written by its `Display`: a
    /// `FromStr` error or a callback's reason.
    Foreign(TokenStream),
    None,
}

/// One variant of the enum `error = Name` generates.
struct ErrorVariant {
    name: Ident,
    doc: String,
    payload: Payload,
    /// What `message()` returns for it.
    message: String,
}

impl ErrorVariant {
    fn declaration(&self) -> TokenStream {
        let (name, doc) = (&self.name, format!(" {}", self.doc));
        let fields = match &self.payload {
            Payload::Length => quote! {
                {
                    /// The byte length found.
                    length: usize,
                }
            },
            Payload::Character => quote! {
                {
                    /// The first character rejected.
                    character: char,
                    /// Its byte offset in the text.
                    offset: usize,
                }
            },
            Payload::Foreign(ty) => quote! { (#ty) },
            Payload::None => TokenStream::new(),
        };
        return quote! {
            #[doc = #doc]
            #name #fields,
        };
    }

    /// The `Display` arm: the message, then `: ` and the context.
    fn display(&self) -> TokenStream {
        let (name, message) = (&self.name, &self.message);
        let head = format!("{message}: ");
        return match &self.payload {
            Payload::Length => quote! {
                Self::#name { length } => {
                    formatter.write_str(#head)?;
                    ::core::fmt::Display::fmt(length, formatter)
                }
            },
            Payload::Character => quote! {
                Self::#name { character, .. } => {
                    formatter.write_str(#head)?;
                    ::core::fmt::Display::fmt(&character.escape_debug(), formatter)
                }
            },
            Payload::Foreign(_) => quote! {
                Self::#name(inner) => {
                    formatter.write_str(#head)?;
                    ::core::write!(formatter, "{}", inner)
                }
            },
            Payload::None => quote! {
                Self::#name => formatter.write_str(#message),
            },
        };
    }

    /// The hand-written `Debug` arm, a foreign payload by its `Display`.
    fn debug(&self) -> TokenStream {
        let name = &self.name;
        let text = name.to_string();
        return match &self.payload {
            Payload::Length => quote! {
                Self::#name { length } => formatter
                    .debug_struct(#text)
                    .field("length", length)
                    .finish(),
            },
            Payload::Character => quote! {
                Self::#name { character, offset } => formatter
                    .debug_struct(#text)
                    .field("character", character)
                    .field("offset", offset)
                    .finish(),
            },
            Payload::Foreign(_) => quote! {
                Self::#name(inner) => formatter
                    .debug_tuple(#text)
                    .field(&::core::format_args!("{}", inner))
                    .finish(),
            },
            Payload::None => quote! {
                Self::#name => formatter.write_str(#text),
            },
        };
    }
}

#[derive(Clone)]
pub(crate) struct Cfg {
    pub(crate) konst: Konst,
    /// The explicit `with`/`without` settings, `without = fn_{name}`
    /// included.
    pub(crate) settings: FlagSettings<TextFlag>,
    pub(crate) std: bool,
    pub(crate) tree: Option<marker_tree::Cfg>,
    validation: TextValidation,
    /// `len`, `chars`, `forbid`, `allow`, `case`, and `parsed`, which
    /// combine with `valid` and exclude `domain` (ADR 0045, ADR 0046).
    constraints: Constraints,
    pub(crate) friends: BTreeSet<Friend>,
    pub(crate) flags: TextFlags,
    pub(crate) hide_in: crate::zz_hide::HideIn,
    /// `error = Name`: the error of fallible results, zero-sized unless a
    /// callback names a reason.
    pub(crate) error: zz::ErrorChoice,
    /// `noun = "..."` and `message = "..."`.
    wording: zz::Wording,
    /// `enforcement = ...`: `lax` checks panicking ingress only with debug
    /// assertions, `strict` checks index arguments before a `String`
    /// operation would panic on them; `None` is `invariant`.
    pub(crate) enforcement: Option<(Enforcement, Span)>,
    /// `rt_path = PATH`: where `with = rt` finds the runtime traits.
    rt_path: Option<Path>,
    /// `lit_name = ident`: overrides the literal macro's name.
    lit_name: Option<Ident>,
    /// `lit_path = crate::…::Type`: the path the literal macro expands to.
    lit_path: Option<Path>,
}

impl Cfg {
    pub(crate) fn konst_for(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self
            .settings
            .konsts()
            .konst_for(flags, || self.konst.enables(flags));
    }

    /// `::std::#path`, or `::alloc::#path` without `std`.
    fn alloc_path(
        &self,
        path: TokenStream,
    ) -> TokenStream {
        return alloc_path(self.std, path);
    }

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

    fn parse_friends(
        &mut self,
        input: ParseStream,
    ) -> syn::Result<()> {
        let mut friends = BTreeSet::new();

        for friend in zz::one_or_list::<Friend>(input)? {
            TEXT.check(&friend)?;
            if friend.capabilities.is_empty() {
                return friend.ty.path().fail(
                    "a text friend without capabilities generates nothing; \
                    declare `conversion(Type) -> Make`",
                );
            }
            let has_make = friend.has(Capability::Make);

            if has_make && friend.conv.is_none() && friend.typekin.is_none() {
                return input.span().fail(
                    "text Make friend requires `conversion(Type) -> Make`",
                );
            }
            let span = friend.ty.path().span();
            if !friends.insert(friend) {
                return span.fail("duplicated text friend");
            }
        }
        check_typekin(&friends)?;
        TEXT.reject(&friends)?;

        self.friends = friends;
        return Ok(());
    }

    /// Fails at `rest` when a `valid` or `domain` is already set.
    fn check_no_validation(
        &self,
        rest: ParseStream,
    ) -> syn::Result<()> {
        if !matches!(self.validation, TextValidation::None) {
            rest.span()
                .fail("`valid` and `domain` cannot be used together")?;
        }
        return Ok(());
    }

    /// Fails at `span`, a key's value, when `domain` meets a constraint
    /// key: a literal domain already decides every value.
    fn check_domain_alone(
        &self,
        span: Span,
    ) -> syn::Result<()> {
        if matches!(self.validation, TextValidation::Values(_))
            && self.constraints.any()
        {
            span.fail(
                "`domain` lists every value; it cannot be combined with \
                `len`, `chars`, `forbid`, `allow`, `case`, or `parsed`",
            )?;
        }
        return Ok(());
    }

    fn has_validation(&self) -> bool {
        return !matches!(self.validation, TextValidation::None)
            || self.constraints.any();
    }

    /// Whether a rejection reports more than one static message or carries
    /// context beyond the value: declarative constraints, `parsed`, or a
    /// callback's reason. Such a type's `error = Name` is an enum, and its
    /// Serde rejection names the part that failed.
    fn reports_parts(&self) -> bool {
        return self.constraints.any() || self.validation.reason().is_some();
    }

    /// What validation demands, for the messages of panics and of the
    /// zero-sized error: a literal domain's verdict, or `not a T` for
    /// `parsed`, then `rejected by` each rejecting key and callback, joined
    /// by `or` as integral joins its domain and callbacks.
    fn verdict(&self) -> Option<String> {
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
        let callbacks = self
            .validation
            .callbacks()
            .iter()
            .map(|it| it.path.clone())
            .collect::<Vec<_>>();
        if !callbacks.is_empty() {
            rejecting.push(zz::callback_names(&callbacks));
        }
        let rejecting = (!rejecting.is_empty())
            .then(|| format!("rejected by {}", rejecting.join(", ")));
        let parts = parsed.into_iter().chain(rejecting).collect::<Vec<_>>();
        return (!parts.is_empty()).then(|| parts.join(" or "));
    }

    /// The `enforcement` level, `invariant` by default.
    fn enforcement(&self) -> Enforcement {
        return self
            .enforcement
            .map_or(Enforcement::Invariant, |(it, _)| it);
    }

    /// The runtime of `with = rt`, at `rt_path` or `::typekin::rt`.
    pub(crate) fn rt(&self) -> Option<Rt> {
        return self
            .flags
            .has(TextFlag::Rt)
            .then(|| Rt::new(self.rt_path.as_ref()));
    }

    /// `rt_path` only says where `with = rt` finds the runtime; under `rt`,
    /// the reads are as `const` as `Text`'s impl (`konst_rt`). Removals are
    /// `TextMaker::make_forwards`'s, which knows the owner.
    fn check_rt(&self) -> syn::Result<()> {
        if let Some(path) = &self.rt_path
            && !self.flags.has(TextFlag::Rt)
        {
            return path.fail("`rt_path` needs `with = rt`");
        }
        if !self.flags.has(TextFlag::Rt) {
            return Ok(());
        }
        return check_runtime_konsts(
            self.settings.konsts(),
            self.konst_for(&[Konsts::Rt]),
        );
    }

    /// Whether the literal macro (`zz_lit`) is generated. Its check is a
    /// `const fn` by `konst_text_access`; by default it is generated
    /// exactly when the whole validation is typekin's own const code (a
    /// literal `domain` or declarative constraints): typekin cannot know
    /// whether a `valid` callback is `const`, and `parsed` calls
    /// `FromStr`, which is not.
    fn lit_macro(&self) -> syn::Result<bool> {
        let konst = self.konst_for(&[Konsts::TextAccess]);
        let enabled = match self.settings.flag(TextFlag::LitMacro) {
            Some((true, span)) if !konst => {
                return span.fail(
                    "`lit_macro` needs a const literal check \
                    (`konst_text_access`); remove `konst = none` or add \
                    `without = lit_macro`",
                );
            }
            Some((true, span)) if self.constraints.parsed.is_some() => {
                return span.fail(
                    "`lit_macro` checks the literal in a `const`, and \
                    `parsed` calls `FromStr`, which is not const; remove \
                    `with = lit_macro`",
                );
            }
            Some((enabled, _)) => enabled,
            None => {
                konst
                    && self.has_validation()
                    && self.validation.callbacks().is_empty()
                    && self.constraints.parsed.is_none()
            }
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

    /// The `Default` typekin generates. `#[derive(Default)]` builds `""`
    /// without a runtime check, so the validation must admit it: no
    /// validation, a domain holding `""`, or declarative constraints whose
    /// `len` admits it. `with = default_or_panic` validates `""` at
    /// runtime instead, which only `valid` callbacks and `parsed` need:
    /// typekin decides every other validation here.
    fn check_default(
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
            return match &self.validation {
                TextValidation::Values(values)
                    if !values.iter().any(|it| it.value().is_empty()) =>
                {
                    span.fail(
                        "`default_or_panic` would always panic: the domain \
                        does not admit \"\"",
                    )
                }
                _ if !self.constraints.admits_empty() => span.fail(
                    "`default_or_panic` would always panic: `len` does not \
                    admit \"\"",
                ),
                _ if opaque => Ok(()),
                _ => span.fail(
                    "`default_or_panic` is for `valid` callbacks and \
                    `parsed`; the validation admits \"\", so use \
                    `#[derive(Default)]`",
                ),
            };
        }
        let Some(derive) = derive
        else {
            return Ok(());
        };

        return match &self.validation {
            TextValidation::Values(values)
                if values.iter().any(|it| it.value().is_empty()) =>
            {
                Ok(())
            }
            TextValidation::Values(_) => derive.fail(
                "`Default` builds \"\", which the domain does not admit; \
                add \"\" to the domain or remove `Default`",
            ),
            TextValidation::Callbacks(_) => derive.fail(
                "`Default` cannot be derived with a `valid` callback; use \
                `with = default_or_panic` for a `Default` that panics when \
                validation rejects \"\", or implement `Default` by hand",
            ),
            TextValidation::None if self.constraints.parsed.is_some() => derive
                .fail(
                    "`Default` cannot be derived with `parsed`; use \
                    `with = default_or_panic` for a `Default` that panics \
                    when \"\" does not parse, or implement `Default` by hand",
                ),
            TextValidation::None if !self.constraints.admits_empty() => derive
                .fail(
                    "`Default` builds \"\", which `len` does not admit; \
                    remove `Default`",
                ),
            TextValidation::None => Ok(()),
        };
    }

    pub(crate) fn new(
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
            error: zz::ErrorChoice::Unit,
            wording: zz::Wording::default(),
            enforcement: None,
            rt_path: None,
            lit_name: None,
            lit_path: None,
        };
    }
}

impl Debug for Cfg {
    fn fmt(
        &self,
        formatter: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        return formatter
            .debug_struct("TextCfg")
            .field("konst", &self.konst)
            .field("std", &self.std)
            .field("validation", &self.validation)
            .field("constraints", &self.constraints.any())
            .field("tree", &self.tree.is_some())
            .field("friends", &self.friends)
            .field("flags", &self.flags)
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
        let mut this = Self::new(Konst::default(), true);

        zz::parse_inner(input, zz::Site::Text, |attr, rest| {
            match attr {
                Key::Std => this.std = rest.parse::<LitBool>()?.value,
                Key::Konst => {
                    this.konst = rest.parse()?;
                }
                Key::Error => this.error = zz::parse_error(rest)?,
                Key::Noun | Key::Message => {
                    return this.wording.parse_attr(attr, rest);
                }
                Key::Enforcement => {
                    let span = rest.span();
                    this.enforcement = Some((zz::parse_choice(rest)?, span));
                }
                Key::Valid => {
                    this.check_no_validation(rest)?;
                    // `valid = []` validates nothing, as no `valid`.
                    let callbacks = parse_callbacks(rest)?;
                    if !callbacks.is_empty() {
                        this.validation = TextValidation::Callbacks(callbacks);
                    }
                }
                Key::Domain => {
                    this.check_no_validation(rest)?;
                    let span = rest.span();
                    this.validation =
                        TextValidation::Values(Self::parse_values(rest)?);
                    this.check_domain_alone(span)?;
                }
                key if Constraints::takes(key) => {
                    let span = rest.span();
                    this.constraints.parse_attr(key, rest)?;
                    this.check_domain_alone(span)?;
                }
                Key::Friend => this.parse_friends(rest)?,
                Key::Tree => {
                    this.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
                }
                Key::HideIn => this.hide_in = rest.parse()?,
                Key::RtPath => this.rt_path = Some(rest.parse()?),
                Key::LitName => this.lit_name = Some(rest.parse()?),
                Key::LitPath => this.lit_path = Some(rest.parse()?),
                Key::With => this.settings.parse(rest, true, &GRAMMAR)?,
                Key::Without => this.settings.parse(rest, false, &GRAMMAR)?,
                _ => return Ok(false),
            }

            return Ok(true);
        })?;
        this.settings.apply(&mut this.flags);
        this.constraints.check()?;
        this.check_rt()?;

        return Ok(this);
    }
}

/// A name text generates.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum TextName {
    /// `TextMake`: the friend protocol's trait.
    MakeTrait,
    /// `EMPTY`: the empty text a consumed `#[derive(Default)]` builds.
    EmptyConst,
    /// A forward, keyed as `without = fn_*` is.
    Fn(Form, FnName),
    /// `error = Name`: the error of fallible results, zero-sized or an
    /// enum of what failed. Only a chosen name is generated.
    Error,
    /// `__TYPEKIN_TEXT_V1_VALUES`: the literal domain a text type
    /// publishes for `typekin` friends.
    SourceValues,
    /// `__TYPEKIN_TEXT_V1_LAX`: whether a source's validation is `lax`.
    SourceLax,
    /// `__TYPEKIN_TEXT_V1_LENGTH`: the inclusive byte-length bounds of a
    /// source's values (ADR 0045).
    SourceLength,
    /// `__TYPEKIN_TEXT_V1_CHARS`: the characters a source's values hold,
    /// as sorted ranges of code points (ADR 0045).
    SourceChars,
    /// `__TYPEKIN_TEXT_IMPLIED_{n}`: whether the `n`th `typekin` friend's
    /// published domain implies this one.
    TypekinImplied(usize),
    /// The private scan for the first character the character constraints
    /// reject.
    CharacterScan,
    /// `parsed`: the value as its `parsed = T` (ADR 0046).
    Parsed,
    /// `__typekin_literal`: the literal macro's hidden const check, which
    /// returns a proof of the literal's validity.
    LiteralCheck,
    /// `__typekin_literal_proven`: the literal macro's hidden runtime
    /// constructor from that proof, without validation.
    LiteralProven,
    /// `__{Type}Literal`: the proof, which only the check builds.
    LiteralProof,
    /// `__TYPEKIN_TEXT_V1_OWNER`: the index of a source's owner
    /// (`TextOwner`), which a `&'static str` target checks (ADR 0056).
    SourceOwner,
    /// `TextOwnerInto`: the private trait that converts a `typekin`
    /// friend's value to this text's owner (ADR 0056).
    OwnerTrait,
}

impl NameKey for TextName {
    type Owner = Ident;

    fn default_name(
        self,
        owner: &Ident,
    ) -> String {
        return match self {
            Self::MakeTrait => "TextMake".to_string(),
            Self::EmptyConst => "EMPTY".to_string(),
            Self::Fn(form, function) => {
                format!("{}{}", form.prefix(), function.name())
            }
            Self::Error => format!("{}Error", owner.unraw()),
            Self::SourceValues => "__TYPEKIN_TEXT_V1_VALUES".to_string(),
            Self::SourceLax => "__TYPEKIN_TEXT_V1_LAX".to_string(),
            Self::SourceLength => "__TYPEKIN_TEXT_V1_LENGTH".to_string(),
            Self::SourceChars => "__TYPEKIN_TEXT_V1_CHARS".to_string(),
            Self::TypekinImplied(index) => {
                format!("__TYPEKIN_TEXT_IMPLIED_{index}")
            }
            Self::CharacterScan => "__typekin_rejected_character".to_string(),
            Self::Parsed => "parsed".to_string(),
            Self::LiteralCheck => "__typekin_literal".to_string(),
            Self::LiteralProven => "__typekin_literal_proven".to_string(),
            Self::LiteralProof => format!("__{}Literal", owner.unraw()),
            Self::SourceOwner => "__TYPEKIN_TEXT_V1_OWNER".to_string(),
            Self::OwnerTrait => "TextOwnerInto".to_string(),
        };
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

pub(crate) struct TextMaker {
    item: ItemStruct,
    ty: Ident,
    /// What the field holds the text in (ADR 0056).
    owner: TextOwner,
    /// The owner's type, `String`, `Box` and `Arc` by their `std` or
    /// `alloc` path.
    raw: TokenStream,
    /// `::std::string::String`, or `::alloc::string::String` without `std`:
    /// what Serde reads.
    ty_string: TokenStream,
    cfg: Cfg,
    names: ResolvedNames<TextName>,
    /// The `Default` taken from the item's `#[derive]`, which typekin
    /// generates instead.
    default: Option<Path>,
    messages: zz::Messages,
    /// The error of fallible results, as a type and as its value: `()`, or
    /// the unit struct of `error = Name`.
    error: TokenStream,
}

impl TextMaker {
    pub(crate) fn new(
        mut item: ItemStruct,
        mut cfg: Cfg,
    ) -> syn::Result<Self> {
        reject_generics(
            &item.generics,
            "text does not support generic structs",
        )?;
        let shape_error = "expected a tuple struct with exactly one String, \
            Box<str>, Arc<str>, or &'static str field";
        let field = match &item.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                &fields.unnamed[0]
            }
            Fields::Unit => return item.ident.fail(shape_error),
            fields => return fields.fail(shape_error),
        };
        let Some(owner) = TextOwner::of(&field.ty)
        else {
            return field.ty.fail(shape_error);
        };
        Self::check_owner(owner, &mut cfg)?;
        let default = zz::take_derive(&mut item.attrs, &zz::DEFAULT_TRAIT)?;
        cfg.check_default(default.as_ref())?;
        zz::reject_needless_error(
            &cfg.error,
            cfg.has_validation(),
            "a `domain`, `len`, `chars`, `forbid`, `case`, `parsed`, or a \
            `valid` callback",
        )?;
        let lit_macro = cfg.lit_macro()?;
        cfg.flags.set(TextFlag::LitMacro, lit_macro);
        let mut names = Names::default();
        if let Some(name) = cfg.error.named() {
            names.choose(TextName::Error, name.clone());
        }
        let names = names.resolve(item.ident.clone(), BTreeSet::new());
        let error = match cfg.error.named() {
            Some(_) => names.get(TextName::Error).to_token_stream(),
            None => quote! { () },
        };
        let messages = zz::Messages::new(
            &item.ident,
            cfg.verdict(),
            String::new(),
            &cfg.wording,
        );

        return Ok(Self {
            ty: item.ident.clone(),
            owner,
            raw: owner.raw(cfg.std),
            names,
            ty_string: cfg.alloc_path(quote! { string::String }),
            item,
            cfg,
            default,
            messages,
            error,
        });
    }

    /// What the owner cannot have (ADR 0056): an explicit `konst_*` it
    /// cannot make `const` and an explicit `from_str` are errors at the
    /// flag; by default `from_str` is off where the owner cannot be built
    /// from a `&str`. `parsed` is never `const`, so beside a `const`
    /// `try_make` (a `&'static str` text by `konst_try_make`) it is an
    /// error at its type.
    fn check_owner(
        owner: TextOwner,
        cfg: &mut Cfg,
    ) -> syn::Result<()> {
        let konsts = cfg.settings.konsts();
        for konst in KonstFamily::Text.konsts() {
            if let Some((true, span)) = konsts.get(konst)
                && let Some(refusal) = owner.konst_refusal(konst)
            {
                return span.fail(format!(
                    "`{}` text cannot have `{}`: {refusal}",
                    owner.name(),
                    konst.flag(),
                ));
            }
        }
        if !owner.builds_from_str() {
            if let Some((true, span)) = cfg.settings.flag(TextFlag::FromStr) {
                return span.fail(format!(
                    "`{}` text cannot implement `FromStr`: the input does \
                    not live for `'static`",
                    owner.name(),
                ));
            }
            cfg.flags.set(TextFlag::FromStr, false);
        }
        if let Some(parsed) = &cfg.constraints.parsed
            && owner.ingress_konsts()[0] == Konsts::TryMake
            && cfg.konst_for(owner.ingress_konsts())
        {
            return parsed.ty.fail(format!(
                "`parsed` calls `FromStr`, which is not const, and a `{}` \
                text's `try_make` is const by `konst_try_make`; add \
                `without = konst_try_make`",
                owner.name(),
            ));
        }
        return Ok(());
    }

    /// Whether `flags` make their functions `const`: the first of them
    /// decides whether the owner allows it at all, then the configuration.
    fn konst(
        &self,
        flags: &[Konsts],
    ) -> bool {
        return self.owner.allows(flags[0]) && self.cfg.konst_for(flags);
    }

    /// Whether `try_make`, `is_valid`, `into_inner`, and the error's
    /// `message()` are `const`: `konst_try_make` for a `&'static str` text,
    /// `konst_text` for the others.
    fn ingress_konst(&self) -> bool {
        return self.konst(self.owner.ingress_konsts());
    }

    /// The error of `error = Name`, declared with `visibility` beside the
    /// type, and its name: zero-sized, or an enum of what failed.
    fn ekran_error(
        &self,
        visibility: &syn::Visibility,
    ) -> Option<(TokenStream, Ident)> {
        self.cfg.error.named()?;
        let name = self.names.get(TextName::Error);
        let doc = format!(" Why a [`{}`] could not be built.", self.ty.unraw());
        let error = match self.cfg.reports_parts() {
            true => self.parts_error(&name, visibility, &doc),
            false => zz::unit_error(
                &name,
                visibility,
                &doc,
                &self.messages.panic(Failure::Value),
                self.ingress_konst(),
            ),
        };
        return Some((error, name));
    }

    /// The variants of the enum `error = Name` generates, in check order:
    /// `Length`, one per character constraint (`Chars`, `Forbid`, `Case`),
    /// `Parse`, then `Invalid` for a `bool` callback's rejection and
    /// `Rejected` for a callback's reason, each present only where the
    /// configuration can fail that way.
    fn error_variants(&self) -> Vec<ErrorVariant> {
        let constraints = &self.cfg.constraints;
        let mut variants = Vec::new();
        if constraints.length_verdict().is_some() {
            variants.push(ErrorVariant {
                name: format_ident!("Length"),
                doc: "The byte length lies outside `len`.".to_string(),
                payload: Payload::Length,
                message: self.length_message(),
            });
        }
        for rule in constraints.char_rules() {
            variants.push(ErrorVariant {
                name: rule.variant(),
                doc: format!(
                    "`{}` rejects a character: the first one, at its byte \
                    offset.",
                    rule.key().name(),
                ),
                payload: Payload::Character,
                message: self.character_message(rule),
            });
        }
        if let Some(parsed) = &constraints.parsed {
            variants.push(ErrorVariant {
                name: format_ident!("Parse"),
                doc: "The text does not parse: the `FromStr` error."
                    .to_string(),
                payload: Payload::Foreign(parsed.error()),
                message: self.parsed_message(),
            });
        }
        let callbacks = self.cfg.validation.callbacks();
        if callbacks.iter().any(|it| it.reason.is_none()) {
            variants.push(ErrorVariant {
                name: format_ident!("Invalid"),
                doc: "A callback without a reason rejected the text."
                    .to_string(),
                payload: Payload::None,
                message: self.callbacks_message(),
            });
        }
        if let Some(reason) = self.cfg.validation.reason() {
            variants.push(ErrorVariant {
                name: format_ident!("Rejected"),
                doc: "A callback rejected the text, saying why.".to_string(),
                payload: Payload::Foreign(reason.to_token_stream()),
                message: self.callbacks_message(),
            });
        }
        return variants;
    }

    /// `DisplayName: length not in 3..=30`.
    fn length_message(&self) -> String {
        let verdict = self.cfg.constraints.length_verdict().unwrap_or_default();
        return self.messages.rejection(Failure::TextLength, &verdict);
    }

    /// `ToolId: character not allowed by forbid`.
    fn character_message(
        &self,
        rule: CharRule,
    ) -> String {
        let verdict = format!("not allowed by {}", rule.key().name());
        return self.messages.rejection(Failure::TextCharacter, &verdict);
    }

    /// `BindAddress: text not a SocketAddr`.
    fn parsed_message(&self) -> String {
        let verdict = self
            .cfg
            .constraints
            .parsed
            .as_ref()
            .map(|it| it.verdict())
            .unwrap_or_default();
        return self.messages.rejection(Failure::TextParsed, &verdict);
    }

    /// `Username: value rejected by check`: the callbacks' own message,
    /// beside the other parts of a validation.
    fn callbacks_message(&self) -> String {
        let paths = self
            .cfg
            .validation
            .callbacks()
            .iter()
            .map(|it| it.path.clone())
            .collect::<Vec<_>>();
        let verdict = format!("rejected by {}", zz::callback_names(&paths));
        return self.messages.rejection(Failure::Value, &verdict);
    }

    /// The error of a validation with parts (ADR 0035, G4; ADR 0045, ADR
    /// 0046): an enum with a variant per way to fail. Each variant has its
    /// own `message()`, and `Display` appends its context: the length, the
    /// character (escaped as `char::escape_debug` does), the `FromStr`
    /// error, or the reason. Without a foreign payload it derives what the
    /// zero-sized error does; with one it needs nothing of the payload but
    /// `Display`: `Debug` writes the payload by it, and nothing is derived.
    fn parts_error(
        &self,
        name: &Ident,
        visibility: &syn::Visibility,
        doc: &str,
    ) -> TokenStream {
        let konst = Konst::konst(self.ingress_konst());
        let variants = self.error_variants();
        let foreign = variants
            .iter()
            .any(|it| matches!(it.payload, Payload::Foreign(_)));
        let declarations = variants.iter().map(ErrorVariant::declaration);
        let messages = variants.iter().map(|it| {
            let (variant, message) = (&it.name, &it.message);
            return quote! { Self::#variant { .. } => #message, };
        });
        let displays = variants.iter().map(ErrorVariant::display);
        let debug = foreign.then(|| {
            let arms = variants.iter().map(ErrorVariant::debug);
            return quote! {
                impl ::core::fmt::Debug for #name {
                    fn fmt(
                        &self,
                        formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        return match self {
                            #(#arms)*
                        };
                    }
                }
            };
        });
        let derive = (!foreign).then(|| {
            return quote! {
                #[::core::prelude::v1::derive(
                    ::core::clone::Clone,
                    ::core::marker::Copy,
                    ::core::fmt::Debug,
                    ::core::cmp::PartialEq,
                    ::core::cmp::Eq,
                    ::core::hash::Hash,
                )]
            };
        });
        return quote! {
            #[doc = #doc]
            #derive
            #visibility enum #name {
                #(#declarations)*
            }

            impl #name {
                /// What failed, naming the type and the part of its
                /// validation that rejected the text.
                #[must_use]
                #[inline(always)]
                pub #konst fn message(&self) -> &'static str {
                    return match self {
                        #(#messages)*
                    };
                }
            }

            #debug

            impl ::core::fmt::Display for #name {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return match self {
                        #(#displays)*
                    };
                }
            }

            impl ::core::error::Error for #name {}
        };
    }

    /// The generated error when it is an enum of what failed.
    fn parts_error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        return self
            .cfg
            .reports_parts()
            .then(|| self.names.get(TextName::Error));
    }

    /// `Err(Name::Variant ..)` for `part`.
    fn part_error(
        name: &Ident,
        part: Part,
    ) -> TokenStream {
        let error = match part {
            Part::Constraint(Rejection::Length { length }) => {
                quote! { #name::Length { length: #length } }
            }
            Part::Constraint(Rejection::Character {
                rule,
                character,
                offset,
            }) => {
                let variant = rule.variant();
                quote! {
                    #name::#variant {
                        character: #character,
                        offset: #offset,
                    }
                }
            }
            Part::Constraint(Rejection::Parsed { error }) => {
                quote! { #name::Parse(#error) }
            }
            Part::Callback(None) => quote! { #name::Invalid },
            Part::Callback(Some(reason)) => quote! { #name::Rejected(#reason) },
        };
        return quote! { ::core::result::Result::Err(#error) };
    }

    /// `is_valid`'s body over `value`, a `&str`. A literal domain compares
    /// with `==`, or, where `konst_try_make` makes it `const` on stable,
    /// with the byte loop `same` (`str`'s `==` is not `const` there).
    fn validation_condition(&self) -> TokenStream {
        if let TextValidation::Values(values) = &self.cfg.validation {
            let stable = self.konst(&[Konsts::TryMake]) && self.ingress_konst();
            let same = stable.then(same_fn);
            let members = values
                .iter()
                .map(|value| match stable {
                    true => quote! { same(value, #value) },
                    false => quote! { value == #value },
                })
                .reduce(|left, right| quote! { (#left) || (#right) })
                .unwrap_or_else(|| quote! { false });
            return quote! {
                #same
                #members
            };
        }
        let value = quote! { value };
        let mut conjuncts = self.declared_conditions(&value);
        conjuncts.extend(self.rest_conditions(&value));
        let validation = zz::Validation::calls(conjuncts);
        return quote! { #validation };
    }

    /// The declarative conjuncts on `value`, a `&str` (length, then
    /// characters), which a `typekin` friend's published shape can imply.
    fn declared_conditions(
        &self,
        value: &TokenStream,
    ) -> Vec<TokenStream> {
        let scan = self.names.get(TextName::CharacterScan);
        return self.cfg.constraints.declared_conditions(&scan, value);
    }

    /// The conjuncts on `value`, a `&str`, that only a call decides:
    /// `parsed`, then each `valid` callback in declaration order.
    fn rest_conditions(
        &self,
        value: &TokenStream,
    ) -> Vec<TokenStream> {
        let parsed = self.cfg.constraints.parsed_condition(value);
        let callbacks = self
            .cfg
            .validation
            .callbacks()
            .iter()
            .map(|it| it.condition(value));
        return parsed.into_iter().chain(callbacks).collect();
    }

    /// Each `valid` callback on `text`, a `&str`, in declaration order, as
    /// statements that return `fail(reason)` at the first rejection:
    /// `reason` is bound to the reason of a callback that names one, and
    /// `None` for a `bool` callback. For the ingress that keeps the reason
    /// (`try_make` with its error, Serde), which a `bool` condition cannot.
    fn reason_checks(
        &self,
        text: &TokenStream,
        fail: impl Fn(Option<TokenStream>) -> TokenStream,
    ) -> TokenStream {
        return self
            .cfg
            .validation
            .callbacks()
            .iter()
            .map(|callback| {
                let path = &callback.path;
                return match callback.reason {
                    None => {
                        let fail = fail(None);
                        quote! {
                            if !#path(#text) {
                                return #fail;
                            }
                        }
                    }
                    Some(_) => {
                        let fail = fail(Some(quote! { reason }));
                        quote! {
                            if let ::core::result::Result::Err(reason) = #path(#text) {
                                return #fail;
                            }
                        }
                    }
                };
            })
            .collect();
    }

    /// Every check of `text`, a `&str`, in order (length, characters,
    /// `parsed`, callbacks), as statements that return `fail(part)` at the
    /// first rejection: for the ingress that reports which part failed
    /// (`try_make` with its error, Serde).
    fn part_checks(
        &self,
        text: &TokenStream,
        fail: impl Fn(Part) -> TokenStream,
    ) -> TokenStream {
        let scan = self.names.get(TextName::CharacterScan);
        let constraints = self
            .cfg
            .constraints
            .rejections(&scan, text, |it| fail(Part::Constraint(it)));
        let callbacks =
            self.reason_checks(text, |reason| fail(Part::Callback(reason)));
        return quote! {
            #constraints
            #callbacks
        };
    }

    /// `parsed(&self) -> T`: the value parsed again. Validation parsed it,
    /// so the `Err` arm is typekin's invariant, reached only by a `lax`
    /// release build or a `FromStr` that changes its answer.
    fn make_parsed(&self) -> TokenStream {
        let Some(parsed) = &self.cfg.constraints.parsed
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let target = &parsed.ty;
        let name = self.names.get(TextName::Parsed);
        let value = zz::unwrap_or_panic(
            parsed.parse_call(&self.owner.as_str(&quote! { self.0 })),
            "typekin parsed text invariant violated",
        );
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(true, Output::Value);

        return quote! {
            impl #ty {
                /// The text parsed as the type of `parsed`, again.
                #must_use
                #[inline(always)]
                #track_caller
                pub fn #name(&self) -> #target {
                    return #value;
                }
            }
        };
    }

    /// `try_make`'s body over `value`, which the runtime's `try_construct`
    /// shares: the part checks of a reporting error, else the validation.
    fn try_make_body(&self) -> TokenStream {
        let is_valid = [syn::parse_quote! { Self::is_valid }];
        let text = self.owner.as_str(&quote! { value });
        return match self.parts_error_name() {
            Some(name) => {
                let checks = self
                    .part_checks(&text, |part| Self::part_error(&name, part));
                quote! {
                    #checks
                    return ::core::result::Result::Ok(Self(value));
                }
            }
            None => zz::Validation::new(None, &is_valid, &text).construct(
                zz::Check::Validate,
                zz::OnInvalid::Err(self.error.clone()),
                quote! { Self(value) },
            ),
        };
    }

    /// Under `rt`, the runtime's traits: `Typekin`, whose `try_construct` is
    /// `try_make`'s body, and `Text`, with the field as `as_str`; a
    /// `String` text also `TextString`, with the field as `as_string`, and
    /// `TextEdit`, whose `STRICT` says whether its edits test an index
    /// first.
    fn make_rt(&self) -> TokenStream {
        let Some(rt) = self.cfg.rt()
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let konst = Konst::konst(self.konst(&[Konsts::Rt]));
        let try_make = self.try_make_body();
        let parts = BaseParts {
            raw: self.raw.clone(),
            error: self.error.clone(),
            try_construct: (
                None,
                quote! {
                    let value = it;
                    #try_make
                },
            ),
            raw_body: quote! { return self.0; },
        };
        let base = rt.base_items(parts, &self.messages);
        let (typekin, text) = (rt.item("Typekin"), rt.item("Text"));
        let as_str = self.owner.as_str(&quote! { self.0 });
        let string = self.owner.has(TextGroup::StringRead).then(|| {
            let string = rt.item("TextString");
            return quote! {
                #konst impl #string for #ty {
                    #[inline(always)]
                    fn as_string(&self) -> &#ty_string {
                        return &self.0;
                    }
                }
            };
        });
        let edit = self.owner.has(TextGroup::Edit).then(|| {
            let edit = rt.item("TextEdit");
            let strict = self.cfg.enforcement() == Enforcement::Strict;
            return quote! {
                impl #edit for #ty {
                    const STRICT: bool = #strict;
                }
            };
        });
        return quote! {
            #konst impl #typekin for #ty {
                #base
            }

            #konst impl #text for #ty {
                #[inline(always)]
                fn as_str(&self) -> &str {
                    return #as_str;
                }
            }

            #string

            #edit
        };
    }

    /// `is_valid`, `try_make`, `into_inner`, the character scan the
    /// validation calls, and as far as the owner has them `try_from_str`
    /// and `map`.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let raw = &self.raw;
        let ty_string = &self.ty_string;
        let konst = Konst::konst(self.ingress_konst());
        let error = &self.error;
        let validation = self.validation_condition();
        let scan = self
            .cfg
            .constraints
            .scan_fn(&self.names.get(TextName::CharacterScan));
        let try_make = self.try_make_body();
        let try_from_str = self
            .owner
            .copy_of(self.cfg.std, &quote! { value })
            .map(|value| {
                return quote! {
                    #[inline(always)]
                    pub fn try_from_str(
                        value: &str,
                    ) -> ::core::result::Result<Self, #error> {
                        return Self::try_make(#value);
                    }
                };
            });
        let map = self.owner.is_string().then(|| {
            return quote! {
                #[inline(always)]
                pub fn map<F>(
                    self,
                    function: F,
                ) -> ::core::result::Result<Self, #error>
                where
                    F: ::core::ops::FnOnce(&mut #ty_string),
                {
                    let mut value = self.0;
                    function(&mut value);
                    return Self::try_make(value);
                }
            };
        });

        return quote! {
            impl #ty {
                #scan

                #[must_use]
                #[inline(always)]
                #konst fn is_valid(value: &str) -> bool {
                    #validation
                }

                #[inline(always)]
                pub #konst fn try_make(
                    value: #raw,
                ) -> ::core::result::Result<Self, #error> {
                    #try_make
                }

                #try_from_str

                #map

                #[must_use]
                #[inline(always)]
                pub #konst fn into_inner(self) -> #raw {
                    return self.0;
                }
            }
        };
    }

    /// The literal macro's hidden check and constructor. The check, a
    /// `const fn` on a `&'static str`, validates as `try_make` does
    /// (`domain` membership as a byte loop, then the declarative
    /// constraints and the callbacks) and returns the proof, which only it
    /// builds; the constructor builds the owner from a proof without
    /// validation, which a `debug_assert!` still checks. A `&'static str`
    /// text keeps the literal, so its constructor is as `const` as
    /// `try_make`, and the macro yields a constant (ADR 0056).
    fn make_literal(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return TokenStream::new();
        }
        let check = self.names.get(TextName::LiteralCheck);
        let proven = self.names.get(TextName::LiteralProven);
        let proof = self.names.get(TextName::LiteralProof);
        let value = quote! { value };
        let (same, conjuncts) = match &self.cfg.validation {
            TextValidation::Values(values) => {
                let member = values
                    .iter()
                    .map(|it| quote! { same(value, #it) })
                    .reduce(|left, right| quote! { #left || #right })
                    .unwrap_or_else(|| quote! { false });
                (Some(same_fn()), vec![member])
            }
            TextValidation::Callbacks(_) | TextValidation::None => {
                let mut conjuncts = self.declared_conditions(&value);
                conjuncts.extend(
                    self.cfg
                        .validation
                        .callbacks()
                        .iter()
                        .map(|it| it.const_condition(&value)),
                );
                (None, conjuncts)
            }
        };
        let checked = zz::Validation::calls(conjuncts).construct(
            zz::Check::Validate,
            zz::OnInvalid::None,
            quote! { #proof(value) },
        );
        let violated = "typekin literal proof violated";
        let assertion = self
            .cfg
            .has_validation()
            .then(|| quote! { Self::is_valid(proof.0) });
        let built = TextOwner::StaticStr
            .converted_to(self.owner, self.cfg.std, &quote! { proof.0 })
            .expect("a `&'static str` converts to every owner");
        let made = zz::Validation::calls(assertion.into_iter().collect())
            .construct(
                zz::Check::DebugOnly(violated),
                zz::OnInvalid::Panic(violated.to_string()),
                quote! { Self(#built) },
            );
        let konst =
            Konst::konst(!self.owner.builds_from_str() && self.ingress_konst());
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        let ty = &self.ty;

        return quote! {
            impl #ty {
                /// The literal macro's check: `value`'s proof when
                /// validation admits it.
                #[doc(hidden)]
                #must_use
                #[inline(always)]
                pub const fn #check(
                    value: &'static str,
                ) -> ::core::option::Option<#proof> {
                    #same
                    #checked
                }

                /// The literal macro's value, built from a proof without
                /// validation; debug builds still check it.
                #[doc(hidden)]
                #must_use
                #[inline(always)]
                pub #konst fn #proven(proof: #proof) -> Self {
                    #made
                }
            }
        };
    }

    /// The proof the literal macro's check returns, declared with
    /// `visibility` beside the type, and its name: its `&'static str` field
    /// is private, so only the check builds one.
    fn literal_proof(
        &self,
        visibility: &syn::Visibility,
    ) -> Option<(TokenStream, Ident)> {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return None;
        }
        let name = self.names.get(TextName::LiteralProof);
        let doc = format!(
            " A literal that [`{}`]'s validation admits; only its literal \
            check builds one.",
            self.ty.unraw(),
        );
        let allows = lint_allows(TEXT_LINTS);
        let proof = quote! {
            #[doc = #doc]
            #[doc(hidden)]
            #allows
            #visibility struct #name(&'static str);
        };
        return Some((proof, name));
    }

    /// The literal macro, when generated: `tag!("draft")` checks the
    /// literal with the hidden check in a `const` and builds the value at
    /// runtime from its proof.
    fn lit_macro(
        &self,
        visibility: &syn::Visibility,
    ) -> syn::Result<Option<LitMacro>> {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return Ok(None);
        }
        let lit = LitMacro::new(
            &self.ty,
            &self.item.generics,
            visibility,
            self.cfg.lit_name.as_ref(),
            self.cfg.lit_path.as_ref(),
            self.messages.head(Failure::Literal),
        )?;
        return Ok(Some(lit.building_with(
            self.names.get(TextName::LiteralCheck),
            self.names.get(TextName::LiteralProven),
        )));
    }

    /// `impl #ty { forwards }`, the methods the owner has (`TextGroup`),
    /// without the `without = fn_*` removals; under `rt`, nothing: the
    /// runtime's `Text`, `TextString`, and `TextEdit` provide them, so a
    /// removal of one is an error naming its trait.
    fn make_forwards(&self) -> syn::Result<TokenStream> {
        let removals = self.cfg.settings.removals();
        if self.cfg.rt().is_some() && removals.first_span().is_none() {
            return Ok(TokenStream::new());
        }
        let ty = &self.ty;
        let site = self.inline_site();
        let methods = site
            .methods()
            .into_iter()
            .filter(|it| self.owner.has(it.group))
            .collect::<Vec<_>>();
        let held = removals.iter().find_map(|(form, function, span)| {
            return methods
                .iter()
                .find(|it| (it.form, it.name) == (form, function))
                .map(|it| (form, function, span, it.group));
        });
        if self.cfg.rt().is_some()
            && let Some((form, function, span, group)) = held
        {
            return span.fail(format!(
                "under `rt`, `{}{}` is a method of the runtime's `{}`, \
                which `without` cannot remove",
                form.prefix(),
                function.name(),
                group.holder(),
            ));
        }
        let forwards = methods
            .iter()
            .map(|it| {
                let render = |name: &Ident| (it.render)(name);
                return match it.form {
                    Form::Regular => Forward::new(it.name, &self.names, render),
                    form => Forward::new_in(form, it.name, &self.names, render),
                };
            })
            .collect();
        let forwards = removals.keep(forwards)?;

        return Ok(quote! {
            impl #ty {
                #forwards
            }
        });
    }

    /// The text methods as inherent functions: on the field, rebuilt
    /// through `try_make`; `strict` tests an index argument first and
    /// panics with typekin's message (`Failure::TextIndex`).
    fn inline_site(&self) -> TextSite {
        let precheck = match self.cfg.enforcement() {
            Enforcement::Strict => Precheck::Panic(zz::panic_with(
                &self.messages.panic(Failure::TextIndex),
            )),
            Enforcement::Lax | Enforcement::Invariant => Precheck::None,
        };
        return TextSite {
            take: quote! { self.0 },
            borrow: quote! { self.0 },
            read: quote! { self.0 },
            text: self.owner.as_str(&quote! { self.0 }),
            build: quote! { Self::try_make },
            error: self.error.clone(),
            visibility: Some(quote! { pub }),
            konst: Konst::konst(self.konst(&[Konsts::Text])),
            access_konst: Konst::konst(self.konst(&[
                Konsts::TextAccess,
                Konsts::Text,
            ])),
            vec: self.cfg.alloc_path(quote! { vec::Vec }),
            precheck,
        };
    }

    /// `Add<&str>` (a `String` text), `AsRef<str>`, `AsRef<[u8]>`,
    /// `Borrow<str>`, and `Deref`.
    fn make_str_access(&self) -> TokenStream {
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });
        let add = self.owner.is_string().then(|| {
            let added = self.lax_ingress(
                zz::unwrap_or_panic(
                    quote! { self.map(|value| value.push_str(text)) },
                    &self.messages.panic(Failure::TextAdd),
                ),
                quote! {
                    {
                        let mut value = self.0;
                        value.push_str(text);
                        Self(value)
                    }
                },
            );
            let FnAttrs { track_caller, .. } =
                FnAttrs::of(self.validation_panics(), Output::Unmarked);
            return quote! {
                impl ::core::ops::Add<&str> for #ty {
                    type Output = Self;

                    #[inline(always)]
                    #track_caller
                    fn add(self, text: &str) -> Self {
                        return #added;
                    }
                }
            };
        });

        return quote! {
            #add

            impl ::core::convert::AsRef<str> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &str {
                    return #as_str;
                }
            }

            impl ::core::convert::AsRef<[u8]> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &[u8] {
                    return (#as_str).as_bytes();
                }
            }

            impl ::core::borrow::Borrow<str> for #ty {
                #[inline(always)]
                fn borrow(&self) -> &str {
                    return #as_str;
                }
            }

            impl ::core::ops::Deref for #ty {
                type Target = str;

                #[inline(always)]
                fn deref(&self) -> &Self::Target {
                    return #as_str;
                }
            }
        };
    }

    fn make_debug(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Debug) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let name = ty.to_string();
        let as_str = self.owner.as_str(&quote! { self.0 });

        return quote! {
            impl ::core::fmt::Debug for #ty {
                #[inline(always)]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter
                        .debug_tuple(#name)
                        .field(&#as_str)
                        .finish();
                }
            }
        };
    }

    fn make_hash(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Hash) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });

        return quote! {
            impl ::core::hash::Hash for #ty {
                #[inline(always)]
                fn hash<H>(
                    &self,
                    state: &mut H,
                )
                where
                    H: ::core::hash::Hasher,
                {
                    return ::core::hash::Hash::hash(
                        #as_str,
                        state,
                    );
                }
            }
        };
    }

    /// `PartialEq`, `Eq`, `PartialOrd` and `Ord`, by `as_str`.
    fn make_comparison(&self) -> TokenStream {
        let ty = &self.ty;
        let (this, that) = (
            self.owner.as_str(&quote! { self.0 }),
            self.owner.as_str(&quote! { that.0 }),
        );

        return quote! {
            impl ::core::cmp::PartialEq for #ty {
                #[inline(always)]
                fn eq(
                    &self,
                    that: &Self,
                ) -> bool {
                    return #this == #that;
                }
            }

            impl ::core::cmp::Eq for #ty {}

            impl ::core::cmp::PartialOrd for #ty {
                #[inline(always)]
                fn partial_cmp(
                    &self,
                    that: &Self,
                ) -> ::core::option::Option<::core::cmp::Ordering> {
                    return ::core::option::Option::Some(self.cmp(that));
                }
            }

            impl ::core::cmp::Ord for #ty {
                #[inline(always)]
                fn cmp(
                    &self,
                    that: &Self,
                ) -> ::core::cmp::Ordering {
                    return (#this).cmp(#that);
                }
            }
        };
    }

    /// `From<#ty>` for the owner, then, without validation, the infallible
    /// `From` of the owner and, for an owner built from a `&str`,
    /// `From<&str>`.
    fn make_conversions(&self) -> TokenStream {
        let ty = &self.ty;
        let raw = &self.raw;
        let into_raw = quote! {
            impl ::core::convert::From<#ty> for #raw {
                #[inline(always)]
                fn from(value: #ty) -> Self {
                    return value.into_inner();
                }
            }
        };
        if self.cfg.has_validation() {
            return into_raw;
        }
        let konst = Konst::konst(self.konst(&[
            Konsts::TextFrom,
            Konsts::From,
            Konsts::Text,
        ]));
        let from_str =
            self.owner
                .copy_of(self.cfg.std, &quote! { value })
                .map(|value| {
                    return quote! {
                        impl ::core::convert::From<&str> for #ty {
                            #[inline(always)]
                            fn from(value: &str) -> Self {
                                return Self(#value);
                            }
                        }
                    };
                });

        return quote! {
            #into_raw

            #konst impl ::core::convert::From<#raw> for #ty {
                #[inline(always)]
                fn from(value: #raw) -> Self {
                    return Self(value);
                }
            }

            #from_str
        };
    }

    /// `FromStr` through `try_make`, reporting its error: for an owner
    /// built from a `&str`, by the `from_str` flag.
    fn make_from_str(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::FromStr) {
            return TokenStream::new();
        }
        let Some(value) = self.owner.copy_of(self.cfg.std, &quote! { text })
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let error = &self.error;

        return quote! {
            impl ::core::str::FromStr for #ty {
                type Err = #error;

                #[inline(always)]
                fn from_str(text: &str) -> ::core::result::Result<Self, #error> {
                    return Self::try_make(#value);
                }
            }
        };
    }

    /// `const` on the `Default` impls by `konst_default`, else the `text`
    /// master, where the owner's empty text is a constant.
    fn default_konst(&self) -> Option<TokenStream> {
        return Konst::konst(
            self.owner.const_empty()
                && self.konst(&[
                    Konsts::Default,
                    Konsts::Text,
                ]),
        );
    }

    /// `Default`, for a consumed `#[derive(Default)]`: the empty text,
    /// which `new` checked validation admits, built without a runtime
    /// check; where it is a constant (a `String`, a `&'static str`), it is
    /// `EMPTY`, built without allocating.
    fn make_default(&self) -> TokenStream {
        if self.default.is_none() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let empty = self.owner.empty(self.cfg.std);
        let konst = self.default_konst();
        if !self.owner.const_empty() {
            return quote! {
                impl ::core::default::Default for #ty {
                    #[inline(always)]
                    fn default() -> Self {
                        return Self(#empty);
                    }
                }
            };
        }
        let name = self.names.get(TextName::EmptyConst);

        return quote! {
            impl #ty {
                /// The empty text, which validation admits.
                pub const #name: Self = Self(#empty);
            }

            #konst impl ::core::default::Default for #ty {
                #[inline(always)]
                fn default() -> Self {
                    return Self::#name;
                }
            }
        };
    }

    /// `Default` for `with = default_or_panic`: `parsed` and the callbacks
    /// run on `""`, and the empty text is built only when they admit it,
    /// else it panics; `check_default` decided the declarative constraints
    /// admit it. The check is written inline, so a `const` impl does not
    /// depend on `try_make`'s constness. No `EMPTY`: the calls decide only
    /// when made.
    fn make_default_or_panic(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::DefaultOrPanic) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let empty = self.owner.empty(self.cfg.std);
        let calls = self.rest_conditions(&quote! { "" });
        let made = zz::Validation::calls(calls).construct(
            self.ingress_check(),
            zz::OnInvalid::Panic(self.messages.panic(Failure::Default)),
            quote! { Self(#empty) },
        );
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.validation_panics(), Output::Unmarked);
        let konst = self.default_konst();

        return quote! {
            #konst impl ::core::default::Default for #ty {
                #[inline(always)]
                #track_caller
                fn default() -> Self {
                    #made
                }
            }
        };
    }

    fn make_display(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Display) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });

        return quote! {
            impl ::core::fmt::Display for #ty {
                #[inline(always)]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(#as_str, formatter);
                }
            }
        };
    }

    fn is_friendship_konst(&self) -> bool {
        return self.konst(&[
            Konsts::TextFriendship,
            Konsts::Friendship,
            Konsts::Text,
        ]);
    }

    /// The `TextMake` trait, its impls for the `Make` friends, `of`, and
    /// `try_of`.
    fn make_friendship(&self) -> TokenStream {
        let makers = self
            .cfg
            .friends
            .iter()
            .filter(|friend| friend.has(Capability::Make))
            .collect::<Vec<_>>();
        if makers.is_empty() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let is_konst = self.is_friendship_konst();
        let konst = Konst::konst(is_konst);
        let seal = self.names.get(TextName::MakeTrait);
        let bound = Konst::bound(is_konst, quote! { #seal });
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(
            !makers.is_empty() && self.validation_panics(),
            Output::Value,
        );
        let impls = makers
            .into_iter()
            .map(|friend| self.make_friend_impl(friend));
        let implied = self.typekin_implied();
        let owners = self.typekin_owner_checks();
        let owner_into = self.make_owner_into();
        let error = &self.error;

        return quote! {
            #konst trait #seal {
                fn make_text(self) -> #ty;
                fn try_make_text(
                    self,
                ) -> ::core::result::Result<#ty, #error>;
            }

            #implied

            #owners

            #owner_into

            #(#impls)*

            impl #ty {
                #[allow(private_bounds)]
                #must_use
                #[inline(always)]
                #track_caller
                pub #konst fn of<T>(value: T) -> Self
                where
                    T: #bound,
                {
                    return #seal::make_text(value);
                }

                #[allow(private_bounds)]
                #[inline(always)]
                pub #konst fn try_of<T>(
                    value: T,
                ) -> ::core::result::Result<Self, #error>
                where
                    T: #bound,
                {
                    return #seal::try_make_text(value);
                }
            }
        };
    }

    /// For a text that borrows for `'static`, one `const _` item per
    /// `typekin` friend that fails, as `cargo check` evaluates it, when the
    /// source owns its text (`__TYPEKIN_TEXT_V1_OWNER`): a borrow of it
    /// would not live for `'static`. Typekin cannot see the source's owner
    /// at expansion.
    fn typekin_owner_checks(&self) -> TokenStream {
        if self.owner.builds_from_str() {
            return TokenStream::new();
        }
        let source_owner = self.names.get(TextName::SourceOwner);
        return self
            .typekin_friends()
            .map(|friend| {
                let source = self.friend_type(friend);
                let written = source.to_string().replace(' ', "");
                let arms = TextOwner::all()
                    .filter(|it| !it.converts_to(self.owner))
                    .map(|owner| {
                        let index = owner as u8;
                        let panic = zz::panic_with(&format!(
                            "{}: cannot borrow a `{}` source for `'static`: \
                            {written}",
                            self.ty.unraw(),
                            owner.name(),
                        ));
                        return quote! { #index => #panic, };
                    });
                return quote! {
                    const _: () = match <#source>::#source_owner {
                        #(#arms)*
                        _ => {}
                    };
                };
            })
            .collect();
    }

    /// The `typekin` friends, in declaration order: friend `n` reads the
    /// constant `__TYPEKIN_TEXT_IMPLIED_{n}`.
    fn typekin_friends(&self) -> impl Iterator<Item = &Friend> {
        return self
            .cfg
            .friends
            .iter()
            .filter(|friend| friend.typekin.is_some());
    }

    /// A friend's type, `Self` written as the text type.
    fn friend_type(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let path = friend.ty.path();
        return match path.is_ident("Self") {
            true => quote! { #ty },
            false => quote! { #path },
        };
    }

    /// `__TYPEKIN_TEXT_IMPLIED_{n}`: whether what `typekin` friend `n`
    /// publishes implies this validation's literal domain or declarative
    /// constraints, so its construction skips them. `parsed` and `valid`
    /// callbacks are never implied; without a domain or a declarative
    /// constraint nothing is. A `lax` source publishes nothing to trust.
    /// `const _` items evaluate them during `cargo check`.
    fn typekin_implied(&self) -> TokenStream {
        if !self.cfg.has_validation() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let (consts, checks): (Vec<_>, Vec<_>) = self
            .typekin_friends()
            .enumerate()
            .map(|(index, friend)| {
                let name = self.names.get(TextName::TypekinImplied(index));
                let value = self.typekin_implied_value(friend);
                let constant = quote! {
                    #[doc(hidden)]
                    pub const #name: bool = #value;
                };
                let check = quote! { const _: bool = #ty::#name; };
                return (constant, check);
            })
            .unzip();
        if consts.is_empty() {
            return TokenStream::new();
        }

        return quote! {
            impl #ty {
                #(#consts)*
            }

            #(#checks)*
        };
    }

    /// The constant expression of one `typekin` friend's implication.
    fn typekin_implied_value(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let source = self.friend_type(friend);
        let source_lax = self.names.get(TextName::SourceLax);
        let source_values = self.names.get(TextName::SourceValues);
        let lax = zz::panic_with(&format!(
            "{} uses enforcement = lax and publishes no domain; remove \
            typekin",
            source.to_string().replace(' ', ""),
        ));
        let same = same_fn();
        let implied = match &self.cfg.validation {
            TextValidation::Values(targets) => quote! {
                #same
                match <#source>::#source_values {
                    ::core::option::Option::None => false,
                    ::core::option::Option::Some(values) => {
                        let mut index = 0;
                        let mut every = true;
                        while index < values.len() {
                            let value = values[index];
                            if !(#(same(value, #targets))||*) {
                                every = false;
                            }
                            index += 1;
                        }
                        every
                    }
                }
            },
            _ if self.cfg.constraints.declares() => {
                self.typekin_implied_declared(&source)
            }
            TextValidation::Callbacks(_) | TextValidation::None => {
                quote! { false }
            }
        };

        return quote! {
            {
                if <#source>::#source_lax {
                    #lax;
                }
                #implied
            }
        };
    }

    /// Whether `source`'s values satisfy the declarative constraints: its
    /// published length range and characters lie in theirs, or every
    /// literal of its published domain passes them (ADR 0045).
    fn typekin_implied_declared(
        &self,
        source: &TokenStream,
    ) -> TokenStream {
        let source_values = self.names.get(TextName::SourceValues);
        let source_length = self.names.get(TextName::SourceLength);
        let source_chars = self.names.get(TextName::SourceChars);
        let shape = self.cfg.constraints.implied_shape(
            &quote! { <#source>::#source_length },
            &quote! { <#source>::#source_chars },
        );
        let declared = zz::Validation::calls(
            self.declared_conditions(&quote! { values[index] }),
        );
        return quote! {
            (#shape) || match <#source>::#source_values {
                ::core::option::Option::None => false,
                ::core::option::Option::Some(values) => {
                    let mut index = 0;
                    let mut every = true;
                    while index < values.len() {
                        if !(#declared) {
                            every = false;
                        }
                        index += 1;
                    }
                    every
                }
            }
        };
    }

    /// What every text type publishes for `typekin` friends of other text
    /// types: its literal domain (`None` without one, with callbacks, or
    /// under `lax`), the byte-length bounds and the characters its
    /// declarative constraints allow (every length and character without
    /// them or under `lax`), whether it is `lax`, and its owner. Friends
    /// take its value with `into_inner`.
    fn make_typekin_source(&self) -> TokenStream {
        let ty = &self.ty;
        let source_values = self.names.get(TextName::SourceValues);
        let source_lax = self.names.get(TextName::SourceLax);
        let source_length = self.names.get(TextName::SourceLength);
        let source_chars = self.names.get(TextName::SourceChars);
        let source_owner = self.names.get(TextName::SourceOwner);
        let lax = self.cfg.enforcement() == Enforcement::Lax;
        let values = match &self.cfg.validation {
            TextValidation::Values(values) if !lax => {
                quote! { ::core::option::Option::Some(&[#(#values),*]) }
            }
            _ => quote! { ::core::option::Option::None },
        };
        let unconstrained = Constraints::default();
        let published = match lax {
            true => &unconstrained,
            false => &self.cfg.constraints,
        };
        let length = published.published_length();
        let chars = published.published_chars();
        let owner = self.owner as u8;

        return quote! {
            impl #ty {
                #[doc(hidden)]
                pub const #source_values: ::core::option::Option<&'static [&'static str]> = #values;
                #[doc(hidden)]
                pub const #source_lax: bool = #lax;
                #[doc(hidden)]
                pub const #source_length: (usize, usize) = #length;
                #[doc(hidden)]
                pub const #source_chars: &'static [(u32, u32)] = #chars;
                #[doc(hidden)]
                pub const #source_owner: u8 = #owner;
            }
        };
    }

    /// `TextOwnerInto`: a `typekin` friend's value, of the source's owner,
    /// as this text's owner, implemented for every owner: moved for the
    /// same owner (`const` with the friendship), else converted. An owner
    /// that cannot become a `&'static str` gets an impl that panics, so the
    /// friend type-checks and its owner check (`typekin_owner_checks`)
    /// fails compilation before the panic can run.
    fn make_owner_into(&self) -> TokenStream {
        if self.typekin_friends().next().is_none() {
            return TokenStream::new();
        }
        let trait_name = self.names.get(TextName::OwnerTrait);
        let raw = &self.raw;
        let is_konst = self.is_friendship_konst();
        let impls = TextOwner::all().map(|source| {
            let source_raw = source.raw(self.cfg.std);
            let converted =
                source.converted_to(self.owner, self.cfg.std, &quote! { self });
            let konst = Konst::konst(is_konst && source == self.owner);
            let FnAttrs { track_caller, .. } =
                FnAttrs::of(converted.is_none(), Output::Unmarked);
            let body = converted.unwrap_or_else(|| {
                return zz::panic_with("typekin text owner invariant violated");
            });
            return quote! {
                #konst impl #trait_name for #source_raw {
                    #[inline(always)]
                    #track_caller
                    fn into_owner(self) -> #raw {
                        return #body;
                    }
                }
            };
        });
        let konst = Konst::konst(is_konst);

        return quote! {
            #konst trait #trait_name {
                fn into_owner(self) -> #raw;
            }

            #(#impls)*
        };
    }

    /// `impl TextMake for #friend`: `make_text` and `try_make_text`.
    fn make_friend_impl(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let error = &self.error;
        let konst = Konst::konst(self.is_friendship_konst());
        let seal = self.names.get(TextName::MakeTrait);
        let friend_ty = self.friend_type(friend);
        let (value, implied) = self.friend_value(friend);
        let make = self.make_friend_body(&value, implied.as_ref());
        let try_make = self.try_make_friend_body(&value, implied.as_ref());
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.validation_panics(), Output::Unmarked);

        return quote! {
            #konst impl #seal for #friend_ty {
                #[inline(always)]
                #track_caller
                fn make_text(self) -> #ty {
                    #make
                }

                #[inline(always)]
                fn try_make_text(
                    self,
                ) -> ::core::result::Result<#ty, #error> {
                    #try_make
                }
            }
        };
    }

    /// Whether validating a text and panicking on an invalid one can
    /// panic: there is validation to fail.
    fn validation_panics(&self) -> bool {
        return self.cfg.has_validation();
    }

    /// How ingress that panics on an invalid value checks it: always, or
    /// under `enforcement = lax` only with debug assertions.
    fn ingress_check(&self) -> zz::Check {
        return match self.cfg.enforcement() {
            Enforcement::Lax => zz::Check::Guarded(None),
            Enforcement::Invariant | Enforcement::Strict => zz::Check::Validate,
        };
    }

    /// `checked`, ingress that validates and panics, or under
    /// `enforcement = lax` in a release build `unchecked`.
    fn lax_ingress(
        &self,
        checked: TokenStream,
        unchecked: TokenStream,
    ) -> TokenStream {
        if self.cfg.enforcement() != Enforcement::Lax
            || !self.cfg.has_validation()
        {
            return checked;
        }
        return quote! {
            if ::core::cfg!(debug_assertions) {
                #checked
            }
            else {
                #unchecked
            }
        };
    }

    /// A friend's value of this text's owner, an expression of `self` (its
    /// conversion, or a `typekin` friend's `into_inner` through
    /// `TextOwnerInto`), and for a `typekin` friend the constant
    /// `__TYPEKIN_TEXT_IMPLIED_{n}` saying whether its source's published
    /// domain implies the literal domain or the declarative constraints.
    fn friend_value(
        &self,
        friend: &Friend,
    ) -> (TokenStream, Option<Ident>) {
        return match &friend.conv {
            Some(conv) => (quote! { #conv(self) }, None),
            None => {
                let source = self.friend_type(friend);
                let index = self
                    .typekin_friends()
                    .position(|it| it == friend)
                    .expect("a text friend without conversion is `typekin`");
                let name = self.names.get(TextName::TypekinImplied(index));
                let into = self.names.get(TextName::OwnerTrait);
                let value = quote! {
                    #into::into_owner(<#source>::into_inner(self))
                };
                (value, Some(name))
            }
        };
    }

    /// `make_text`: validation that panics on an invalid value. A
    /// `typekin` friend's `String` skips the part the source's published
    /// domain implies (`implied`) and still checks `parsed` and the
    /// callbacks.
    fn make_friend_body(
        &self,
        value: &TokenStream,
        implied: Option<&Ident>,
    ) -> TokenStream {
        let ty = &self.ty;
        if !self.cfg.has_validation() {
            return quote! { return #ty(#value); };
        }
        let message = self.messages.panic(Failure::TextFriend);
        let made = self.lax_ingress(
            zz::unwrap_or_panic(quote! { #ty::try_make(value) }, &message),
            quote! { #ty(value) },
        );
        let implied = implied.map(|name| {
            let rest =
                self.rest_conditions(&self.owner.as_str(&quote! { value }));
            let made = zz::Validation::calls(rest).construct(
                self.ingress_check(),
                zz::OnInvalid::Panic(message.clone()),
                quote! { #ty(value) },
            );
            return quote! {
                if #ty::#name {
                    #made
                }
            };
        });
        return quote! {
            let value = #value;
            #implied
            return #made;
        };
    }

    /// `try_make_text`: `try_make` over the friend's `String`, which it
    /// drops on a rejection. A `typekin` friend's skips the part `implied`
    /// covers and still checks `parsed` and the callbacks, reporting them
    /// as `try_make` does.
    fn try_make_friend_body(
        &self,
        value: &TokenStream,
        implied: Option<&Ident>,
    ) -> TokenStream {
        let ty = &self.ty;
        if !self.cfg.has_validation() {
            return quote! { return ::core::result::Result::Ok(#ty(#value)); };
        }
        let implied = implied.map(|name| {
            let text = self.owner.as_str(&quote! { value });
            let made = match self.parts_error_name() {
                Some(error) => {
                    let parsed =
                        self.cfg.constraints.parsed_rejection(&text, |it| {
                            return Self::part_error(
                                &error,
                                Part::Constraint(it),
                            );
                        });
                    let callbacks = self.reason_checks(&text, |reason| {
                        return Self::part_error(
                            &error,
                            Part::Callback(reason),
                        );
                    });
                    quote! {
                        #parsed
                        #callbacks
                        return ::core::result::Result::Ok(#ty(value));
                    }
                }
                None => zz::Validation::calls(self.rest_conditions(&text))
                    .construct(
                        zz::Check::Validate,
                        zz::OnInvalid::Err(self.error.clone()),
                        quote! { #ty(value) },
                    ),
            };
            return quote! {
                if #ty::#name {
                    #made
                }
            };
        });
        return quote! {
            let value = #value;
            #implied
            return #ty::try_make(value);
        };
    }

    /// `Serialize` as `str`; for an owner built from a `&str`,
    /// `Deserialize`, which reads a `String`, validates it, and converts it
    /// to the owner (`make_deserialize`).
    fn make_serde(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Serde) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });
        // Under `rt`, writing is the runtime's; reading stays here, which
        // validates the `String` before it gives it away.
        let serialized = match self.cfg.rt() {
            Some(rt) => {
                let serde = rt.item("serde");
                quote! { return #serde::serialize_text(self, serializer); }
            }
            None => quote! {
                return <str as ::serde::Serialize>::serialize(
                    #as_str,
                    serializer,
                );
            },
        };
        let deserialize = self.make_deserialize();

        return quote! {
            impl ::serde::Serialize for #ty {
                #[inline(always)]
                fn serialize<S>(
                    &self,
                    serializer: S,
                ) -> ::core::result::Result<S::Ok, S::Error>
                where
                    S: ::serde::Serializer,
                {
                    #serialized
                }
            }

            #deserialize
        };
    }

    /// `Deserialize`, for an owner built from a `&str`: it reads a `String`
    /// (never borrowing, so Serde's `rc` feature is not needed), validates
    /// it, and converts it to the owner. A rejection by a `valid` callback
    /// or a literal domain is the type's `Value` message, the string, and
    /// a callback's reason, in that order (ADR 0035); one by a declarative
    /// constraint or `parsed` is the error's `Display`: that part's
    /// message, then the length, the character, or the `FromStr` error
    /// (ADR 0045, ADR 0046).
    fn make_deserialize(&self) -> Option<TokenStream> {
        let owned = self.owner.of_string(self.cfg.std, &quote! { value })?;
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let custom = quote! { <D::Error as ::serde::de::Error>::custom };
        let deserialized = match self.cfg.reports_parts() {
            true => {
                let text = quote! { value.as_str() };
                let head = format!("{}: ", self.callbacks_message());
                let checks = self.part_checks(&text, |part| {
                    let error = match part {
                        Part::Constraint(Rejection::Length { length }) => {
                            let head = format!("{}: ", self.length_message());
                            quote! {
                                #custom(::core::format_args!("{}{}", #head, #length))
                            }
                        }
                        Part::Constraint(Rejection::Character {
                            rule,
                            character,
                            ..
                        }) => {
                            let head =
                                format!("{}: ", self.character_message(rule));
                            quote! {
                                #custom(::core::format_args!(
                                    "{}{}",
                                    #head,
                                    #character.escape_debug(),
                                ))
                            }
                        }
                        Part::Constraint(Rejection::Parsed { error }) => {
                            let head = format!("{}: ", self.parsed_message());
                            quote! {
                                #custom(::core::format_args!("{}{}", #head, #error))
                            }
                        }
                        Part::Callback(None) => quote! {
                            #custom(::core::format_args!("{}{}", #head, value))
                        },
                        Part::Callback(Some(reason)) => quote! {
                            #custom(::core::format_args!(
                                "{}{}: {}",
                                #head,
                                value,
                                #reason,
                            ))
                        },
                    };
                    return quote! { ::core::result::Result::Err(#error) };
                });
                quote! {
                    #checks
                    return ::core::result::Result::Ok(Self(#owned));
                }
            }
            false => {
                let head = self.messages.head(Failure::Value);
                let is_valid = quote! { Self::is_valid(value.as_str()) };
                zz::Validation::calls(vec![is_valid]).construct(
                    zz::Check::Validate,
                    zz::OnInvalid::Err(quote! {
                        #custom(::core::format_args!("{}{}", #head, value))
                    }),
                    quote! { Self(#owned) },
                )
            }
        };

        return Some(quote! {
            impl<'de> ::serde::Deserialize<'de> for #ty {
                #[inline(always)]
                fn deserialize<D>(
                    deserializer: D,
                ) -> ::core::result::Result<Self, D::Error>
                where
                    D: ::serde::Deserializer<'de>,
                {
                    let value =
                        <#ty_string as ::serde::Deserialize<'de>>::
                            deserialize(deserializer)?;

                    #deserialized
                }
            }
        });
    }

    /// A type always admits its own values: the text type as its own
    /// `typekin` friend fails at the marker.
    fn check_typekin_targets(&self) -> syn::Result<()> {
        for friend in self.typekin_friends() {
            let path = friend.ty.path();
            if path.is_ident("Self") || path.is_ident(&self.ty) {
                let marker = friend.typekin.as_ref().expect("a typekin friend");
                return marker.fail(
                    "a type always admits its own values; remove `typekin`",
                );
            }
        }
        return Ok(());
    }

    fn ekran(self) -> syn::Result<TokenStream> {
        self.check_typekin_targets()?;
        let mut item = self.item.clone();
        let mut envelope = Envelope::new(&self.cfg.hide_in, &item, &item.vis);
        envelope.prepare(&mut item, self.cfg.tree.as_ref())?;
        let lit = self.lit_macro(envelope.declared())?;
        let lit_guard = lit
            .as_ref()
            .map(|lit| lit.guard(TokenStream::new(), &self.ty, None::<Ident>));
        let lit_definition =
            lit.as_ref().map(|lit| envelope.lit_definition(lit));
        let generated = [
            self.make_core(),
            self.make_literal(),
            self.make_forwards()?,
            self.make_rt(),
            self.make_str_access(),
            self.make_debug(),
            self.make_hash(),
            self.make_comparison(),
            self.make_conversions(),
            self.make_from_str(),
            self.make_default(),
            self.make_default_or_panic(),
            self.make_display(),
            self.make_parsed(),
            self.make_friendship(),
            self.make_typekin_source(),
            self.make_serde(),
        ]
        .into_iter()
        .collect::<TokenStream>();

        let repr = repr_transparent(self.cfg.flags.has(TextFlag::Repr));
        let derive_clone = self.cfg.flags.has(TextFlag::Clone).then(|| {
            return match self.owner.is_copy() {
                true => derive_attr(quote! {
                    ::core::clone::Clone,
                    ::core::marker::Copy
                }),
                false => derive_attr(quote! { ::core::clone::Clone }),
            };
        });
        let error =
            self.ekran_error(&envelope.beside()).map(|(error, name)| {
                envelope.export(envelope.declared().clone(), name);
                return error;
            });
        let proof =
            self.literal_proof(&envelope.beside()).map(|(proof, name)| {
                envelope.export(envelope.declared().clone(), name);
                return proof;
            });
        let scope = lint_scope(TEXT_LINTS, generated);

        return Ok(envelope.finish(
            quote! { #repr #derive_clone },
            item,
            quote! {
                #error
                #proof
                #lit_definition
                #lit_guard
                #scope
            },
        ));
    }
}
