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
    spelled,
};

/// The whole text expansion: the struct first, then its generated code.
pub(crate) fn ekran(
    attr: Cfg,
    item: ItemStruct,
) -> syn::Result<TokenStream> {
    return TextMaker::new(item, attr)?.ekran();
}

/// What a text item may write itself, with the flag of typekin's own;
/// `Copy` only for a `Copy` owner (`TextOwner::is_copy`).
const ITEM_ATTRS: [(zz::ItemAttr, TextFlag); 4] = [
    (zz::ItemAttr::Derive(zz::StdTrait::Clone), TextFlag::Clone),
    (zz::ItemAttr::Derive(zz::StdTrait::Copy), TextFlag::Clone),
    (zz::ItemAttr::Derive(zz::StdTrait::Debug), TextFlag::Debug),
    (zz::ItemAttr::Derive(zz::StdTrait::Hash), TextFlag::Hash),
];

/// What failed, for the code that reports it: a constraint, or a callback.
enum Part<'a> {
    Constraint(Rejection),
    Callback(&'a Function),
}

/// The error variant of `callback`: `IsShort` for `self::is_short(_)`.
fn callback_variant(callback: &Function) -> Ident {
    let name = callback.name();
    let text = name.unraw().to_string();
    let words = text.split('_').map(|word| {
        let mut letters = word.chars();
        let first = letters.next().map(|it| it.to_ascii_uppercase());
        return first.into_iter().chain(letters).collect::<String>();
    });
    return Ident::new(&words.collect::<String>(), name.span());
}

/// What a variant of the generated error carries.
enum Payload {
    /// `{ length: usize }`.
    Length,
    /// `{ character: char, offset: usize }`.
    Character,
    /// A value of the consumer's type, written by its `Display`: a
    /// `FromStr` error.
    Foreign(TokenStream),
    None,
}

/// One variant of the enum `error = Name` generates.
struct ErrorVariant {
    name: Ident,
    payload: Payload,
    /// What `message()` returns for it.
    message: String,
}

impl ErrorVariant {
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

    /// The variant as the shared error emitter takes it: `Display` writes
    /// the message, then `: ` and the context.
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

    /// The hand-written `Debug` arm, a foreign payload by its `Display`.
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

/// One of the emitters whose items go into a text's scopes.
type TextPart = fn(&TextMaker) -> TokenStream;

pub(crate) struct TextMaker {
    item: ItemStruct,
    ty: Ident,
    /// What the field holds the text in (ADR 0031).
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
    /// Whether code outside the type can write its field, so it may hold
    /// any text: it then publishes no facts for `typekin` friends.
    visible_value: bool,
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

    /// What the owner cannot have (ADR 0031): an explicit `from_str` is
    /// an error at the flag; by default `from_str` is off where the owner
    /// cannot be built from a `&str`. `parsed` is never `const`, so beside
    /// a `const` `try_make` it is an error at its type.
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

    /// `try_make` and its validation helpers share a constant call path.
    fn ingress_konst(&self) -> bool {
        return self
            .owner
            .const_try_make(self.cfg.konst, self.cfg.has_validation());
    }

    /// Whether the error's `message()` is `const`: by `konst_try_make`, as
    /// integral's, whatever the owner, since it reads nothing from it.
    fn message_konst(&self) -> bool {
        return self.cfg.konst_for(&[Konsts::TryMake]);
    }

    /// The error of `error = Name`, declared with `visibility` beside the
    /// type, and its name: zero-sized, or an enum of what failed.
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

    /// The variants of the enum `error = Name` generates, in check order:
    /// `Length`, one per character constraint (`Chars`, `Forbid`, `Case`),
    /// `Parse`, then one per callback, named after it (`IsShort`), each
    /// present only where the configuration can fail that way.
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

    /// The variants of a named error have distinct names, which are those
    /// of the callbacks: else an error at the later one.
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

