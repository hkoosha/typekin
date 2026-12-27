//! Writes the code of a text type.
//!
//! ```text
//! #[typekin::text(len = 1..=8, chars = ascii_lowercase)]
//! struct Name(String);
//! ```
//!
//! A `Name` is always valid, as long as its field is private. So everything
//! that makes or changes a text has to check it: `try_make`, `FromStr`,
//! `TryFrom`, the edits, Serde and the friends. Most of them call `check`.
//! Serde has `check_serde`, which has other error messages. `check_from` is for
//! edits that only add something at the end.
//!
//! A `&str` is checked before it is copied. So nothing is allocated for a text
//! that is not valid.
//!
//! What else is special:
//!
//! - **Errors:** with `error = …`, the error can say which rule was broken, and
//!   by which character.
//! - **Friends:** if the rules of another text type are at least as strict, its
//!   values are valid here too. The compiler finds that out, and then they are
//!   not checked again.

use std::collections::BTreeSet;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
};
use syn::ext::IdentExt as _;
use syn::{
    ItemStruct,
    Path,
};

use crate::domain::syntax::Function;
use crate::typ::integral::cfg::UnsafeCode;
use crate::typ::integral::maker::is_private;
use crate::typ::text::cfg::{
    Cfg,
    TextFlag,
    TextName,
    TextValidation,
};
use crate::typ::text::constraints::{
    CharRule,
    Rejection,
};
use crate::typ::text::methods::{
    TextGroup,
    TextReads,
    TextSite,
};
use crate::typ::text::owner::TextOwner;
use crate::zmachinery::carrier::Carrier;
use crate::zmachinery::facet::base::{
    BaseParts,
    Conversions,
    Facet,
};
use crate::zmachinery::friend::{
    Capability,
    FacetProtocol,
    Friend,
};
use crate::zmachinery::hide::{
    Envelope,
    anchor_path,
};
use crate::zmachinery::lib as zz;
use crate::zmachinery::lib::{
    Failure,
    FnAttrs,
    Form,
    Konst,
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
use crate::zmachinery::lit::{
    LitMacro,
    declaration,
};
use crate::zmachinery::names::{
    ItemName,
    Names,
    ResolvedNames,
};
use crate::zmachinery::quote::{
    quote,
    quote_into,
};
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
};

/// The start: turns the struct and its settings into code.
pub(crate) fn ekran(
    attr: Cfg,
    item: ItemStruct,
) -> syn::Result<TokenStream> {
    return TextMaker::new(item, attr)?.ekran();
}

/// Derives that you can write yourself, and the flag that turns off ours.
/// `Copy` is only possible for a `&'static str`.
const ITEM_ATTRS: [(zz::ItemAttr, TextFlag); 4] = [
    (zz::ItemAttr::Derive(zz::StdTrait::Clone), TextFlag::Clone),
    (zz::ItemAttr::Derive(zz::StdTrait::Copy), TextFlag::Clone),
    (zz::ItemAttr::Derive(zz::StdTrait::Debug), TextFlag::Debug),
    (zz::ItemAttr::Derive(zz::StdTrait::Hash), TextFlag::Hash),
];

/// Which check failed: a rule, or one of your functions.
enum Part<'a> {
    Constraint(Rejection),
    Callback(&'a Function),
}

/// The error variant of one of your functions: `IsShort` for
/// `self::is_short(_)`.
fn callback_variant(callback: &Function) -> Ident {
    let name = callback.name();
    let text = name.unraw().to_string();
    let words = text.split('_').map(|word| {
        let mut letters = word.chars();
        let first = letters.next().map(|it| it.to_ascii_uppercase());
        return first.into_iter().chain(letters).collect::<String>();
    });
    // This doesn't work for all names: `_1` would become `1`, and `self_` the
    // keyword `Self`. They stay as they are.
    let mut variant = syn::parse_str::<Ident>(&words.collect::<String>())
        .unwrap_or_else(|_| name.clone());
    variant.set_span(name.span());
    return variant;
}

/// The details of an error.
enum Payload {
    /// The length of the text.
    Length,
    /// The character, and where it is.
    Character,
    /// An error of another type: the one of `parsed`.
    Foreign(TokenStream),
    None,
}

/// One variant of the error enum.
struct ErrorVariant {
    name: Ident,
    payload: Payload,
    /// What `message()` returns.
    message: String,
}

