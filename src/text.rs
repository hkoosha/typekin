use std::collections::BTreeSet;
use std::fmt::{
    Debug,
    Formatter,
};

use proc_macro2::{
    Ident,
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
    any_friend_has,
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
    WithBlindTrust,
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
        FlagRow::off(Self::WithBlindTrust, "with_blind_trust"),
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

/// What a text value must satisfy: `valid = [..]` callbacks or a
/// `domain = {..}` of literals. `Parse` rejects both together.
#[derive(Clone)]
enum TextValidation {
    None,
    Callbacks(Vec<Path>),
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
    /// {callbacks}` or `not in {"tcp", "udp"}`; `None` without validation.
    fn verdict(&self) -> Option<String> {
        return match self {
            Self::None => None,
            Self::Callbacks(callbacks) => {
                Some(format!("rejected by {}", zz::callback_names(callbacks)))
            }
            Self::Values(values) => {
                let values = values
                    .iter()
                    .map(|it| it.to_token_stream().to_string())
                    .collect::<Vec<_>>();
                Some(format!("not in {{{}}}", values.join(", ")))
            }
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
    /// `error = Name`: the zero-sized error of fallible results.
    pub(crate) error: zz::ErrorChoice,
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
            let has_make = friend.has(Capability::Make);

            if has_make && friend.conv.is_none() {
                return input.span().fail(
                    "text Make friend requires `conversion(Type) -> Make`",
                );
            }
            let span = friend.ty.path().span();
            if !friends.insert(friend) {
                return span.fail("duplicated text friend");
            }
        }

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

        zz::parse_inner(input, zz::Site::Root, |attr, rest| {
            match attr {
                Key::Std => this.std = rest.parse::<LitBool>()?.value,
                Key::Konst => {
                    this.konst = rest.parse()?;
                }
                Key::Error => this.error = zz::parse_error(rest)?,
                Key::Valid => {
                    this.check_no_validation(rest)?;
                    // `valid = []` validates nothing, as no `valid`.
                    let callbacks = zz::parse_callbacks(rest)?;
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

    /// The zero-sized error of `error = Name`, declared with `visibility`
    /// beside the type, and its name.
    fn ekran_error(
        &self,
        visibility: &syn::Visibility,
    ) -> Option<(TokenStream, Ident)> {
        self.cfg.error.named()?;
        let name = self.names.get(TextName::Error);
        let doc = format!(" Why a [`{}`] could not be built.", self.ty.unraw());
        let error = zz::unit_error(
            &name,
            visibility,
            &doc,
            &self.messages.panic(Failure::Value),
            self.cfg.konst_for(&[Konsts::Text]),
        );
        return Some((error, name));
    }

    fn validation_condition(&self) -> TokenStream {
        return match &self.cfg.validation {
            TextValidation::None => quote! { true },
            TextValidation::Callbacks(callbacks) => {
                let value = quote! { value };
                let validation = zz::Validation::new(None, callbacks, &value);
                quote! { #validation }
            }
            TextValidation::Values(values) => values
                .iter()
                .map(|value| quote! { value == #value })
                .reduce(|left, right| quote! { (#left) || (#right) })
                .unwrap_or_else(|| quote! { false }),
        };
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
        let try_make = zz::Validation::new(None, &is_valid, &text).construct(
            zz::Check::Validate,
            zz::OnInvalid::Err(error.clone()),
            quote! { Self(value) },
        );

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

    /// The `try_` forwards that edit the `String` through `map`. `panics`:
    /// the `String` method panics on an index out of bounds or inside a
    /// character.
    fn edit_forwards(&self) -> Vec<Forward> {
        let error = &self.error;
        let track = |panics: bool| {
            return FnAttrs::of(panics, Output::MustUseType).track_caller;
        };
        let mutate = |name: FnName,
                      parameters: TokenStream,
                      call: TokenStream,
                      panics: bool| {
            let track_caller = track(panics);
            return Forward::new_try(name, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    #track_caller
                    pub fn #name(self #parameters) -> ::core::result::Result<Self, #error> {
                        return self.map(|value| value.#call);
                    }
                };
            });
        };
        let track_replace_range = track(true);

        return vec![
            mutate(
                FnName::Push,
                quote! { , character: char },
                quote! { push(character) },
                false,
            ),
            mutate(
                FnName::PushStr,
                quote! { , text: &str },
                quote! { push_str(text) },
                false,
            ),
            mutate(
                FnName::Insert,
                quote! { , index: usize, character: char },
                quote! { insert(index, character) },
                true,
            ),
            mutate(
                FnName::InsertStr,
                quote! { , index: usize, text: &str },
                quote! { insert_str(index, text) },
                true,
            ),
            Forward::new_try(FnName::ReplaceRange, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    #track_replace_range
                    pub fn #name<R>(self, range: R, text: &str) -> ::core::result::Result<Self, #error>
                    where
                        R: ::core::ops::RangeBounds<usize>,
                    {
                        return self.map(|value| value.replace_range(range, text));
                    }
                };
            }),
            mutate(
                FnName::Truncate,
                quote! { , length: usize },
                quote! { truncate(length) },
                true,
            ),
            mutate(FnName::Clear, quote! {}, quote! { clear() }, false),
            Forward::new_try(FnName::Retain, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    pub fn #name<F>(self, mut predicate: F) -> ::core::result::Result<Self, #error>
                    where
                        F: ::core::ops::FnMut(char) -> bool,
                    {
                        return self.map(|value| value.retain(|character| predicate(character)));
                    }
                };
            }),
        ];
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

        return vec![
            Forward::new_try(FnName::Remove, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    #track_remove
                    pub fn #name(self, index: usize) -> ::core::result::Result<(Self, char), #error> {
                        let mut value = self.0;
                        let removed = value.remove(index);
                        return match Self::try_make(value) {
                            ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, removed)),
                            ::core::result::Result::Err(#error) => ::core::result::Result::Err(#error),
                        };
                    }
                };
            }),
            Forward::new_try(FnName::Pop, &self.names, |name| {
                return quote! {
                    #[inline(always)]
                    pub fn #name(self) -> ::core::result::Result<(Self, ::core::option::Option<char>), #error> {
                        let mut value = self.0;
                        let popped = value.pop();
                        return match Self::try_make(value) {
                            ::core::result::Result::Ok(value) => ::core::result::Result::Ok((value, popped)),
                            ::core::result::Result::Err(#error) => ::core::result::Result::Err(#error),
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
        let added = zz::unwrap_or_panic(
            quote! { self.map(|value| value.push_str(text)) },
            &self.messages.panic(Failure::TextAdd),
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
        let made = zz::Validation::new(None, callbacks, &quote! { "" })
            .construct(
                zz::Check::Validate,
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
            makers.iter().any(|it| self.friend_panics(it)),
            Output::Value,
        );
        let impls = makers
            .into_iter()
            .map(|friend| self.make_friend_impl(friend));

        return quote! {
            #konst trait #seal {
                fn make_text(self) -> #ty;
            }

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

    /// `impl TextMake for #friend`.
    fn make_friend_impl(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let konst = Konst::konst(self.is_friendship_konst());
        let seal = self.names.get(TextName::MakeTrait);
        let friend_ty = friend.ty.path();
        let friend_ty = match friend_ty.is_ident("Self") {
            true => quote! { #ty },
            false => quote! { #friend_ty },
        };
        let make = self.make_friend_body(friend);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.friend_panics(friend), Output::Unmarked);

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

    /// Whether `friend`'s `make_text` can panic: it validates, unless the
    /// friend is blindly trusted.
    fn friend_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        return !friend.has(Capability::Unsafe) && self.validation_panics();
    }

    /// `make_text`: blind trust for an `Unsafe` friend, else validation
    /// that panics on an invalid value.
    fn make_friend_body(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let conv = friend.conv.as_ref().expect("text Make conversion missing");
        if friend.has(Capability::Unsafe) {
            return quote! {
                return #ty::_blind_trust(#conv(self));
            };
        }

        let made = zz::unwrap_or_panic(
            quote! { #ty::try_make(#conv(self)) },
            &self.messages.panic(Failure::TextFriend),
        );
        return quote! { return #made; };
    }

    fn make_blind_trust(&self) -> TokenStream {
        let ty = &self.ty;
        let has_friend = any_friend_has(&self.cfg.friends, Capability::Unsafe);
        if !self.cfg.flags.has(TextFlag::WithBlindTrust) && !has_friend {
            return TokenStream::new();
        }

        let ty_string = &self.ty_string;
        let visibility = crate::zz_hide::blind_trust_visibility(
            &self.cfg.hide_in,
            self.cfg.flags.has(TextFlag::WithBlindTrust),
        );
        return quote! {
            impl #ty {
                /// Builds the wrapper **without validation**; the caller
                /// vouches for `raw`.
                #[doc(hidden)]
                #[must_use]
                #[inline(always)]
                #visibility const fn _blind_trust(raw: #ty_string) -> Self {
                    return Self(raw);
                }
            }
        };
    }

    fn make_serde(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Serde) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let ty_string = &self.ty_string;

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

                    return Self::try_make(value).map_err(|_| {
                        <D::Error as ::serde::de::Error>::custom(
                            "invalid value",
                        )
                    });
                }
            }
        };
    }

    fn ekran(self) -> syn::Result<TokenStream> {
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
            self.make_blind_trust(),
            self.make_serde(),
        ]
        .into_iter()
        .collect::<TokenStream>();

        let repr = repr_transparent(self.cfg.flags.has(TextFlag::Repr));
        let derive_clone = self
            .cfg
            .flags
            .has(TextFlag::Clone)
            .then(|| quote! { #[derive(Clone)] });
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
