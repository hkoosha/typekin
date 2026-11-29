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
    lint_scope,
    reject_generics,
    repr_transparent,
};
use crate::zz_names::{
    NameKey,
    Names,
    ResolvedNames,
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
    Hash,
    Repr,
    Serde,
}

impl Flag for TextFlag {
    const ROWS: &'static [FlagRow<Self>] = &[
        FlagRow::on(Self::Clone, "clone"),
        FlagRow::on(Self::Debug, "debug"),
        FlagRow::off(Self::DefaultOrPanic, "default_or_panic"),
        FlagRow::on(Self::Display, "display"),
        FlagRow::on(Self::Hash, "hash"),
        FlagRow::on(Self::Repr, "repr"),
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
        return match self {
            Self::Callbacks(callbacks) => {
                callbacks.iter().find_map(|it| it.reason.as_ref())
            }
            Self::None | Self::Values(_) => None,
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
        return match self.std {
            true => quote! { ::std::#path },
            false => quote! { ::alloc::#path },
        };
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

    fn has_validation(&self) -> bool {
        return !matches!(self.validation, TextValidation::None);
    }

    /// The `enforcement` level, `invariant` by default.
    fn enforcement(&self) -> Enforcement {
        return self
            .enforcement
            .map_or(Enforcement::Invariant, |(it, _)| it);
    }

    /// The `Default` typekin generates. `#[derive(Default)]` builds `""`
    /// without a runtime check, so the validation must admit it: no
    /// validation, or a domain holding `""`. `with = default_or_panic`
    /// validates `""` at runtime instead, which only a `valid` callback
    /// needs: typekin decides every other validation here.
    fn check_default(
        &self,
        derive: Option<&Path>,
    ) -> syn::Result<()> {
        if let Some((true, span)) = self.settings.flag(TextFlag::DefaultOrPanic)
        {
            if let Some(derive) = derive {
                return derive.fail(
                    "`with = default_or_panic` generates `Default`; remove \
                    `#[derive(Default)]`",
                );
            }
            return match &self.validation {
                TextValidation::Callbacks(_) => Ok(()),
                TextValidation::Values(values)
                    if !values.iter().any(|it| it.value().is_empty()) =>
                {
                    span.fail(
                        "`default_or_panic` would always panic: the domain \
                        does not admit \"\"",
                    )
                }
                _ => span.fail(
                    "`default_or_panic` is for `valid` callbacks; the \
                    validation admits \"\", so use `#[derive(Default)]`",
                ),
            };
        }
        let Some(derive) = derive
        else {
            return Ok(());
        };

        return match &self.validation {
            TextValidation::None => Ok(()),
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
            friends: BTreeSet::new(),
            flags: Default::default(),
            hide_in: Default::default(),
            error: zz::ErrorChoice::Unit,
            wording: zz::Wording::default(),
            enforcement: None,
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
                    this.validation =
                        TextValidation::Values(Self::parse_values(rest)?);
                }
                Key::Friend => this.parse_friends(rest)?,
                Key::Tree => {
                    this.tree = Some(marker_tree::Cfg::parse_attribute(rest)?);
                }
                Key::HideIn => this.hide_in = rest.parse()?,
                Key::With => this.settings.parse(rest, true, &GRAMMAR)?,
                Key::Without => this.settings.parse(rest, false, &GRAMMAR)?,
                _ => return Ok(false),
            }

            return Ok(true);
        })?;
        this.settings.apply(&mut this.flags);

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
    /// `error = Name`: the zero-sized error of fallible results. Only a
    /// chosen name is generated.
    Error,
    /// `__TYPEKIN_TEXT_V1_VALUES`: the literal domain a text type
    /// publishes for `typekin` friends.
    SourceValues,
    /// `__TYPEKIN_TEXT_V1_LAX`: whether a source's validation is `lax`.
    SourceLax,
    /// `__TYPEKIN_TEXT_IMPLIED_{n}`: whether the `n`th `typekin` friend's
    /// published domain implies this one.
    TypekinImplied(usize),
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
            Self::TypekinImplied(index) => {
                format!("__TYPEKIN_TEXT_IMPLIED_{index}")
            }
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
    /// `::std::string::String`, or `::alloc::string::String` without `std`.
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
        cfg: Cfg,
    ) -> syn::Result<Self> {
        reject_generics(
            &item.generics,
            "text does not support generic structs",
        )?;
        let shape_error =
            "expected a tuple struct with exactly one String field";
        let field = match &item.fields {
            Fields::Unnamed(fields) if fields.unnamed.len() == 1 => {
                &fields.unnamed[0]
            }
            Fields::Unit => return item.ident.fail(shape_error),
            fields => return fields.fail(shape_error),
        };
        if !matches!(
            &field.ty,
            Type::Path(path) if path.qself.is_none() && path.path.is_ident("String")
        ) {
            return field.ty.fail(shape_error);
        }
        let default = zz::take_derive(&mut item.attrs, &zz::DEFAULT_TRAIT)?;
        cfg.check_default(default.as_ref())?;
        zz::reject_needless_error(
            &cfg.error,
            cfg.has_validation(),
            "a `domain` or a `valid` callback",
        )?;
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
            cfg.validation.verdict(),
            String::new(),
            &cfg.wording,
        );