impl ErrorVariant {
    /// The variant itself.
    fn declaration(&self) -> TokenStream {
        let name = &self.name;
        let fields = match &self.payload {
            Payload::Length => quote! {
                {
                    length: ::core::primitive::usize,
                }
            },
            Payload::Character => quote! {
                {
                    character: ::core::primitive::char,
                    offset: ::core::primitive::usize,
                }
            },
            Payload::Foreign(ty) => quote! { (#ty) },
            Payload::None => TokenStream::new(),
        };
        return quote! { #name #fields, };
    }

    /// The variant for the shared code that writes error types. `Display` shows
    /// the message and then the details.
    fn arm(&self) -> zz::ErrorArm {
        let name = &self.name;
        let (display, context) = match &self.payload {
            Payload::Length => (
                quote! { Self::#name { length: __length } },
                Some(
                    quote! { ::core::fmt::Display::fmt(__length, __formatter) },
                ),
            ),
            Payload::Character => (
                quote! { Self::#name { character: __character, .. } },
                Some(quote! {
                    ::core::fmt::Display::fmt(&__character.escape_debug(), __formatter)
                }),
            ),
            Payload::Foreign(_) => (
                quote! { Self::#name(__inner) },
                Some(quote! { ::core::write!(__formatter, "{}", __inner) }),
            ),
            Payload::None => (quote! { Self::#name }, None),
        };
        return zz::ErrorArm {
            declaration: self.declaration(),
            pattern: quote! { Self::#name { .. } },
            message: self.message.clone(),
            display,
            context,
            head: None,
        };
    }

    /// The variant in `Debug`. That is only written by hand if the error of
    /// `parsed` is in it, because that may have no `Debug`.
    fn debug(&self) -> TokenStream {
        let name = &self.name;
        let text = name.to_string();
        return match &self.payload {
            Payload::Length => quote! {
                Self::#name { length: __length @ _ } => __formatter
                    .debug_struct(#text)
                    .field("length", __length)
                    .finish(),
            },
            Payload::Character => quote! {
                Self::#name {
                    character: __character @ _,
                    offset: __offset @ _,
                } => __formatter
                    .debug_struct(#text)
                    .field("character", __character)
                    .field("offset", __offset)
                    .finish(),
            },
            Payload::Foreign(_) => quote! {
                Self::#name(__inner @ _) => __formatter
                    .debug_tuple(#text)
                    .field(&::core::format_args!("{}", __inner))
                    .finish(),
            },
            Payload::None => quote! {
                Self::#name => __formatter.write_str(#text),
            },
        };
    }
}

/// A function that writes some of the impls.
type TextPart = fn(&TextMaker) -> TokenStream;

/// Everything that is needed to write the code.
pub(crate) struct TextMaker {
    item: ItemStruct,
    ty: Ident,
    /// The string type of the field (ADR 0031).
    owner: TextOwner,
    /// The same as code.
    raw: TokenStream,
    /// The full path of `String`.
    ty_string: TokenStream,
    cfg: Cfg,
    names: ResolvedNames<TextName>,
    /// The `Default` that you derived. Typekin removes it and writes its own.
    default: Option<Path>,
    messages: zz::Messages,
    /// The error type: `()`, or the name from `error = …`.
    error: TokenStream,
    /// Whether the field is not private. Then other code can store any text, so
    /// nothing can be promised about it.
    visible_value: bool,
}

impl TextMaker {
    /// Checks the struct and prepares names and messages.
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
        let field = zz::sole_field(&item, shape_error)?;
        let Some(owner) = TextOwner::of(&field.ty)
        else {
            return field.ty.fail(shape_error);
        };
        let visible_value = !is_private(&field.vis);
        Self::check_owner(owner, &mut cfg)?;
        let default = zz::take_derive(&mut item.attrs, zz::StdTrait::Default)?;
        cfg.check_default(default.as_ref())?;
        let owned = ITEM_ATTRS
            .into_iter()
            .filter(|(it, _)| {
                owner.is_copy()
                    || *it != zz::ItemAttr::Derive(zz::StdTrait::Copy)
            })
            .vec();
        zz::check_attributes(&item, &zz::LINT_ATTRIBUTES, &owned, cfg.flags)?;
        zz::reject_needless_error(
            &cfg.error,
            cfg.has_validation(),
            "a `domain`, `len`, `chars`, `forbid`, `case`, or `parsed`",
        )?;
        let lit_macro = cfg.lit_macro()?;
        cfg.flags.set(TextFlag::LitMacro, lit_macro);
        let mut names = Names::default();
        if let Some(name) = cfg.error.named() {
            names.choose(TextName::Error, name.clone());
        }
        let names = names.resolve(item.ident.clone());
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

        let this = Self {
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
            visible_value,
        };
        this.check_variants()?;
        return Ok(this);
    }

    /// Stops the build if a setting is not possible for the string type.
    fn check_owner(
        owner: TextOwner,
        cfg: &mut Cfg,
    ) -> syn::Result<()> {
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
            && owner.const_try_make(cfg.konst, true)
        {
            return parsed.ty.fail(format!(
                "`parsed` calls `FromStr`, which is not const, and a `{}` \
                text's `try_make` is const at the selected level; write \
                `konst = none`",
                owner.name(),
            ));
        }
        return Ok(());
    }

    /// Whether `try_make` and the checks can be used in constants.
    fn ingress_konst(&self) -> bool {
        return self
            .owner
            .const_try_make(self.cfg.konst, self.cfg.has_validation());
    }

    /// Whether `message()` of the error can be used in constants.
    fn message_konst(&self) -> bool {
        return self.cfg.konst_for(&[Konsts::TryMake]);
    }

    /// The error type of `error = …`, and its name.
    fn ekran_error(
        &self,
        visibility: &syn::Visibility,
    ) -> Option<(TokenStream, ItemName)> {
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
                self.message_konst(),
            ),
        };
        return Some((error, self.names.item(TextName::Error)));
    }

    /// The variants of the error enum, in the order of the checks. There is
    /// only one if this error is possible.
    fn error_variants(&self) -> Vec<ErrorVariant> {
        let constraints = &self.cfg.constraints;
        let mut variants = Vec::new();
        if constraints.length_verdict().is_some() {
            variants.push(ErrorVariant {
                name: format_ident!("Length"),
                payload: Payload::Length,
                message: self.length_message(),
            });
        }
        for rule in constraints.char_rules() {
            variants.push(ErrorVariant {
                name: rule.variant(),
                payload: Payload::Character,
                message: self.character_message(rule),
            });
        }
        if let Some(parsed) = &constraints.parsed {
            variants.push(ErrorVariant {
                name: format_ident!("Parse"),
                payload: Payload::Foreign(parsed.error()),
                message: self.parsed_message(),
            });
        }
        for callback in self.cfg.validation.callbacks() {
            variants.push(ErrorVariant {
                name: callback_variant(callback),
                payload: Payload::None,
                message: self.callback_message(callback),
            });
        }
        return variants;
    }

    /// Stops the build if two variants have the same name.
    fn check_variants(&self) -> syn::Result<()> {
        if self.parts_error_name().is_none() {
            return Ok(());
        }
        let mut seen = BTreeSet::new();
        for variant in self.error_variants() {
            if !seen.insert(variant.name.to_string()) {
                return variant.name.fail(format!(
                    "the error has a variant named after each function, and \
                    `{}` would be there twice; rename the function",
                    variant.name,
                ));
            }
        }
        return Ok(());
    }

    /// Such as `Name: length not in 1..=8`.
    fn length_message(&self) -> String {
        let verdict = self.cfg.constraints.length_verdict().unwrap_or_default();
        return self.messages.rejection(Failure::TextLength, &verdict);
    }

    /// Such as `Name: character not allowed by forbid`.
    fn character_message(
        &self,
        rule: CharRule,
    ) -> String {
        let verdict = format!("not allowed by {}", rule.key().name());
        return self.messages.rejection(Failure::TextCharacter, &verdict);
    }

    /// Such as `Address: text not a SocketAddr`.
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

    /// Such as `Name: value rejected by is_short`.
    fn callback_message(
        &self,
        callback: &Function,
    ) -> String {
        let verdict = zz::rejected_by([callback]);
        return self.messages.rejection(Failure::Value, &verdict);
    }

    /// The error enum. Each variant is one reason why a text is not valid (ADR
    /// 0007, ADR 0032).
    fn parts_error(
        &self,
        name: &Ident,
        visibility: &syn::Visibility,
        doc: &str,
    ) -> TokenStream {
        let variants = self.error_variants();
        let foreign = variants
            .iter()
            .any(|it| matches!(it.payload, Payload::Foreign(_)));
        let debug = foreign.then(|| {
            let arms = variants.iter().map(ErrorVariant::debug);
            return quote! {
                impl ::core::fmt::Debug for #name {
                    #[inline(always)]
                    fn fmt(
                        &self,
                        __formatter: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        return match self {
                            #(#arms)*
                        };
                    }
                }
            };
        });
        return zz::ErrorEnum {
            name,
            visibility,
            doc,
            derive: (!foreign).then(|| zz::error_derive(true)),
            konst: self.message_konst(),
            debug,
            deref: false,
            arms: variants.iter().map(ErrorVariant::arm).collect(),
        }
        .tokens();
    }

    /// The name of the error enum. `None` if the error has no variants.
    fn parts_error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        return self
            .cfg
            .reports_parts()
            .then(|| self.names.get(TextName::Error));
    }

    /// Whether `is_valid` is needed. If the error says what is wrong, one
    /// `bool` is not enough.
    fn calls_is_valid(&self) -> bool {
        return self.parts_error_name().is_none()
            || (self.cfg.flags.has(TextFlag::LitMacro)
                && self.cfg.has_validation());
    }

    /// The code of the error for this reason.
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
            Part::Callback(callback) => {
                let variant = callback_variant(callback);
                quote! { #name::#variant }
            }
        };
        return quote! { ::core::result::Result::Err(#error) };
    }

    /// The condition for a `domain` that is a list. In constants, texts can't
    /// be compared with `==` on stable, so `stable` compares the bytes.
    fn membership(
        &self,
        values: &[syn::LitStr],
        stable: bool,
    ) -> TokenStream {
        if values.is_empty() {
            return quote! { false };
        }
        let hot =
            stable.then(|| Facet::internal(self.cfg.facet.as_ref(), "hot"));
        let members = values.iter().map(|value| match &hot {
            Some(hot) => quote! { #hot::same(__value, #value) },
            None => quote! { __value == #value },
        });
        return quote! { #(#members)||* };
    }

    /// The body of `is_valid`.
    fn validation_condition(&self) -> TokenStream {
        if let TextValidation::Values(values) = &self.cfg.validation {
            return self.membership(values, self.ingress_konst());
        }
        let value = quote! { __value };
        let mut conjuncts = self.declared_conditions(&value);
        conjuncts.extend(self.rest_conditions(&value));
        let validation = zz::Validation::calls(conjuncts);
        return quote! { #validation };
    }

    /// The conditions for `len` and the characters. If a friend is at least as
    /// strict, they are not checked again.
    fn declared_conditions(
        &self,
        value: &TokenStream,
    ) -> Vec<TokenStream> {
        let (scan, _) = self.character_calls();
        return self.cfg.constraints.declared_conditions(
            &scan,
            value,
            &quote! { 0 },
        );
    }

    /// The names of the two functions that look for a wrong character.
    fn character_fns(&self) -> (Ident, Ident) {
        return (
            self.names.get(TextName::CharacterScan),
            self.names.get(TextName::CharacterReport),
        );
    }

    /// The same with their path, to call them.
    fn character_calls(&self) -> (TokenStream, TokenStream) {
        let items = self.items();
        let (scan, report) = self.character_fns();
        return (quote! { #items::#scan }, quote! { #items::#report });
    }

    /// The path of the helper type that holds the generated functions.
    fn items(&self) -> TokenStream {
        return self.carrier().path();
    }

    /// A call of `is_valid`.
    fn is_valid_call(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let items = self.items();
        return quote! { #items::is_valid(#value) };
    }

    /// Whether an edit that only adds something can skip the beginning. That
    /// works if there are only rules such as `len` and `chars`. Your own
    /// functions and `parsed` must see the whole text.
    fn checks_from(&self) -> bool {
        return self.owner.is_string()
            && !self.visible_value
            && matches!(self.cfg.validation, TextValidation::None)
            && self.cfg.constraints.parsed.is_none()
            && self.cfg.constraints.declares();
    }

    /// The code that checks only the new part. `None` if everything must be
    /// checked.
    fn appended_call(
        &self,
        base: &TokenStream,
    ) -> Option<TokenStream> {
        if !self.checks_from() {
            return None;
        }
        let (items, name) = (self.items(), self.names.get(TextName::CheckFrom));
        let text = self.owner.as_str(&quote! { __value });
        return Some(quote! {
            match #items::#name(#text, #base) {
                ::core::result::Result::Ok(()) => ::core::result::Result::Ok(Self(__value)),
                ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
            }
        });
    }

    /// The code that checks `text`, and only then makes the value of `owner`.
    fn checked(
        &self,
        text: &TokenStream,
        owner: &TokenStream,
    ) -> TokenStream {
        if !self.cfg.has_validation() {
            return quote! { ::core::result::Result::Ok(Self(#owner)) };
        }
        let (items, check) = (self.items(), self.names.get(TextName::Check));
        return quote! {
            match #items::#check(#text) {
                ::core::result::Result::Ok(()) => ::core::result::Result::Ok(Self(#owner)),
                ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
            }
        };
    }

    /// The function that checks a text from `__base` on. It always checks the
    /// length.
    fn check_from_fn(&self) -> TokenStream {
        if !self.checks_from() {
            return TokenStream::new();
        }
        let (name, error) = (self.names.get(TextName::CheckFrom), &self.error);
        let konst = Konst::konst(self.ingress_konst());
        let text = quote! { __value };
        let base = quote! { __base };
        let (scan, report) = self.character_calls();
        let body = match self.parts_error_name() {
            Some(name) => {
                let checks = self.cfg.constraints.rejections(
                    (&scan, &report),
                    &text,
                    &base,
                    |it| Self::part_error(&name, Part::Constraint(it)),
                );
                quote! {
                    #checks
                    return ::core::result::Result::Ok(());
                }
            }
            None => zz::Validation::calls(
                self.cfg
                    .constraints
                    .declared_conditions(&scan, &text, &base),
            )
            .construct(
                zz::Check::Validate,
                zz::OnInvalid::Err(error.clone()),
                quote! { () },
            ),
        };
        return quote! {
            #[inline]
            #konst fn #name(
                __value: &::core::primitive::str,
                __base: ::core::primitive::usize,
            ) -> ::core::result::Result<(), #error> {
                #body
            }
        };
    }

    /// The function `check`, which checks a whole text.
    fn check_fn(&self) -> TokenStream {
        if !self.cfg.has_validation() {
            return TokenStream::new();
        }
        let (name, error) = (self.names.get(TextName::Check), &self.error);
        let konst = Konst::konst(self.ingress_konst());
        let text = quote! { __value };
        let body = if self.checks_from() {
            let (items, from) =
                (self.items(), self.names.get(TextName::CheckFrom));
            quote! { return #items::#from(__value, 0); }
        }
        else {
            match self.parts_error_name() {
                Some(name) => {
                    let checks = self.part_checks(&text, |part| {
                        return Self::part_error(&name, part);
                    });
                    quote! {
                        #checks
                        return ::core::result::Result::Ok(());
                    }
                }
                None => {
                    let is_valid = self.is_valid_call(&quote! { __value });
                    zz::Validation::calls(vec![is_valid]).construct(
                        zz::Check::Validate,
                        zz::OnInvalid::Err(error.clone()),
                        quote! { () },
                    )
                }
            }
        };
        return quote! {
            #[inline]
            #konst fn #name(
                __value: &::core::primitive::str,
            ) -> ::core::result::Result<(), #error> {
                #body
            }
        };
    }

    /// The conditions for `parsed` and your own functions. They are always
    /// checked, even for friends.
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
            .map(|it| self.callback_call(it, value));
        return parsed.into_iter().chain(callbacks).collect();
    }

    /// A call of one of your functions.
    fn callback_call(
        &self,
        callback: &Function,
        value: &TokenStream,
    ) -> TokenStream {
        let owner = self.ty.to_token_stream();
        return zz::call_callback(callback, Some(&owner), value);
    }

    /// The code that calls your functions, and returns the first error.
    fn callback_checks(
        &self,
        text: &TokenStream,
        fail: impl Fn(&Function) -> TokenStream,
    ) -> TokenStream {
        return self
            .cfg
            .validation
            .callbacks()
            .iter()
            .map(|it| {
                let call = self.callback_call(it, text);
                let fail = fail(it);
                return quote! {
                    if !#call {
                        return #fail;
                    }
                };
            })
            .collect();
    }

    /// The code that checks everything, and returns the first error.
    fn part_checks(
        &self,
        text: &TokenStream,
        fail: impl Fn(Part) -> TokenStream,
    ) -> TokenStream {
        let (scan, report) = self.character_calls();
        let constraints = self.cfg.constraints.rejections(
            (&scan, &report),
            text,
            &quote! { 0 },
            |it| fail(Part::Constraint(it)),
        );
        let callbacks =
            self.callback_checks(text, |it| fail(Part::Callback(it)));
        return quote! {
            #constraints
            #callbacks
        };
    }

    /// The method `parsed()`. It reads the text again. That can't fail, unless
    /// `FromStr` changes its mind.
    fn make_parsed(&self) -> TokenStream {
        let Some(parsed) = &self.cfg.constraints.parsed
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let target = parsed.anchored();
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
                #must_use
                #[inline(always)]
                #track_caller
                pub fn #name(&self) -> #target {
                    return #value;
                }
            }
        };
    }

    /// The body of `try_make`.
    fn try_make_body(&self) -> TokenStream {
        let text = self.owner.as_str(&quote! { __value });
        let checked = self.checked(&text, &quote! { __value });
        return quote! { return #checked; };
    }

    /// The traits of the facet crate.
    fn make_facet(&self) -> TokenStream {
        let Some(facet) = self.cfg.facet.as_ref()
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let konst = Konst::konst(self.facet_konst());
        let try_make = self.try_make_body();
        let parts = BaseParts {
            raw: self.raw.clone(),
            error: self.error.clone(),
            conversions: &Conversions::NONE,
            try_construct: (
                None,
                quote! {
                    let __value = __it;
                    #try_make
                },
            ),
            raw_body: quote! { return self.0; },
        };
        let base = facet.base_items(parts, &self.messages);
        let (typekin, text) = (facet.item("Typekin"), facet.item("Text"));
        let as_str = self.owner.as_str(&quote! { self.0 });
        let string = self.owner.has(TextGroup::StringRead).then(|| {
            let string = facet.item("TextString");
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
            let edit = facet.item("TextEdit");
            // These two are written here, because they can check only the new
            // part.
            let appends = self.checks_from().then(|| {
                let site = TextSite {
                    visibility: None,
                    ..self.inline_site()
                };
                return site.appends(|form, name| {
                    return format_ident!("{}{}", form.prefix(), name.name());
                });
            });
            return quote! {
                impl #edit for #ty {
                    #appends
                }
            };
        });
        return quote! {
            #konst impl #typekin for #ty {
                #base
            }

            #konst impl #text for #ty {
                #[inline(always)]
                fn as_str(&self) -> &::core::primitive::str {
                    return #as_str;
                }
            }

            #string

            #edit
        };
    }

    /// `try_make`, `into_inner` and similar methods, and the functions that
    /// check a text.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let raw = &self.raw;
        let ty_string = &self.ty_string;
        let ingress = Konst::konst(self.ingress_konst());
        let take = Konst::konst(self.owner.const_take(self.cfg.konst));
        let error = &self.error;
        let (scan, report) = self.character_fns();
        let scan = self.cfg.constraints.scan_fns(&scan, &report);
        let checks = [
            self.check_from_fn(),
            self.check_fn(),
        ];
        let try_make = self.try_make_body();
        let try_from_str = self
            .owner
            .copy_of(self.cfg.std, &quote! { __value })
            .map(|value| {
                let checked = self.checked(&quote! { __value }, &value);
                return quote! {
                    #[inline(always)]
                    pub fn try_from_str(
                        __value: &::core::primitive::str,
                    ) -> ::core::result::Result<Self, #error> {
                        return #checked;
                    }
                };
            });
        let map = self.owner.is_string().then(|| {
            return quote! {
                #[inline(always)]
                pub fn map<__F>(
                    self,
                    __function: __F,
                ) -> ::core::result::Result<Self, #error>
                where
                    __F: ::core::ops::FnOnce(&mut #ty_string),
                {
                    let mut __value = self.0;
                    __function(&mut __value);
                    return Self::try_make(__value);
                }
            };
        });
        let is_valid = self.calls_is_valid().then(|| {
            let validation = self.validation_condition();
            return quote! {
                #[must_use]
                #[inline(always)]
                #ingress fn is_valid(__value: &::core::primitive::str) -> ::core::primitive::bool {
                    #validation
                }
            };
        });

        let raw_fn = self.raw_fn();
        let carrier = self.carrier();
        let private = carrier.items(carrier.body(quote! {
            #scan

            #(#checks)*

            #is_valid
        }));
        return quote! {
            #private

            impl #ty {
                #[inline(always)]
                pub #ingress fn try_make(
                    __value: #raw,
                ) -> ::core::result::Result<Self, #error> {
                    #try_make
                }

                #try_from_str

                #map

                #[must_use]
                #[inline(always)]
                pub #take fn into_inner(self) -> #raw {
                    return self.0;
                }

                #raw_fn
            }
        };
    }

    /// `raw()`: the text as `&str`. Every text type has it under this name.
    fn raw_fn(&self) -> TokenStream {
        let name = self.names.get(TextName::RawFn);
        if self.owner.is_copy() {
            let konst = Konst::konst(self.owner.const_take(self.cfg.konst));
            return quote! {
                #[must_use]
                #[inline(always)]
                pub #konst fn #name(self) -> &'static ::core::primitive::str {
                    return self.0;
                }
            };
        }
        let konst = Konst::konst(self.access_konst());
        let text = self.owner.as_str(&quote! { self.0 });
        return quote! {
            #[must_use]
            #[inline(always)]
            pub #konst fn #name(&self) -> &::core::primitive::str {
                return #text;
            }
        };
    }

    /// Whether the traits of the facet crate can be used in constants.
    fn facet_konst(&self) -> bool {
        return self.cfg.konst_for(&[Konsts::Facet])
            && self.access_konst()
            && self.owner.const_take(self.cfg.konst)
            && self.ingress_konst();
    }

    /// The check for the macro for literals. It returns a proof that the
    /// literal is valid.
    fn literal_check(
        &self,
        proof: &Ident,
    ) -> TokenStream {
        let value = quote! { __value };
        let conjuncts = match &self.cfg.validation {
            TextValidation::Values(values) => {
                vec![self.membership(values, true)]
            }
            TextValidation::Callbacks(_) | TextValidation::None => {
                let mut conjuncts = self.declared_conditions(&value);
                conjuncts.extend(self.rest_conditions(&value));
                conjuncts
            }
        };
        return zz::Validation::calls(conjuncts).construct(
            zz::Check::Validate,
            zz::OnInvalid::None,
            quote! { #proof(__value) },
        );
    }

    /// The two functions that the macro for literals calls: the check, and the
    /// one that makes a value from the proof.
    fn make_literal(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let check = self.names.get(TextName::LiteralCheck);
        let proof = self.names.get(TextName::LiteralProof);
        let checked = self.literal_check(&proof);
        let violated = "typekin literal proof violated";
        let assertion = self
            .cfg
            .has_validation()
            .then(|| self.is_valid_call(&quote! { __proof.0 }));
        let built = TextOwner::StaticStr
            .converted_to(self.owner, self.cfg.std, &quote! { __proof.0 })
            .expect("a `&'static str` converts to every owner");
        let made = zz::Validation::calls(assertion.into_iter().collect())
            .construct(
                zz::Check::DebugOnly(violated),
                zz::OnInvalid::Panic(violated.to_string()),
                quote! { Self(#built) },
            );
        let construct = self.owner.is_copy() && self.ingress_konst();
        let konst = Konst::konst(construct);
        let proven = self.names.get(TextName::LiteralProven);
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        let carrier = self.carrier();
        let handle = carrier.handle(&self.names.get(TextName::Handle));
        let items = carrier.items(carrier.body(quote! {
            #must_use
            #[inline(always)]
            pub const fn #check(
                &self,
                __value: &'static ::core::primitive::str,
            ) -> ::core::option::Option<#proof> {
                #checked
            }

            #must_use
            #[inline(always)]
            pub #konst fn #proven(&self, __proof: #proof) -> Self {
                #made
            }
        }));
        return quote! {
            impl #ty {
                #handle
            }

            #items
        };
    }

    /// The type of the proof, and its name. Its field is private, so only the
    /// check can make one.
    fn literal_proof(
        &self,
        visibility: &syn::Visibility,
    ) -> Option<(TokenStream, Ident)> {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return None;
        }
        let name = self.names.get(TextName::LiteralProof);
        let allows = lint_allows(TEXT_LINTS);
        let proof = quote! {
            #[doc(hidden)]
            #allows
            #visibility struct #name(&'static ::core::primitive::str);
        };
        return Some((proof, name));
    }

    /// The macro for literals, such as `name!("abc")`.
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
            &self.cfg.lit,
            &self.messages,
            Facet::proof(self.cfg.facet.as_ref(), "TextKin"),
        )?;
        return Ok(Some(lit.building_with(
            self.names.get(TextName::LiteralCheck),
            self.names.get(TextName::LiteralProven),
        )));
    }

    /// Whether methods that only read can be used in constants.
    fn access_konst(&self) -> bool {
        return self.owner.const_read(self.cfg.konst);
    }

    /// The methods of `methods.rs`. With the facet crate, only those that are
    /// `const` and can't be in its traits.
    fn make_forwards(&self) -> TokenStream {
        let ty = &self.ty;
        let has = |group| self.owner.has(group);
        let name = |form, name| self.names.get(TextName::from((form, name)));
        let forwards = if self.cfg.facet.is_none() {
            self.inline_site().methods(has, name)
        }
        else if self.access_konst() && !self.facet_konst() {
            let mut reads = TokenStream::new();
            let field = quote! { self.0 };
            TextReads {
                read: &field,
                text: &self.owner.as_str(&field),
                visibility: Some(&quote! { pub }),
                konst: Some(&quote! { const }),
            }
            .emit(has, |it| name(Form::Regular, it), &mut reads);
            reads
        }
        else {
            return TokenStream::new();
        };

        return quote! {
            impl #ty {
                #forwards
            }
        };
    }

    /// How the methods of `methods.rs` look for this type.
    fn inline_site(&self) -> TextSite {
        return TextSite {
            take: quote! { self.0 },
            read: quote! { self.0 },
            text: self.owner.as_str(&quote! { self.0 }),
            build: quote! { Self::try_make },
            appended: self.appended_call(&quote! { __base }),
            error: self.error.clone(),
            visibility: Some(quote! { pub }),
            konst: Konst::konst(self.owner.const_take(self.cfg.konst)),
            access_konst: Konst::konst(self.access_konst()),
            vec: self.cfg.alloc_path(quote! { vec::Vec }),
        };
    }

    /// `text + "abc"`, and the traits that turn a text into a `&str`.
    fn make_str_access(&self) -> TokenStream {
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });
        let add = self.owner.is_string().then(|| {
            let added = match self.appended_call(&quote! { __base }) {
                Some(appended) => quote! {
                    {
                        let mut __value = self.0;
                        let __base = __value.len();
                        __value.push_str(__text);
                        #appended
                    }
                },
                None => quote! { self.map(|__value| __value.push_str(__text)) },
            };
            let added = zz::unwrap_or_panic(
                added,
                &self.messages.panic(Failure::TextAdd),
            );
            let FnAttrs { track_caller, .. } =
                FnAttrs::of(self.cfg.has_validation(), Output::Unmarked);
            return quote! {
                impl ::core::ops::Add<&::core::primitive::str> for #ty {
                    type Output = Self;

                    #[inline(always)]
                    #track_caller
                    fn add(self, __text: &::core::primitive::str) -> Self {
                        return #added;
                    }
                }
            };
        });

        return quote! {
            #add

            impl ::core::convert::AsRef<::core::primitive::str> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &::core::primitive::str {
                    return #as_str;
                }
            }

            impl ::core::convert::AsRef<[::core::primitive::u8]> for #ty {
                #[inline(always)]
                fn as_ref(&self) -> &[::core::primitive::u8] {
                    return (#as_str).as_bytes();
                }
            }

            impl ::core::borrow::Borrow<::core::primitive::str> for #ty {
                #[inline(always)]
                fn borrow(&self) -> &::core::primitive::str {
                    return #as_str;
                }
            }

            impl ::core::ops::Deref for #ty {
                type Target = ::core::primitive::str;

                #[inline(always)]
                fn deref(&self) -> &Self::Target {
                    return #as_str;
                }
            }
        };
    }

    /// `Debug`: `Name("abc")`.
    fn make_debug(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Debug) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let name = ty.unraw().to_string();
        let as_str = self.owner.as_str(&quote! { self.0 });

        return quote! {
            impl ::core::fmt::Debug for #ty {
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter
                        .debug_tuple(#name)
                        .field(&#as_str)
                        .finish();
                }
            }
        };
    }

    /// `Hash`. It must be the same as for `str`, so that a `HashMap` can be
    /// searched with a `&str`.
    fn make_hash(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Hash) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });

        return quote! {
            impl ::core::hash::Hash for #ty {
                #[inline(always)]
                fn hash<__H>(
                    &self,
                    __state: &mut __H,
                )
                where
                    __H: ::core::hash::Hasher,
                {
                    return ::core::hash::Hash::hash(
                        #as_str,
                        __state,
                    );
                }
            }
        };
    }

    /// Compares a text with a `str`. The other direction, `str == text`, is
    /// left out on purpose. It could make type inference in your crate harder.
    fn make_comparison(&self) -> TokenStream {
        let ty = &self.ty;
        let this = self.owner.as_str(&quote! { self.0 });

        return quote! {
            impl ::core::cmp::PartialEq<::core::primitive::str> for #ty {
                #[inline(always)]
                fn eq(
                    &self,
                    __that: &::core::primitive::str,
                ) -> ::core::primitive::bool {
                    return #this == __that;
                }
            }

            impl ::core::cmp::PartialEq<&::core::primitive::str> for #ty {
                #[inline(always)]
                fn eq(
                    &self,
                    __that: &&::core::primitive::str,
                ) -> ::core::primitive::bool {
                    return #this == *__that;
                }
            }
        };
    }

    /// `From`: into the string, and back if every string is valid.
    fn make_conversions(&self) -> TokenStream {
        let ty = &self.ty;
        let raw = &self.raw;
        let into_raw = quote! {
            impl ::core::convert::From<#ty> for #raw {
                #[inline(always)]
                fn from(__value: #ty) -> Self {
                    return __value.into_inner();
                }
            }
        };
        if self.cfg.has_validation() {
            return into_raw;
        }
        let konst = Konst::konst(self.cfg.konst_for(&[Konsts::From]));
        let from_str =
            self.owner
                .copy_of(self.cfg.std, &quote! { __value })
                .map(|value| {
                    return quote! {
                        impl ::core::convert::From<&::core::primitive::str> for #ty {
                            #[inline(always)]
                            fn from(__value: &::core::primitive::str) -> Self {
                                return Self(#value);
                            }
                        }
                    };
                });

        return quote! {
            #into_raw

            #konst impl ::core::convert::From<#raw> for #ty {
                #[inline(always)]
                fn from(__value: #raw) -> Self {
                    return Self(__value);
                }
            }

            #from_str
        };
    }

    /// `FromStr`.
    fn make_from_str(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::FromStr) {
            return TokenStream::new();
        }
        let Some(value) = self.owner.copy_of(self.cfg.std, &quote! { __text })
        else {
            return TokenStream::new();
        };
        let ty = &self.ty;
        let error = &self.error;
        let checked = self.checked(&quote! { __text }, &value);

        return quote! {
            impl ::core::str::FromStr for #ty {
                type Err = #error;

                #[inline(always)]
                fn from_str(__text: &::core::primitive::str) -> ::core::result::Result<Self, #error> {
                    return #checked;
                }
            }
        };
    }

    /// `TryFrom<&str>` and `TryFrom<String>`. They are left out if there is a
    /// `From`, because Rust then adds them.
    fn make_try_from(&self) -> TokenStream {
        let std = self.cfg.std;
        let Some(from_str) = self.owner.copy_of(std, &quote! { __value })
        else {
            return TokenStream::new();
        };
        let from_string = self
            .owner
            .of_string(std, &quote! { __value })
            .expect("an owner built from a `&str` is built from a `String`");
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let error = &self.error;
        let validated = self.cfg.has_validation();
        let try_from_str = validated.then(|| {
            let checked = self.checked(&quote! { __value }, &from_str);
            return quote! {
                impl ::core::convert::TryFrom<&::core::primitive::str> for #ty {
                    type Error = #error;

                    #[inline(always)]
                    fn try_from(__value: &::core::primitive::str) -> ::core::result::Result<Self, #error> {
                        return #checked;
                    }
                }
            };
        });
        let try_from_string = (validated || !self.owner.is_string()).then(|| {
            let checked =
                self.checked(&quote! { __value.as_str() }, &from_string);
            return quote! {
                impl ::core::convert::TryFrom<#ty_string> for #ty {
                    type Error = #error;

                    #[inline(always)]
                    fn try_from(__value: #ty_string) -> ::core::result::Result<Self, #error> {
                        return #checked;
                    }
                }
            };
        });

        return quote! {
            #try_from_str

            #try_from_string
        };
    }

    /// `const` for `Default`, or nothing.
    fn default_konst(&self) -> Option<TokenStream> {
        return Konst::konst(
            self.owner.const_empty() && self.cfg.konst_for(&[Konsts::Default]),
        );
    }

    /// `Default`: the empty text. `check_default` already made sure that it is
    /// valid. If possible, it is also a constant, `EMPTY`.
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

    /// `Default` for `with = default_or_panic`. It asks `parsed` and your own
    /// functions if `""` is valid, and panics if not.
    fn make_default_or_panic(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::DefaultOrPanic) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let empty = self.owner.empty(self.cfg.std);
        let calls = self.rest_conditions(&quote! { "" });
        let made = zz::Validation::calls(calls).construct(
            zz::Check::Validate,
            zz::OnInvalid::Panic(self.messages.panic(Failure::Default)),
            quote! { Self(#empty) },
        );
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.cfg.has_validation(), Output::Unmarked);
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

    /// `Display`: the text itself.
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
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(#as_str, __formatter);
                }
            }
        };
    }

    /// Whether friends can be used in constants.
    fn is_friendship_konst(&self) -> bool {
        return self.cfg.konst_for(&[Konsts::Friendship])
            && self.owner.const_take(self.cfg.konst)
            && self.ingress_konst()
            && (self.cfg.facet.is_none()
                || self.cfg.konst_for(&[Konsts::Facet]));
    }

    /// The same for friends that are typekin types. The macro doesn't know
    /// their string type, so this only works if there is nothing to copy.
    fn is_published_konst(&self) -> bool {
        return self.is_friendship_konst()
            && self.owner == TextOwner::StaticStr;
    }

    /// The friends, and the functions `of` and `try_of` that accept them.
    fn make_friendship(&self) -> TokenStream {
        let mut impls = TokenStream::new();
        for friend in self
            .cfg
            .friends
            .iter()
            .filter(|friend| friend.has(Capability::Make))
        {
            self.make_friend_impl(friend, &mut impls);
        }
        if impls.is_empty() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let is_konst = self.is_friendship_konst();
        let konst = Konst::konst(is_konst);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.cfg.has_validation(), Output::Value);
        let implied = self.implied_consts();
        let owners = self.friend_checks();
        let owner_into = self.make_owner_into();
        let error = &self.error;
        let (declaration, make, try_make, made, tried) = match self.facet() {
            Some(facet) => {
                let make = facet.path("Make", ty);
                let try_make = facet.path("TryMake", ty);
                let made = quote! { <__T as #make>::make(__value) };
                let tried = quote! { <__T as #try_make>::try_make(__value) };
                (facet.declaration(), make, try_make, made, tried)
            }
            None => {
                let seal = self.names.get(TextName::MakeTrait);
                let declaration = quote! {
                    #konst trait #seal {
                        fn make_text(self) -> #ty;
                        fn try_make_text(
                            self,
                        ) -> ::core::result::Result<#ty, #error>;
                    }
                };
                (
                    declaration,
                    quote! { #seal },
                    quote! { #seal },
                    quote! { #seal::make_text(__value) },
                    quote! { #seal::try_make_text(__value) },
                )
            }
        };
        let bound = Konst::bound(is_konst, make);
        let try_bound = Konst::bound(is_konst, try_make);

        return quote! {
            #declaration

            #implied

            #owners

            #owner_into

            #impls

            impl #ty {
                #[allow(private_bounds)]
                #must_use
                #[inline(always)]
                #track_caller
                pub #konst fn of<__T>(__value: __T) -> Self
                where
                    __T: #bound,
                {
                    return #made;
                }

                #[allow(private_bounds)]
                #[inline(always)]
                pub #konst fn try_of<__T>(
                    __value: __T,
                ) -> ::core::result::Result<Self, #error>
                where
                    __T: #try_bound,
                {
                    return #tried;
                }
            }
        };
    }

    /// The facet crate's traits for friends (ADR 0038).
    fn facet(&self) -> Option<FacetProtocol> {
        return self.cfg.facet.clone().map(|facet| {
            return FacetProtocol {
                facet,
                token: self.names.get(TextName::Token),
            };
        });
    }

    /// Stops the build if a friend owns its text, but this type is a
    /// `&'static str`. Only the compiler can see that.
    fn friend_checks(&self) -> TokenStream {
        let facet = self.cfg.facet.as_ref();
        let kin = Facet::proof(facet, "TextKin");
        let target = self.ty.unraw().to_string();
        let mut checks = TokenStream::new();
        for friend in self.published_friends() {
            let source = self.friend_type(friend);
            let written = friend.spelled();
            let domain = quote! { <#source as #kin>::DOMAIN };
            let mut arms = TokenStream::new();
            for owner in
                TextOwner::all().filter(|it| !it.converts_to(self.owner))
            {
                let tag = owner.tag(facet);
                let panic = zz::panic_with(&format!(
                    "{target}: cannot borrow a `{}` source for `'static`: \
                    {written}",
                    owner.name(),
                ));
                quote_into! { &mut arms => #tag => #panic, }
            }
            let owners = match arms.is_empty() {
                true => quote! { let _ = &#domain; },
                false => quote! {
                    match #domain.owner() {
                        #arms
                        _ => {}
                    }
                },
            };
            quote_into! { &mut checks =>
                const _: () = { #owners };
            }
        }
        return checks;
    }

    /// The friends that are typekin types. The others come with a function that
    /// turns them into a string.
    fn published_friends(&self) -> impl Iterator<Item = &Friend> {
        return self
            .cfg
            .friends
            .iter()
            .filter(|friend| friend.conv.is_none());
    }

    /// The type of a friend.
    fn friend_type(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let ty = &self.ty;
        let path = friend.ty.path();
        return match path.is_ident("Self") {
            true => quote! { #ty },
            false => anchor_path(path).to_token_stream(),
        };
    }

    /// One constant for each friend: whether its rules are at least as strict
    /// as ours.
    fn implied_consts(&self) -> TokenStream {
        if !self.cfg.has_validation() {
            return TokenStream::new();
        }
        let items = self.items();
        let mut consts = TokenStream::new();
        let mut checks = TokenStream::new();
        for (index, friend) in self.published_friends().enumerate() {
            let name = self.names.get(TextName::Implied(index));
            let value = self.implied_value(friend);
            quote_into! { &mut consts =>
                #[doc(hidden)]
                const #name: ::core::primitive::bool = #value;
            }
            quote_into! { &mut checks =>
                const _: ::core::primitive::bool = #items::#name;
            }
        }
        if consts.is_empty() {
            return TokenStream::new();
        }
        let carrier = self.carrier();
        let consts = carrier.items(carrier.body(consts));

        return quote! {
            #consts

            #checks
        };
    }

    /// The value of such a constant. It compares what the friend publishes with
    /// our own rules.
    fn implied_value(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let source = self.friend_type(friend);
        let kin = Facet::proof(self.cfg.facet.as_ref(), "TextKin");
        let within = Facet::internal(self.cfg.facet.as_ref(), "text_within");
        let ty = &self.ty;
        let target = match self.visible_value {
            true => self.text_domain(true),
            false => quote! { <#ty as #kin>::DOMAIN },
        };
        return quote! {
            <#source as #kin>::DOMAIN.is_vouched()
                && #within::implies(&<#source as #kin>::DOMAIN, &#target)
        };
    }

    /// What the type publishes. If the field is not private, that is only the
    /// string type, without the rules (`constrained`).
    fn text_domain(
        &self,
        constrained: bool,
    ) -> TokenStream {
        let facet = self.cfg.facet.as_ref();
        let domain = Facet::proof(facet, "TextDomain");
        let ty = &self.ty;
        let owner = self.owner.tag(facet);
        let shape = constrained.then(|| match &self.cfg.validation {
            TextValidation::Values(values) => {
                quote! { .with_values(&[#(#values),*]) }
            }
            TextValidation::Callbacks(_) | TextValidation::None => {
                self.cfg.constraints.domain_builders()
            }
        });
        return quote! { #domain::<#ty>::new(#owner) #shape };
    }

    /// The impl of `TextKin`, which tells other types about the values of this
    /// one.
    fn make_typekin_source(&self) -> TokenStream {
        let ty = &self.ty;
        let facet = self.cfg.facet.as_ref();
        let kin = Facet::proof(facet, "TextKin");
        let domain = Facet::proof(facet, "TextDomain");
        let shape = self.text_domain(!self.visible_value);
        let dsl = self.cfg.domain_dsl();
        let hash = declaration(ty);
        let value = quote! {
            #shape.with_domain_dsl(#dsl).with_declaration(#hash)
        };
        let value = match self.cfg.unsafe_code {
            // SAFETY (U8): every ingress checks the declared facts or
            // proves them from a vouched source. A visible field publishes
            // no restrictions. `into_inner` always returns this owner.
            UnsafeCode::Allow => {
                zz::unsafe_block(ty.span(), quote! { #value.vouched() })
            }
            UnsafeCode::Deny => value,
        };
        let literal = self.make_literal();
        return quote! {
            impl #kin for #ty {
                const DOMAIN: #domain<Self> = #value;
            }

            #literal
        };
    }

    /// The helper type that holds the generated functions (ADR 0026).
    fn carrier(&self) -> Carrier {
        return Carrier::new(
            self.names.get(TextName::Items),
            self.ty.clone(),
            syn::Generics::default(),
        );
    }

    /// A private trait that turns the string of a friend into ours. The macro
    /// doesn't know which type that is, so there is an impl for all four. One
    /// that is not possible panics, but `friend_checks` stops the build before
    /// that.
    fn make_owner_into(&self) -> TokenStream {
        if self.published_friends().next().is_none() {
            return TokenStream::new();
        }
        let trait_name = self.names.get(TextName::OwnerTrait);
        let raw = &self.raw;
        let is_konst = self.is_published_konst();
        let konst = Konst::konst(is_konst);
        let mut out = quote! {
            #konst trait #trait_name {
                fn into_owner(self) -> #raw;
            }
        };
        for source in TextOwner::all() {
            let source_raw = source.raw(self.cfg.std);
            let converted =
                source.converted_to(self.owner, self.cfg.std, &quote! { self });
            let konst = Konst::konst(is_konst && source == self.owner);
            let FnAttrs { track_caller, .. } =
                FnAttrs::of(converted.is_none(), Output::Unmarked);
            let body = match converted {
                Some(value) => quote! { return #value; },
                None => zz::panic_with("typekin text owner invariant violated"),
            };
            quote_into! { &mut out =>
                #konst impl #trait_name for #source_raw {
                    #[inline(always)]
                    #track_caller
                    fn into_owner(self) -> #raw {
                        #body
                    }
                }
            }
        }
        return out;
    }

    /// The impl for one friend.
    fn make_friend_impl(
        &self,
        friend: &Friend,
        out: &mut TokenStream,
    ) {
        let ty = &self.ty;
        let error = &self.error;
        let konst = Konst::konst(match &friend.conv {
            Some(_) => self.is_friendship_konst(),
            None => self.is_published_konst(),
        });
        let friend_ty = self.friend_type(friend);
        let (value, implied) = self.friend_value(friend, &friend_ty);
        let make = self.make_friend_body(&value, implied.as_ref());
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.cfg.has_validation(), Output::Unmarked);
        let Some(facet) = self.facet()
        else {
            let seal = self.names.get(TextName::MakeTrait);
            let try_make = self.try_make_friend_body(&value, implied.as_ref());
            quote_into! { out =>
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
            }
            return;
        };
        // The facet crate has a `try_make` that checks everything. A friend may
        // need less, so it gets its own.
        let raw = &self.raw;
        let (seal, try_make_trait, make_trait) = (
            facet.path("Seal", ty),
            facet.path("TryMake", ty),
            facet.path("Make", ty),
        );
        let try_make = implied.is_some().then(|| {
            let try_make = self.try_make_friend_body(&value, implied.as_ref());
            return quote! {
                #[inline(always)]
                fn try_make(
                    self,
                ) -> ::core::result::Result<#ty, #error> {
                    #try_make
                }
            };
        });
        quote_into! { out =>
            #konst impl #seal for #friend_ty {
                #[inline(always)]
                fn conversion(self) -> #raw {
                    return #value;
                }
            }

            #konst impl #try_make_trait for #friend_ty {
                #try_make
            }

            #konst impl #make_trait for #friend_ty {
                #[inline(always)]
                #track_caller
                fn make(self) -> #ty {
                    #make
                }
            }
        }
    }

    /// The code that turns a friend into our string type, and the constant that
    /// says whether it needs no check.
    fn friend_value(
        &self,
        friend: &Friend,
        source: &TokenStream,
    ) -> (TokenStream, Option<TokenStream>) {
        return match &friend.conv {
            Some(conv) => {
                let conv = anchor_path(conv);
                (quote! { #conv(self) }, None)
            }
            None => {
                let index = self
                    .published_friends()
                    .position(|it| it == friend)
                    .expect("a friend with a published domain");
                let name = self.names.get(TextName::Implied(index));
                let into = self.names.get(TextName::OwnerTrait);
                let inner = friend.reader(format_ident!("into_inner"));
                let value = quote! {
                    #into::into_owner(<#source>::#inner(self))
                };
                let items = self.items();
                (value, Some(quote! { #items::#name }))
            }
        };
    }

    /// The code of `of`: it panics if the text is not valid.
    fn make_friend_body(
        &self,
        value: &TokenStream,
        skips: Option<&TokenStream>,
    ) -> TokenStream {
        let ty = &self.ty;
        if !self.cfg.has_validation() {
            return quote! { return #ty(#value); };
        }
        let message = self.messages.panic(Failure::TextFriend);
        let made =
            zz::unwrap_or_panic(quote! { #ty::try_make(__value) }, &message);
        let implied = skips.map(|skips| {
            let rest =
                self.rest_conditions(&self.owner.as_str(&quote! { __value }));
            let made = zz::Validation::calls(rest).construct(
                zz::Check::Validate,
                zz::OnInvalid::Panic(message.clone()),
                quote! { #ty(__value) },
            );
            return quote! {
                if #skips {
                    #made
                }
            };
        });
        return quote! {
            let __value = #value;
            #implied
            return #made;
        };
    }

    /// The code of `try_of`: it returns an error if the text is not valid.
    fn try_make_friend_body(
        &self,
        value: &TokenStream,
        skips: Option<&TokenStream>,
    ) -> TokenStream {
        let ty = &self.ty;
        if !self.cfg.has_validation() {
            return quote! { return ::core::result::Result::Ok(#ty(#value)); };
        }
        let implied = skips.map(|skips| {
            let text = self.owner.as_str(&quote! { __value });
            let made = match self.parts_error_name() {
                Some(error) => {
                    let parsed =
                        self.cfg.constraints.parsed_rejection(&text, |it| {
                            return Self::part_error(
                                &error,
                                Part::Constraint(it),
                            );
                        });
                    let callbacks = self.callback_checks(&text, |it| {
                        return Self::part_error(&error, Part::Callback(it));
                    });
                    quote! {
                        #parsed
                        #callbacks
                        return ::core::result::Result::Ok(#ty(__value));
                    }
                }
                None => zz::Validation::calls(self.rest_conditions(&text))
                    .construct(
                        zz::Check::Validate,
                        zz::OnInvalid::Err(self.error.clone()),
                        quote! { #ty(__value) },
                    ),
            };
            return quote! {
                if #skips {
                    #made
                }
            };
        });
        return quote! {
            let __value = #value;
            #implied
            return #ty::try_make(__value);
        };
    }

    /// `Serialize` and `Deserialize`. A `&'static str` can only be written.
    fn make_serde(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Serde) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });
        // The facet crate can write a text. Reading is here, because the text
        // has to be checked.
        let serialized = match self.cfg.facet.as_ref() {
            Some(facet) => {
                let serde = facet.item("serde");
                quote! { return #serde::serialize_text(self, __serializer); }
            }
            None => quote! {
                return <::core::primitive::str as ::serde::Serialize>::serialize(
                    #as_str,
                    __serializer,
                );
            },
        };
        let deserialized = self.deserialize_body();
        let check = deserialized.as_ref().and_then(|_| self.serde_check_fn());
        let impls = zz::serde_impls(ty, &serialized, deserialized.as_ref());
        return quote! {
            #impls

            #check
        };
    }

    /// The check for Serde. It is the same as `check`, but with an error
    /// message for Serde (ADR 0007).
    fn serde_check_fn(&self) -> Option<TokenStream> {
        if !self.cfg.has_validation() {
            return None;
        }
        let name = self.names.get(TextName::CheckSerde);
        let custom = quote! { <__E as ::serde::de::Error>::custom };
        let text = quote! { __value };
        let body = match self.cfg.reports_parts() {
            true => {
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
                        Part::Callback(callback) => {
                            let head = format!(
                                "{}: ",
                                self.callback_message(callback)
                            );
                            quote! {
                                #custom(::core::format_args!("{}{}", #head, __value))
                            }
                        }
                    };
                    return quote! { ::core::result::Result::Err(#error) };
                });
                quote! {
                    #checks
                    return ::core::result::Result::Ok(());
                }
            }
            false => {
                let head = self.messages.head(Failure::Value);
                let is_valid = self.is_valid_call(&quote! { __value });
                zz::Validation::calls(vec![is_valid]).construct(
                    zz::Check::Validate,
                    zz::OnInvalid::Err(quote! {
                        #custom(::core::format_args!("{}{}", #head, __value))
                    }),
                    quote! { () },
                )
            }
        };
        let carrier = self.carrier();
        return Some(carrier.items(carrier.body(quote! {
            #[inline(always)]
            fn #name<__E>(
                __value: &::core::primitive::str,
            ) -> ::core::result::Result<(), __E>
            where
                __E: ::serde::de::Error,
            {
                #body
            }
        })));
    }

    /// The code of `Deserialize`. It works like that of `String`, but checks
    /// the text before it makes a value.
    fn deserialize_body(&self) -> Option<TokenStream> {
        let std = self.cfg.std;
        let owned = self.owner.of_string(std, &quote! { __value })?;
        let copied = self.owner.copy_of(std, &quote! { __value })?;
        let ty = &self.ty;
        let ty_string = &self.ty_string;
        let vec = self.cfg.alloc_path(quote! { vec::Vec });
        let check = |text: TokenStream| {
            if !self.cfg.has_validation() {
                return TokenStream::new();
            }
            let (items, name) =
                (self.items(), self.names.get(TextName::CheckSerde));
            return quote! {
                if let ::core::result::Result::Err(__error @ _) = #items::#name::<__E>(#text) {
                    return ::core::result::Result::Err(__error);
                }
            };
        };
        let (check_str, check_string) = (
            check(quote! { __value }),
            check(quote! { __value.as_str() }),
        );
        return Some(quote! {
            struct __Visitor;

            impl<'__de> ::serde::de::Visitor<'__de> for __Visitor {
                type Value = #ty;

                fn expecting(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __formatter.write_str("a string");
                }

                #[inline(always)]
                fn visit_str<__E>(
                    self,
                    __value: &::core::primitive::str,
                ) -> ::core::result::Result<#ty, __E>
                where
                    __E: ::serde::de::Error,
                {
                    #check_str
                    return ::core::result::Result::Ok(#ty(#copied));
                }

                #[inline(always)]
                fn visit_string<__E>(
                    self,
                    __value: #ty_string,
                ) -> ::core::result::Result<#ty, __E>
                where
                    __E: ::serde::de::Error,
                {
                    #check_string
                    return ::core::result::Result::Ok(#ty(#owned));
                }

                fn visit_bytes<__E>(
                    self,
                    __value: &[::core::primitive::u8],
                ) -> ::core::result::Result<#ty, __E>
                where
                    __E: ::serde::de::Error,
                {
                    return match ::core::str::from_utf8(__value) {
                        ::core::result::Result::Ok(__text @ _) => self.visit_str(__text),
                        ::core::result::Result::Err(_) => ::core::result::Result::Err(
                            <__E as ::serde::de::Error>::invalid_value(
                                ::serde::de::Unexpected::Bytes(__value),
                                &self,
                            ),
                        ),
                    };
                }

                fn visit_byte_buf<__E>(
                    self,
                    __value: #vec<::core::primitive::u8>,
                ) -> ::core::result::Result<#ty, __E>
                where
                    __E: ::serde::de::Error,
                {
                    return match #ty_string::from_utf8(__value) {
                        ::core::result::Result::Ok(__text @ _) => self.visit_string(__text),
                        ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(
                            <__E as ::serde::de::Error>::invalid_value(
                                ::serde::de::Unexpected::Bytes(&__error.into_bytes()),
                                &self,
                            ),
                        ),
                    };
                }
            }

            return ::serde::Deserializer::deserialize_string(__deserializer, __Visitor);
        });
    }

    /// Stops the build if a friend is not a text type, or is this type itself.
    fn check_friends(&self) -> syn::Result<()> {
        for friend in self.published_friends() {
            let path = friend.ty.path();
            if friend.source_primitive().is_some() {
                let ty = friend.spelled();
                return path.fail(format!(
                    "`{ty}` is no text; use `mapped = Make for \
                    function({ty})`"
                ));
            }
            if path.is_ident("Self") || path.is_ident(&self.ty) {
                return path.fail(
                    "a type always admits its own values; remove this friend",
                );
            }
        }
        return Ok(());
    }

    /// All impls together.
    fn scope(&self) -> TokenStream {
        let parts: [TextPart; 17] = [
            Self::make_core,
            Self::make_forwards,
            Self::make_facet,
            Self::make_str_access,
            Self::make_debug,
            Self::make_hash,
            Self::make_comparison,
            Self::make_conversions,
            Self::make_from_str,
            Self::make_try_from,
            Self::make_default,
            Self::make_default_or_panic,
            Self::make_display,
            Self::make_parsed,
            Self::make_friendship,
            Self::make_typekin_source,
            Self::make_serde,
        ];
        let items = parts.iter().map(|make| make(self)).collect();
        return lint_scope(TEXT_LINTS, items);
    }

    /// Puts everything together.
    fn ekran(mut self) -> syn::Result<TokenStream> {
        self.check_friends()?;
        let mut envelope =
            Envelope::new(&self.cfg, &mut self.item, self.cfg.tree.as_ref())?;
        let _emission = envelope.emission();
        envelope.prepare(&mut self.item);
        let lit = self.lit_macro(envelope.declared())?;
        let lit_definition =
            lit.as_ref().map(|lit| envelope.lit_definition(lit));

        let lit_guard = lit.as_ref().map(LitMacro::guard);
        let repr = repr_transparent();
        let derive_clone = self.cfg.flags.has(TextFlag::Clone).then(|| {
            return match self.owner.is_copy() {
                true => derive_attr(quote! {
                    ::core::clone::Clone,
                    ::core::marker::Copy
                }),
                false => derive_attr(quote! { ::core::clone::Clone }),
            };
        });
        let derive_comparisons = derive_attr(quote! {
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::core::cmp::PartialOrd,
            ::core::cmp::Ord
        });
        let error = self
            .ekran_error(&envelope.beside())
            .map(|(error, name)| {
                envelope.export(envelope.declared().clone(), name)?;
                return Ok::<_, syn::Error>(error);
            })
            .transpose()?;
        let proof = self
            .literal_proof(&envelope.beside())
            .map(|(proof, name)| {
                envelope.export(
                    envelope.declared().clone(),
                    ItemName::derived(name),
                )?;
                return Ok::<_, syn::Error>(proof);
            })
            .transpose()?;
        let scope = self.scope();
        let carrier = self.carrier().declaration();

        // The generated code is in another module, where the field has the full
        // path of its type. This line makes sure that what you wrote is the
        // same type.
        let owner_check = envelope.is_hidden().then(|| {
            let field = self.item.fields.iter_mut().next().expect("text field");
            let written =
                std::mem::replace(&mut field.ty, syn::Type::Verbatim(self.raw));
            let ty = &self.ty;
            return quote! { const _: fn(#ty) -> #written = #ty::into_inner; };
        });
        let mut tokens = envelope.finish(
            quote! { #repr #derive_clone #derive_comparisons },
            self.item,
            quote! {
                #error
                #proof
                #carrier
                #lit_definition
                #lit_guard
                #scope
            },
        );
        tokens.extend(owner_check);
        return Ok(tokens);
    }
}