    /// `Username: value rejected by is_short`: the message of one callback,
    /// beside the other parts of a validation.
    fn callback_message(
        &self,
        callback: &Function,
    ) -> String {
        let verdict = zz::rejected_by([callback]);
        return self.messages.rejection(Failure::Value, &verdict);
    }

    /// The error of a validation with parts (ADR 0007, G4; ADR 0032, ADR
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

    /// The generated error when it is an enum of what failed.
    fn parts_error_name(&self) -> Option<Ident> {
        self.cfg.error.named()?;
        return self
            .cfg
            .reports_parts()
            .then(|| self.names.get(TextName::Error));
    }

    /// Whether anything calls `is_valid`: `try_make` and `Deserialize`
    /// unless the error reports the failing part, and the literal macro's
    /// debug check of a validated text.
    fn calls_is_valid(&self) -> bool {
        return self.parts_error_name().is_none()
            || (self.cfg.flags.has(TextFlag::LitMacro)
                && self.cfg.has_validation());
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
            Part::Callback(callback) => {
                let variant = callback_variant(callback);
                quote! { #name::#variant }
            }
        };
        return quote! { ::core::result::Result::Err(#error) };
    }

    /// Literal membership, with byte equality for a stable const check.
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

    /// `is_valid`'s body over `value`, a `&str`. In a constant use the
    /// byte loop `same` rather than depend on a `const` `str` comparison.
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

    /// The declarative conjuncts on `value`, a `&str` (length, then
    /// characters), which a `typekin` friend's published shape can imply.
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

    /// The names of the character scan and its cold report.
    fn character_fns(&self) -> (Ident, Ident) {
        return (
            self.names.get(TextName::CharacterScan),
            self.names.get(TextName::CharacterReport),
        );
    }

    /// The character scan and its cold report as code calls them: on the
    /// carrier.
    fn character_calls(&self) -> (TokenStream, TokenStream) {
        let items = self.items();
        let (scan, report) = self.character_fns();
        return (quote! { #items::#scan }, quote! { #items::#report });
    }

    /// The carrier as an expression path, before every private helper
    /// (`zmachinery::carrier::path_of`).
    fn items(&self) -> TokenStream {
        return self.carrier().path();
    }

    /// The carrier's `is_valid` of `value`, a `&str`.
    fn is_valid_call(
        &self,
        value: &TokenStream,
    ) -> TokenStream {
        let items = self.items();
        return quote! { #items::is_valid(#value) };
    }

    /// Whether a `String` text checks from a byte offset on
    /// (`check_from_fn`): where the whole validation is declarative
    /// constraints, an appending edit (`try_push`, `try_push_str`, `+`, and
    /// under `external` their overrides of the facet crate's defaults) checks only
    /// what it appends, as the bytes before it pass every character rule,
    /// and `check_fn` checks from `0`. Not where something else must see
    /// the whole value (a literal `domain`, `parsed`, a callback), nor
    /// where the field is visible, so the text before an edit may be
    /// invalid.
    fn checks_from(&self) -> bool {
        return self.owner.is_string()
            && !self.visible_value
            && matches!(self.cfg.validation, TextValidation::None)
            && self.cfg.constraints.parsed.is_none()
            && self.cfg.constraints.declares();
    }

    /// `try_make` of `__value`, the `String` after an append, whose first
    /// `base` bytes are known to pass: checked from `base` on, then built;
    /// `None` where `checks_from` does not hold.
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

    /// `Self(#owner)` as `Ok` where the carrier's `check(#text)` passes, else its
    /// error: the owner is built only after the validation, which reads
    /// `text`, a `&str` of the same text. Without validation, `Ok` alone.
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

    /// Where `checks_from` holds, the private check of `__value`, a `&str`
    /// whose first `__base` bytes pass the character constraints: the
    /// length, then the characters from `__base` on, as `const` as
    /// `try_make`, with `try_make`'s error on the whole value.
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

    /// Where there is validation, the private check of `__value`, a
    /// `&str`: `try_make`'s whole validation and error, as `const` as
    /// `try_make`. `try_make` and every ingress from a `&str` or a
    /// `String` run it before they build the owner.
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

    /// The conjuncts on `value`, a `&str`, that only a call decides:
    /// `parsed`, then each callback in the order written.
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

    /// The call of `callback` on `value`, a `&str`.
    fn callback_call(
        &self,
        callback: &Function,
        value: &TokenStream,
    ) -> TokenStream {
        let owner = self.ty.to_token_stream();
        return zz::call_callback(callback, Some(&owner), value);
    }

    /// Each callback on `text`, a `&str`, in the order written, as
    /// statements that return `fail(callback)` at the first rejection: for
    /// the ingress that names it (`try_make` with its error, Serde), which
    /// one condition cannot.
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

    /// Every check of `text`, a `&str`, in order (length, characters,
    /// `parsed`, callbacks), as statements that return `fail(part)` at the
    /// first rejection: for the ingress that reports which part failed
    /// (`try_make` with its error, Serde).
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

    /// `parsed(&self) -> T`: the value parsed again. Validation parsed it,
    /// so the `Err` arm is typekin's invariant, reached only by a `FromStr`
    /// that changes its answer.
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

    /// `try_make`'s body over `__value`, which the facet crate's
    /// `try_construct` shares: the check of its text, then the value.
    fn try_make_body(&self) -> TokenStream {
        let text = self.owner.as_str(&quote! { __value });
        let checked = self.checked(&text, &quote! { __value });
        return quote! { return #checked; };
    }

    /// The facet crate's `Typekin` and `Text` impls, also for generic callers
    /// where const reads stay inherent. A `String` text additionally
    /// implements `TextString` and `TextEdit`.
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
            // Where `try_make` checks from a byte offset, the appending
            // edits check from the old length, as the inline ones do: they
            // consume a valid `self` and measure that length themselves.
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

    /// `try_make`, `into_inner`, and as far as the owner has them
    /// `try_from_str` and `map`; on the carrier, `is_valid` where something
    /// calls it, the checks, and the character scan the validation calls.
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

    /// `raw`: the text, under this name on every text type. A `&'static str`
    /// text is `Copy` and gives its `&'static str`; the others lend `&str`,
    /// `const` where their `as_str` is.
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

    /// The literal proof checks a `&str`, independently of the owner.
    fn literal_facet(&self) -> bool {
        return self.cfg.facet.is_some()
            && self.cfg.konst_for(&[Konsts::Facet]);
    }

    /// A `const Text` impl also needs `const Typekin`: reading the owner
    /// alone does not suffice for `raw` and `try_construct`.
    fn facet_konst(&self) -> bool {
        return self.cfg.konst_for(&[Konsts::Facet])
            && self.access_konst()
            && self.owner.const_take(self.cfg.konst)
            && self.ingress_konst();
    }

    /// A literal's check constructs the private proof. `parsed` is never
    /// present.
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
                conjuncts.extend(
                    self.cfg
                        .validation
                        .callbacks()
                        .iter()
                        .map(|it| self.callback_call(it, &value)),
                );
                conjuncts
            }
        };
        return zz::Validation::calls(conjuncts).construct(
            zz::Check::Validate,
            zz::OnInvalid::None,
            quote! { #proof(__value) },
        );
    }

    /// The literal items in `TextKin` and the impls beside it. The same
    /// validated proof feeds either a stable carrier constructor or the
    /// nightly trait's `literal_proven`, via `From`. Only a borrowed owner
    /// can be built in a constant (ADR 0031).
    fn make_literal(&self) -> (TokenStream, TokenStream) {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return (TokenStream::new(), TokenStream::new());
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
        if self.literal_facet() {
            let konst =
                Konst::konst(construct && self.cfg.konst_for(&[Konsts::From]));
            let literal = quote! {
                type Proof = #proof;

                #[inline(always)]
                fn #check(
                    __value: &'static ::core::primitive::str,
                ) -> ::core::option::Option<Self::Proof> {
                    #checked
                }
            };
            let build = quote! {
                #konst impl ::core::convert::From<#proof> for #ty {
                    #[inline(always)]
                    fn from(__proof: #proof) -> Self {
                        #made
                    }
                }
            };
            return (literal, build);
        }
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
        let build = quote! {
            impl #ty {
                #handle
            }

            #items
        };
        return (TokenStream::new(), build);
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
        let allows = lint_allows(TEXT_LINTS);
        let proof = quote! {
            #[doc(hidden)]
            #allows
            #visibility struct #name(&'static ::core::primitive::str);
        };
        return Some((proof, name));
    }

    /// The literal macro, when generated: `tag!("draft")` checks the
    /// literal with the hidden check in a `const` and builds from its proof.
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
            self.literal_facet(),
        )));
    }

    /// Borrowed access only needs a const read of the owner, not a const
    /// destructor. Calling a user's validation is never necessary.
    fn access_konst(&self) -> bool {
        return self.owner.const_read(self.cfg.konst);
    }

    /// Without a facet every forward is inherent. Keep constant reads
    /// inherent whenever the owner's trait impl cannot be `const`.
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

    /// The text methods as inherent functions: on the field, rebuilt
    /// through `try_make`.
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

    /// `Add<&str>` (a `String` text), `AsRef<str>`, `AsRef<[u8]>`,
    /// `Borrow<str>`, and `Deref`.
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
                FnAttrs::of(self.validation_panics(), Output::Unmarked);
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

    /// `PartialEq` with `str` and `&str` (not mirrored: an impl on `str`
    /// would reach every comparison of a `str` in the consumer's crate).
    /// Same-type `PartialEq`, `Eq`, `PartialOrd`, and `Ord` are derived
    /// (`ekran`): every owner compares as its `str`.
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

    /// `From<#ty>` for the owner, then, without validation, the infallible
    /// `From` of the owner and, for an owner built from a `&str`,
    /// `From<&str>`.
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

    /// `FromStr` by `try_make`'s check of the `&str`, reporting its error,
    /// then the owner built from it: for an owner built from a `&str`, by
    /// the `from_str` flag.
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

    /// `TryFrom<&str>` and `TryFrom<String>` by `try_make`'s check of the
    /// text, with `FromStr`'s error, for an owner built from a `&str`: the
    /// owner is built (copied, or converted from the `String`) only once the
    /// text passes. Where `make_conversions` gives the same `From` (no
    /// validation), core's blanket `TryFrom` stands instead.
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

    /// A `const Default` impl also needs a constant empty value.
    fn default_konst(&self) -> Option<TokenStream> {
        return Konst::konst(
            self.owner.const_empty() && self.cfg.konst_for(&[Konsts::Default]),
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
            zz::Check::Validate,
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
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return ::core::fmt::Display::fmt(#as_str, __formatter);
                }
            }
        };
    }

    fn is_friendship_konst(&self) -> bool {
        return self.cfg.konst_for(&[Konsts::Friendship])
            && self.owner.const_take(self.cfg.konst)
            && self.ingress_konst()
            && (self.cfg.facet.is_none()
                || self.cfg.konst_for(&[Konsts::Facet]));
    }

    /// Whether a `typekin` friend's impl is `const`. The macro sees the
    /// source's name, not its owner, and no constant can copy a text into a
    /// `String`; only a `&'static str` target is sure of its source.
    fn is_typekin_konst(&self) -> bool {
        return self.is_friendship_konst()
            && self.owner == TextOwner::StaticStr;
    }

    /// The `TextMake` trait, its impls for the `Make` friends, `of`, and
    /// `try_of`.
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
        } = FnAttrs::of(self.validation_panics(), Output::Value);
        let implied = self.typekin_implied();
        let owners = self.typekin_owner_checks();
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

    /// The facet crate's friend protocol under the item's token (ADR 0038).
    fn facet(&self) -> Option<FacetProtocol> {
        return self.cfg.facet.clone().map(|facet| {
            return FacetProtocol {
                facet,
                token: self.names.get(TextName::Token),
            };
        });
    }

    /// For a text that borrows for `'static`, one `const _` item per
    /// `typekin` friend that fails, as `cargo check` evaluates it, when the
    /// source owns its text (`DOMAIN.owner()`): a borrow of it
    /// would not live for `'static`. Typekin cannot see the source's owner
    /// at expansion.
    fn typekin_owner_checks(&self) -> TokenStream {
        if self.owner.builds_from_str() {
            return TokenStream::new();
        }
        let facet = self.cfg.facet.as_ref();
        let kin = Facet::proof(facet, "TextKin");
        let mut checks = TokenStream::new();
        for friend in self.typekin_friends() {
            let source = self.friend_type(friend);
            let written = spelled(friend.ty.path());
            let mut arms = TokenStream::new();
            for owner in
                TextOwner::all().filter(|it| !it.converts_to(self.owner))
            {
                let tag = owner.tag(facet);
                let panic = zz::panic_with(&format!(
                    "{}: cannot borrow a `{}` source for `'static`: \
                    {written}",
                    self.ty.unraw(),
                    owner.name(),
                ));
                quote_into! { &mut arms => #tag => #panic, }
            }
            quote_into! { &mut checks =>
                const _: () = match <#source as #kin>::DOMAIN.owner() {
                    #arms
                    _ => {}
                };
            }
        }
        return checks;
    }

    /// The `typekin` friends, in declaration order: friend `n` reads the
    /// carrier's constant `IMPLIED_{n}`.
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
            false => anchor_path(path).to_token_stream(),
        };
    }

    /// `IMPLIED_{n}`, on the carrier: whether what `typekin` friend `n`
    /// publishes implies this validation's literal domain or declarative
    /// constraints and the source vouches for them. `parsed` and
    /// callbacks still run even when the whole shape is implied. `const _`
    /// items evaluate the implications during `cargo check`.
    fn typekin_implied(&self) -> TokenStream {
        if !self.cfg.has_validation() {
            return TokenStream::new();
        }
        let items = self.items();
        let mut consts = TokenStream::new();
        let mut checks = TokenStream::new();
        for (index, friend) in self.typekin_friends().enumerate() {
            let name = self.names.get(TextName::TypekinImplied(index));
            let value = self.typekin_implied_value(friend);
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

    /// Even when a visible field publishes every text, a friend must
    /// satisfy the declared checks on ingress, not that wider domain.
    fn typekin_implied_value(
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
            #within::implies(&<#source as #kin>::DOMAIN, &#target)
        };
    }

    /// The shape the type checks on ingress, or just the owner where a
    /// visible field lets callers store arbitrary text.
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

    /// Every text publishes its owner and guaranteed facts through
    /// `TextKin`. Only nightly literals need a const trait impl.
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
        let (literal, build) = self.make_literal();
        let konst = Konst::konst(!literal.is_empty());
        return quote! {
            #konst impl #kin for #ty {
                const DOMAIN: #domain<Self> = #value;

                #literal
            }

            #build
        };
    }

    /// The carrier (ADR 0026).
    fn carrier(&self) -> Carrier {
        return Carrier::new(
            self.names.get(TextName::Items),
            self.ty.clone(),
            syn::Generics::default(),
        );
    }

    /// `TextOwnerInto`: a `typekin` friend's value, of the source's owner,
    /// as this text's owner, implemented for every owner: moved for the
    /// same owner (`const` where the friends are), else converted. An owner
    /// that cannot become a `&'static str` gets an impl that panics, so the
    /// friend type-checks and its owner check (`typekin_owner_checks`)
    /// fails compilation before the panic can run.
    fn make_owner_into(&self) -> TokenStream {
        if self.typekin_friends().next().is_none() {
            return TokenStream::new();
        }
        let trait_name = self.names.get(TextName::OwnerTrait);
        let raw = &self.raw;
        let is_konst = self.is_typekin_konst();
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

    /// `impl TextMake for #friend`: `make_text` and `try_make_text`.
    fn make_friend_impl(
        &self,
        friend: &Friend,
        out: &mut TokenStream,
    ) {
        let ty = &self.ty;
        let error = &self.error;
        let konst = Konst::konst(match friend.typekin {
            Some(_) => self.is_typekin_konst(),
            None => self.is_friendship_konst(),
        });
        let friend_ty = self.friend_type(friend);
        let (value, implied) = self.friend_value(friend, &friend_ty);
        let make = self.make_friend_body(&value, implied.as_ref());
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.validation_panics(), Output::Unmarked);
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
        // The facet crate's `try_make` is `try_make` over the friend's owner;
        // a `typekin` friend's skips what its source implies. Its `make`
        // keeps the friend's own message.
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

    /// Whether validating a text and panicking on an invalid one can
    /// panic: there is validation to fail.
    fn validation_panics(&self) -> bool {
        return self.cfg.has_validation();
    }

    /// A friend's value of this text's owner, an expression of `self` (its
    /// conversion, or a `typekin` friend's `into_inner` through
    /// `TextOwnerInto`), and for a `typekin` friend whether its
    /// construction skips what its source's vouched domain implies, by the
    /// carrier's `IMPLIED_{n}`.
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
                    .typekin_friends()
                    .position(|it| it == friend)
                    .expect("a text friend without conversion is `typekin`");
                let name = self.names.get(TextName::TypekinImplied(index));
                let into = self.names.get(TextName::OwnerTrait);
                let value = quote! {
                    #into::into_owner(<#source>::into_inner(self))
                };
                let items = self.items();
                (value, Some(quote! { #items::#name }))
            }
        };
    }

    /// `make_text`: validation that panics on an invalid value. A
    /// `typekin` friend's `String` skips the part the source's published
    /// domain implies where `skips` holds, and still checks `parsed` and
    /// the callbacks.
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

    /// `try_make_text`: `try_make` over the friend's `String`, which it
    /// drops on a rejection. A `typekin` friend's skips the part its
    /// source implies where `skips` holds, and still checks `parsed` and
    /// the callbacks, reporting them as `try_make` does.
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

    /// `Serialize` as `str`; for an owner built from a `&str`,
    /// `Deserialize`, which validates the text it reads before it builds the
    /// owner (`deserialize_body`), and the check it runs (`serde_check_fn`).
    fn make_serde(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::Serde) {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let as_str = self.owner.as_str(&quote! { self.0 });
        // Under `external`, writing is the facet crate's; reading stays here, which
        // validates the text before it builds the owner.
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

    /// Where there is validation, the private check `Deserialize` runs on
    /// the `&str` it reads, before it builds the owner. A rejection by a
    /// callback or a literal domain is its message, then the text (ADR
    /// 0007); one by
    /// a declarative constraint or `parsed` is the error's `Display`: that
    /// part's message, then the length, the character, or the `FromStr`
    /// error (ADR 0032, ADR 0033).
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

    /// `Deserialize`'s body, for an owner built from a `&str`: a visitor
    /// of the text, as `String`'s (`deserialize_string`, which never
    /// borrows, so Serde's `rc` feature is not needed; the same `expecting`
    /// and the same bytes handling), that checks a borrowed `&str` before it
    /// copies it into the owner and a `String` before it converts it, so a
    /// rejected text allocates nothing of its own.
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

    /// The generated impls, in one `const _` scope.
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

    fn ekran(mut self) -> syn::Result<TokenStream> {
        self.check_typekin_targets()?;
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

        // Resolve the original field in the caller's own scope: `String`
        // and `Box` may be prelude names or explicit imports, and `Arc`
        // needs its import. Check it against the canonical hidden field,
        // which names no caller type.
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