        return Ok(Self {
            ty: item.ident.clone(),
            names,
            ty_string: cfg.alloc_path(quote! { string::String }),
            item,
            cfg,
            default,
            messages,
            error,
        });
    }

    /// The error of `error = Name`, declared with `visibility` beside the
    /// type, and its name: zero-sized, or carrying a callback's reason.
    fn ekran_error(
        &self,
        visibility: &syn::Visibility,
    ) -> Option<(TokenStream, Ident)> {
        self.cfg.error.named()?;
        let name = self.names.get(TextName::Error);
        let doc = format!(" Why a [`{}`] could not be built.", self.ty.unraw());
        let error = match self.cfg.validation.reason() {
            Some(reason) => self.reason_error(&name, reason, visibility, &doc),
            None => zz::unit_error(
                &name,
                visibility,
                &doc,
                &self.messages.panic(Failure::Value),
                self.cfg.konst_for(&[Konsts::Text]),
            ),
        };
        return Some((error, name));
    }

    /// The error beside a callback that names a reason (ADR 0035, G4):
    /// `Rejected(Reason)` carries it, and `Invalid` stands for a `bool`
    /// callback's rejection where there is one. Every variant has the same
    /// `message()`, and `Display` appends the reason. Its traits need
    /// nothing of the reason but `Display`: `Debug` writes the reason by
    /// it, and nothing is derived.
    fn reason_error(
        &self,
        name: &Ident,
        reason: &Type,
        visibility: &syn::Visibility,
        doc: &str,
    ) -> TokenStream {
        let konst = Konst::konst(self.cfg.konst_for(&[Konsts::Text]));
        let message = self.messages.panic(Failure::Value);
        let head = self.messages.head(Failure::Value);
        let plain = match &self.cfg.validation {
            TextValidation::Callbacks(callbacks) => {
                callbacks.iter().any(|it| it.reason.is_none())
            }
            TextValidation::None | TextValidation::Values(_) => false,
        };
        let (variant, debug, display) = match plain {
            true => (
                quote! {
                    /// A callback without a reason rejected the text.
                    Invalid,
                },
                quote! { Self::Invalid => formatter.write_str("Invalid"), },
                quote! { Self::Invalid => formatter.write_str(#message), },
            ),
            false => Default::default(),
        };
        return quote! {
            #[doc = #doc]
            #visibility enum #name {
                #variant
                /// A callback rejected the text, saying why.
                Rejected(#reason),
            }

            impl #name {
                /// What failed, naming the type and its validation.
                #[must_use]
                #[inline(always)]
                pub #konst fn message(&self) -> &'static str {
                    return #message;
                }
            }

            impl ::core::fmt::Debug for #name {
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return match self {
                        #debug
                        Self::Rejected(reason) => formatter
                            .debug_tuple("Rejected")
                            .field(&::core::format_args!("{}", reason))
                            .finish(),
                    };
                }
            }

            impl ::core::fmt::Display for #name {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return match self {
                        #display
                        Self::Rejected(reason) => {
                            formatter.write_str(#head)?;
                            ::core::write!(formatter, "{}", reason)
                        }
                    };
                }
            }

            impl ::core::error::Error for #name {}
        };
    }

    /// The generated error when it carries a callback's reason.
    fn reason_error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        self.cfg.validation.reason()?;
        return Some(self.names.get(TextName::Error));
    }

    fn validation_condition(&self) -> TokenStream {
        return match &self.cfg.validation {
            TextValidation::None => quote! { true },
            TextValidation::Callbacks(callbacks) => {
                let value = quote! { value };
                let calls = callbacks.iter().map(|it| it.condition(&value));
                let validation = zz::Validation::calls(calls.collect());
                quote! { #validation }
            }
            TextValidation::Values(values) => values
                .iter()
                .map(|value| quote! { value == #value })
                .reduce(|left, right| quote! { (#left) || (#right) })
                .unwrap_or_else(|| quote! { false }),
        };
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
        let TextValidation::Callbacks(callbacks) = &self.cfg.validation
        else {
            unreachable!("only callbacks name a reason");
        };
        return callbacks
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

    /// `is_valid`, `try_make`, `try_from_str`, `map` and `into_inner`.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let konst = Konst::konst(self.cfg.konst_for(&[Konsts::Text]));
        let error = &self.error;
        let validation = self.validation_condition();
        let is_valid = [syn::parse_quote! { Self::is_valid }];
        let text = quote! { value.as_str() };
        let try_make = match self.reason_error_name() {
            Some(name) => {
                let checks = self.reason_checks(&text, |reason| {
                    return match reason {
                        None => quote! {
                            ::core::result::Result::Err(#name::Invalid)
                        },
                        Some(reason) => quote! {
                            ::core::result::Result::Err(#name::Rejected(#reason))
                        },
                    };
                });
                quote! {
                    #checks
                    return ::core::result::Result::Ok(Self(value));
                }
            }
            None => zz::Validation::new(None, &is_valid, &text).construct(
                zz::Check::Validate,
                zz::OnInvalid::Err(error.clone()),
                quote! { Self(value) },
            ),
        };

        return quote! {
            impl #ty {
                #[must_use]
                #[inline(always)]
                #konst fn is_valid(value: &str) -> bool {
                    #validation
                }

                #[inline(always)]
                pub #konst fn try_make(
                    value: #ty_string,
                ) -> ::core::result::Result<Self, #error> {
                    #try_make
                }

                #[inline(always)]
                pub fn try_from_str(
                    value: &str,
                ) -> ::core::result::Result<Self, #error> {
                    return Self::try_make(#ty_string::from(value));
                }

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

                #[must_use]
                #[inline(always)]
                pub #konst fn into_inner(self) -> #ty_string {
                    return self.0;
                }
            }
        };
    }

    /// `impl #ty { forwards }`, without the `without = fn_*` removals.
    fn make_forwards(&self) -> syn::Result<TokenStream> {
        let ty = &self.ty;
        let mut forwards = self.edit_forwards();
        forwards.extend(self.read_forwards());
        let forwards = self.cfg.settings.removals().keep(forwards)?;

        return Ok(quote! {
            impl #ty {
                #forwards
            }
        });
    }

    /// The `try_` forwards that edit the `String` and then validate it. The
    /// `String` method is called in the generated function itself, not in a
    /// closure, so `#[track_caller]` reports the caller when it panics.
    /// `rejects`: when the `String` method panics on its index, out of
    /// bounds or inside a character; `strict` tests it first.
    fn edit_forwards(&self) -> Vec<Forward> {
        let error = &self.error;
        let track = |panics: bool| {
            return FnAttrs::of(panics, Output::MustUseType).track_caller;
        };
        let mutate = |name: FnName,
                      parameters: TokenStream,
                      call: TokenStream,
                      rejects: Option<TokenStream>| {
            let track_caller = track(rejects.is_some());
            let precheck = self.index_precheck(rejects);
            return Forward::new_in(Form::Try, name, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    #track_caller
                    pub fn #name(self #parameters) -> ::core::result::Result<Self, #error> {
                        #precheck
                        let mut value = self.0;
                        value.#call;
                        return Self::try_make(value);
                    }
                };
            });
        };
        let track_replace_range = track(true);
        let range_precheck = self.index_precheck(Some(quote! {
            !{
                let start = match range.start_bound() {
                    ::core::ops::Bound::Included(start) => ::core::option::Option::Some(*start),
                    ::core::ops::Bound::Excluded(start) => start.checked_add(1),
                    ::core::ops::Bound::Unbounded => ::core::option::Option::Some(0),
                };
                let end = match range.end_bound() {
                    ::core::ops::Bound::Included(end) => end.checked_add(1),
                    ::core::ops::Bound::Excluded(end) => ::core::option::Option::Some(*end),
                    ::core::ops::Bound::Unbounded => ::core::option::Option::Some(self.0.len()),
                };
                match (start, end) {
                    (::core::option::Option::Some(start), ::core::option::Option::Some(end)) => {
                        start <= end
                            && self.0.is_char_boundary(start)
                            && self.0.is_char_boundary(end)
                    }
                    _ => false,
                }
            }
        }));

        return vec![
            mutate(
                FnName::Push,
                quote! { , character: char },
                quote! { push(character) },
                None,
            ),
            mutate(
                FnName::PushStr,
                quote! { , text: &str },
                quote! { push_str(text) },
                None,
            ),
            mutate(
                FnName::Insert,
                quote! { , index: usize, character: char },
                quote! { insert(index, character) },
                Some(quote! { !self.0.is_char_boundary(index) }),
            ),
            mutate(
                FnName::InsertStr,
                quote! { , index: usize, text: &str },
                quote! { insert_str(index, text) },
                Some(quote! { !self.0.is_char_boundary(index) }),
            ),
            Forward::new_in(
                Form::Try,
                FnName::ReplaceRange,
                &self.names,
                |name| {
                    return quote! {
                        #[inline(always)]
                        #track_replace_range
                        pub fn #name<R>(self, range: R, text: &str) -> ::core::result::Result<Self, #error>
                        where
                            R: ::core::ops::RangeBounds<usize>,
                        {
                            #range_precheck
                            let mut value = self.0;
                            value.replace_range(range, text);
                            return Self::try_make(value);
                        }
                    };
                },
            ),
            mutate(
                FnName::Truncate,
                quote! { , length: usize },
                quote! { truncate(length) },
                Some(quote! {
                    length <= self.0.len() && !self.0.is_char_boundary(length)
                }),
            ),
            mutate(FnName::Clear, quote! {}, quote! { clear() }, None),
            Forward::new_in(Form::Try, FnName::Retain, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    pub fn #name<F>(self, predicate: F) -> ::core::result::Result<Self, #error>
                    where
                        F: ::core::ops::FnMut(char) -> bool,
                    {
                        let mut value = self.0;
                        value.retain(predicate);
                        return Self::try_make(value);
                    }
                };
            }),
        ];
    }

    /// Under `enforcement = strict`, the test that panics with typekin's
    /// message where `rejects` holds, before the `String` operation would
    /// panic with its own; nothing otherwise.
    fn index_precheck(
        &self,
        rejects: Option<TokenStream>,
    ) -> TokenStream {
        let Some(rejects) = rejects
        else {
            return TokenStream::new();
        };
        if self.cfg.enforcement() != Enforcement::Strict {
            return TokenStream::new();
        }
        let panic = zz::panic_with(&self.messages.panic(Failure::TextIndex));
        return quote! {
            if #rejects {
                #panic;
            }
        };
    }

    /// The forwards that take the `String` apart or read it.
    fn read_forwards(&self) -> Vec<Forward> {
        let ty_vec = self.cfg.alloc_path(quote! { vec::Vec });
        let konst = Konst::konst(self.cfg.konst_for(&[Konsts::Text]));
        let error = &self.error;
        let access_konst = Konst::konst(self.cfg.konst_for(&[
            Konsts::TextAccess,
            Konsts::Text,
        ]));
        // The `String` method is `name`.
        let access = |name: FnName, output: TokenStream| {
            return Forward::new(name, &self.names, |name| {
                return quote! {
                    #[must_use]
                    #[inline(always)]
                    pub #access_konst fn #name(&self) -> #output {
                        return self.0.#name();
                    }
                };
            });
        };
        // `String::remove` panics on an index out of bounds or inside a
        // character.
        let track_remove = FnAttrs::of(true, Output::MustUseType).track_caller;
        let remove_precheck = self.index_precheck(Some(quote! {
            index >= self.0.len() || !self.0.is_char_boundary(index)
        }));

        return vec![
            Forward::new_in(Form::Try, FnName::Remove, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    #track_remove
                    pub fn #name(self, index: usize) -> ::core::result::Result<(Self, char), #error> {
                        #remove_precheck
                        let mut value = self.0;
                        let removed = value.remove(index);
                        return match Self::try_make(value) {
                            ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, removed)),
                            ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
                        };
                    }
                };
            }),
            Forward::new_in(Form::Try, FnName::Pop, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    pub fn #name(self) -> ::core::result::Result<(Self, ::core::option::Option<char>), #error> {
                        let mut value = self.0;
                        let popped = value.pop();
                        return match Self::try_make(value) {
                            ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, popped)),
                            ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
                        };
                    }
                };
            }),
            Forward::new(FnName::IntoBytes, &self.names, |name| {
                return quote! {
                    #[must_use]
                    #[inline(always)]
                    pub #konst fn #name(self) -> #ty_vec<u8> {
                        return self.0.#name();
                    }
                };
            }),
            access(FnName::AsStr, quote! { &str }),
            access(FnName::AsBytes, quote! { &[u8] }),
            access(FnName::Len, quote! { usize }),
            access(FnName::IsEmpty, quote! { bool }),
            access(FnName::Capacity, quote! { usize }),
        ];
    }

    /// `Add<&str>`, `AsRef<str>`, `AsRef<[u8]>`, `Borrow<str>` and `Deref`.
    fn make_str_access(&self) -> TokenStream {
        let ty = &self.ty;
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

            impl ::core::convert::AsRef<str> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &str {
                    return self.0.as_str();
                }
            }

            impl ::core::convert::AsRef<[u8]> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &[u8] {
                    return self.0.as_bytes();
                }
            }

            impl ::core::borrow::Borrow<str> for #ty {
                #[inline(always)]
                fn borrow(&self) -> &str {
                    return self.0.as_str();
                }
            }

            impl ::core::ops::Deref for #ty {
                type Target = str;

                #[inline(always)]
                fn deref(&self) -> &Self::Target {
                    return self.0.as_str();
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

        return quote! {
            impl ::core::fmt::Debug for #ty {
                #[inline(always)]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return formatter
                        .debug_tuple(#name)
                        .field(&self.0.as_str())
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
                        self.0.as_str(),
                        state,
                    );
                }
            }
        };
    }

    /// `PartialEq`, `Eq`, `PartialOrd` and `Ord`, by `as_str`.
    fn make_comparison(&self) -> TokenStream {
        let ty = &self.ty;

        return quote! {
            impl ::core::cmp::PartialEq for #ty {
                #[inline(always)]
                fn eq(
                    &self,
                    that: &Self,
                ) -> bool {
                    return self.0.as_str() == that.0.as_str();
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
                    return self.0.as_str().cmp(that.0.as_str());
                }
            }
        };
    }

    /// `From<#ty> for String`, then, without validation, the infallible
    /// `From<String>` and `From<&str>`.
    fn make_conversions(&self) -> TokenStream {
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let into_string = quote! {
            impl ::core::convert::From<#ty> for #ty_string {
                #[inline(always)]
                fn from(value: #ty) -> Self {
                    return value.into_inner();
                }
            }
        };
        if self.cfg.has_validation() {
            return into_string;
        }
        let konst = Konst::konst(self.cfg.konst_for(&[
            Konsts::TextFrom,
            Konsts::From,
            Konsts::Text,
        ]));

        return quote! {
            #into_string

            #konst impl ::core::convert::From<#ty_string> for #ty {
                #[inline(always)]
                fn from(value: #ty_string) -> Self {
                    return Self(value);
                }
            }

            impl ::core::convert::From<&str> for #ty {
                #[inline(always)]
                fn from(value: &str) -> Self {
                    return Self(#ty_string::from(value));
                }
            }
        };
    }

    /// `const` on the `Default` impls by `konst_default`, else the `text`
    /// master.
    fn default_konst(&self) -> Option<TokenStream> {
        return Konst::konst(self.cfg.konst_for(&[
            Konsts::Default,
            Konsts::Text,
        ]));
    }

    /// `EMPTY` and `Default`, for a consumed `#[derive(Default)]`: the
    /// empty `String`, which `new` checked validation admits, built without
    /// a runtime check and without allocating.
    fn make_default(&self) -> TokenStream {
        if self.default.is_none() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let empty = self.names.get(TextName::EmptyConst);
        let konst = self.default_konst();

        return quote! {
            impl #ty {
                /// The empty text, which validation admits.
                pub const #empty: Self = Self(#ty_string::new());
            }

            #konst impl ::core::default::Default for #ty {
                #[inline(always)]
                fn default() -> Self {
                    return Self::#empty;
                }
            }
        };
    }

    /// `Default` for `with = default_or_panic`: the callbacks run on `""`,
    /// and the empty `String` is built only when they admit it, else it
    /// panics. The check is written inline, so a `const` impl does not
    /// depend on `try_make`'s constness. No `EMPTY`: the callbacks decide
    /// only when called.
    fn make_default_or_panic(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::DefaultOrPanic) {
            return TokenStream::new();
        }
        let TextValidation::Callbacks(callbacks) = &self.cfg.validation
        else {
            unreachable!(
                "`check_default` allows default_or_panic only with callbacks"
            );
        };
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let empty = quote! { "" };
        let calls = callbacks.iter().map(|it| it.condition(&empty));
        let made = zz::Validation::calls(calls.collect()).construct(
            self.ingress_check(),
            zz::OnInvalid::Panic(self.messages.panic(Failure::Default)),
            quote! { Self(#ty_string::new()) },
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

        return quote! {
            impl ::core::fmt::Display for #ty {
                #[inline(always)]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(self.0.as_str(), formatter);
                }
            }
        };
    }

    fn is_friendship_konst(&self) -> bool {
        return self.cfg.konst_for(&[
            Konsts::TextFriendship,
            Konsts::Friendship,
            Konsts::Text,
        ]);
    }

    /// The `TextMake` trait, its impls for the `Make` friends, and `of`.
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

        return quote! {
            #konst trait #seal {
                fn make_text(self) -> #ty;
            }

            #implied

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
            }
        };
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

    /// `__TYPEKIN_TEXT_IMPLIED_{n}`: whether every value `typekin` friend
    /// `n` publishes lies in this domain, so its construction skips
    /// validation. A `lax` source publishes nothing to trust, and a
    /// `valid` callback here is never implied. `const _` items evaluate
    /// them during `cargo check`.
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
            "`{}` uses `enforcement = lax` and publishes no domain; remove \
            `typekin`",
            source.to_string().replace(' ', ""),
        ));
        let implied = match &self.cfg.validation {
            TextValidation::Values(targets) => quote! {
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

    /// What every text type publishes for `typekin` friends of other text
    /// types: its literal domain (`None` without one, with callbacks, or
    /// under `lax`) and whether it is `lax`. Friends take its `String`
    /// with `into_inner`.
    fn make_typekin_source(&self) -> TokenStream {
        let ty = &self.ty;
        let source_values = self.names.get(TextName::SourceValues);
        let source_lax = self.names.get(TextName::SourceLax);
        let lax = self.cfg.enforcement() == Enforcement::Lax;
        let values = match &self.cfg.validation {
            TextValidation::Values(values) if !lax => {
                quote! { ::core::option::Option::Some(&[#(#values),*]) }
            }
            _ => quote! { ::core::option::Option::None },
        };

        return quote! {
            impl #ty {
                #[doc(hidden)]
                pub const #source_values: ::core::option::Option<&'static [&'static str]> = #values;
                #[doc(hidden)]
                pub const #source_lax: bool = #lax;
            }
        };
    }

    /// `impl TextMake for #friend`.
    fn make_friend_impl(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let konst = Konst::konst(self.is_friendship_konst());
        let seal = self.names.get(TextName::MakeTrait);
        let friend_ty = self.friend_type(friend);
        let make = self.make_friend_body(friend);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.validation_panics(), Output::Unmarked);

        return quote! {
            #konst impl #seal for #friend_ty {
                #[inline(always)]
                #track_caller
                fn make_text(self) -> #ty {
                    #make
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

    /// `make_text`: validation that panics on an invalid value. A
    /// `typekin` friend's `String` skips it where the source's published
    /// domain implies this one.
    fn make_friend_body(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let (value, implied) = match &friend.conv {
            Some(conv) => (quote! { #conv(self) }, None),
            None => {
                let source = self.friend_type(friend);
                let index = self
                    .typekin_friends()
                    .position(|it| it == friend)
                    .expect("a text friend without conversion is `typekin`");
                let name = self.names.get(TextName::TypekinImplied(index));
                let value = quote! { <#source>::into_inner(self) };
                (value, Some(name))
            }
        };
        if !self.cfg.has_validation() {
            return quote! { return #ty(#value); };
        }
        let made = self.lax_ingress(
            zz::unwrap_or_panic(
                quote! { #ty::try_make(value) },
                &self.messages.panic(Failure::TextFriend),
            ),
            quote! { #ty(value) },
        );
        let implied = implied.map(|name| {
            return quote! {
                if #ty::#name {
                    return #ty(value);
                }
            };
        });
        return quote! {
            let value = #value;
            #implied
            return #made;
        };
    }

    /// `Serialize` as `str`; `Deserialize` reads a `String` and validates
    /// it, rejecting with the type's `Value` message, the string, and a
    /// callback's reason, in that order (ADR 0035).
    fn make_serde(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Serde) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let head = self.messages.head(Failure::Value);
        let custom = quote! { <D::Error as ::serde::de::Error>::custom };
        let rejected = quote! {
            #custom(::core::format_args!("{}{}", #head, value))
        };
        let deserialized = match self.cfg.validation.reason() {
            Some(_) => {
                let text = quote! { value.as_str() };
                let checks = self.reason_checks(&text, |reason| {
                    let error = match reason {
                        None => rejected.clone(),
                        Some(reason) => quote! {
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
                    return ::core::result::Result::Ok(Self(value));
                }
            }
            None => {
                let is_valid = quote! { Self::is_valid(value.as_str()) };
                zz::Validation::calls(vec![is_valid]).construct(
                    zz::Check::Validate,
                    zz::OnInvalid::Err(rejected),
                    quote! { Self(value) },
                )
            }
        };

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
                    return <str as ::serde::Serialize>::serialize(
                        self.0.as_str(),
                        serializer,
                    );
                }
            }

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
        };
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
        let generated = [
            self.make_core(),
            self.make_forwards()?,
            self.make_str_access(),
            self.make_debug(),
            self.make_hash(),
            self.make_comparison(),
            self.make_conversions(),
            self.make_default(),
            self.make_default_or_panic(),
            self.make_display(),
            self.make_friendship(),
            self.make_typekin_source(),
            self.make_serde(),
        ]
        .into_iter()
        .collect::<TokenStream>();

        let repr = repr_transparent(self.cfg.flags.has(TextFlag::Repr));
        let derive_clone = self
            .cfg
            .flags
            .has(TextFlag::Clone)
            .then(|| derive_attr(quote! { ::core::clone::Clone }));
        let error =
            self.ekran_error(&envelope.beside()).map(|(error, name)| {
                envelope.export(envelope.declared().clone(), name);
                return error;
            });
        let scope = lint_scope(TEXT_LINTS, generated);

        return Ok(envelope.finish(
            quote! { #repr #derive_clone },
            item,
            quote! {
                #error
                #scope
            },
        ));
    }
}
