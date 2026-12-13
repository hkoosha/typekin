use std::convert::Infallible;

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

use crate::integral::maker::is_private;
use crate::text::cfg::{
    Cfg,
    TextFlag,
    TextName,
    TextValidation,
};
use crate::text::constraints::{
    CharRule,
    Constraints,
    Rejection,
};
use crate::text::methods::{
    TextGroup,
    TextSite,
};
use crate::text::owner::TextOwner;
use crate::zmachinery::rt::base::BaseParts;
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    RuntimeProtocol,
};
use crate::zmachinery::zz_hide::{
    Envelope,
    Imports,
    callback,
};
use crate::zmachinery::zz_lib as zz;
use crate::zmachinery::zz_lib::{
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
    reject_generics,
    repr_transparent,
};
use crate::zmachinery::zz_lit::LitMacro;
use crate::zmachinery::zz_names::{
    ItemName,
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_quote::{
    Emission,
    quote,
};
use crate::zmachinery::zz_runner::{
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

/// `const fn same(lhs: &str, rhs: &str) -> bool`: `str`'s `==`, which is
/// not `const` on stable, as a byte loop.
fn same_fn() -> TokenStream {
    return quote! {
        const fn same(__lhs: &::core::primitive::str, __rhs: &::core::primitive::str) -> ::core::primitive::bool {
            let (__lhs, __rhs) = (__lhs.as_bytes(), __rhs.as_bytes());
            if __lhs.len() != __rhs.len() {
                return false;
            }
            let mut __index = 0;
            while __index < __lhs.len() {
                if __lhs[__index] != __rhs[__index] {
                    return false;
                }
                __index += 1;
            }
            return true;
        }
    };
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
                    length: ::core::primitive::usize,
                }
            },
            Payload::Character => quote! {
                {
                    /// The first character rejected.
                    character: ::core::primitive::char,
                    /// Its byte offset in the text.
                    offset: ::core::primitive::usize,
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
            "a `domain`, `len`, `chars`, `forbid`, `case`, `parsed`, or a \
            `valid` callback",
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
            visible_value,
        });
    }

    /// What the owner cannot have (ADR 0031): an explicit `from_str` is
    /// an error at the flag; by default `from_str` is off where the owner cannot be built
    /// from a `&str`. `parsed` is never `const`, so beside a `const`
    /// `try_make` (a `&'static str` text by `konst_try_make`) it is an
    /// error at its type.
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
            && owner.ingress_konsts()[0] == Konsts::TryMake
            && cfg.konst_for(owner.ingress_konsts())
            && !cfg.read_skips()
        {
            return parsed.ty.fail(format!(
                "`parsed` calls `FromStr`, which is not const, and a `{}` \
                text's `try_make` is const under `konst = stable`; write \
                `konst = read`",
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

    /// `ingress_konst` of a function that validates: under `konst = read`
    /// not beside code the user wrote (ADR 0010).
    fn validating_konst(&self) -> bool {
        return self.ingress_konst() && !self.cfg.read_skips();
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
        let callbacks = self.cfg.validation.callbacks();
        let verdict = zz::rejected_by(callbacks.iter().map(|it| &it.path));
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
            message_doc: quote! {
                /// What failed, naming the type and the part of its
                /// validation that rejected the text.
            },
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
            if values.is_empty() {
                // `domain = {}` admits no value.
                return quote! { false };
            }
            let stable = self.konst(&[Konsts::TryMake]) && self.ingress_konst();
            let same = stable.then(same_fn);
            let members = values.iter().map(|value| {
                return match stable {
                    true => quote! { same(__value, #value) },
                    false => quote! { __value == #value },
                };
            });
            return quote! {
                #same
                #(#members)||*
            };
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
        let scan = self.names.get(TextName::CharacterScan);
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

    /// Whether a `String` text checks from a byte offset on
    /// (`check_from_fn`): where the whole validation is declarative
    /// constraints, an appending edit (`try_push`, `try_push_str`, `+`, and
    /// under `rt` the runtime's `try_construct_appended`) checks only what
    /// it appends, as the bytes before it pass every character rule, and
    /// `check_fn` checks from `0`. Not where something else must see the
    /// whole value (a literal `domain`, `parsed`, a callback), nor where
    /// the field is visible, so the text before an edit may be invalid.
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
        let name = self.names.get(TextName::CheckFrom);
        let text = self.owner.as_str(&quote! { __value });
        return Some(quote! {
            match Self::#name(#text, #base) {
                ::core::result::Result::Ok(()) => ::core::result::Result::Ok(Self(__value)),
                ::core::result::Result::Err(__error @ _) => ::core::result::Result::Err(__error),
            }
        });
    }

    /// `Self(#owner)` as `Ok` where `Self::#check(#text)` passes, else its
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
        let check = self.names.get(TextName::Check);
        return quote! {
            match Self::#check(#text) {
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
        let konst = Konst::konst(self.validating_konst());
        let text = quote! { __value };
        let base = quote! { __base };
        let (scan, report) = self.character_fns();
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
            /// The text, whose bytes before the base pass the character
            /// constraints, checked as `try_make` checks: the length, then
            /// the characters from the base on.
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
        let konst = Konst::konst(self.validating_konst());
        let text = quote! { __value };
        let body = if self.checks_from() {
            let from = self.names.get(TextName::CheckFrom);
            quote! { return Self::#from(__value, 0); }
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
                    let is_valid = quote! { Self::is_valid(__value) };
                    zz::Validation::calls(vec![is_valid]).construct(
                        zz::Check::Validate,
                        zz::OnInvalid::Err(error.clone()),
                        quote! { () },
                    )
                }
            }
        };
        return quote! {
            /// The text checked as `try_make` checks it.
            #[inline]
            #konst fn #name(
                __value: &::core::primitive::str,
            ) -> ::core::result::Result<(), #error> {
                #body
            }
        };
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
            .map(|it| {
                let path = callback(&it.path);
                return match it.reason {
                    None => {
                        let fail = fail(None);
                        quote! {
                            if !#path(#text) {
                                return #fail;
                            }
                        }
                    }
                    Some(_) => {
                        let fail = fail(Some(quote! { __reason }));
                        quote! {
                            if let ::core::result::Result::Err(__reason @ _) = #path(#text) {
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
        let (scan, report) = self.character_fns();
        let constraints = self.cfg.constraints.rejections(
            (&scan, &report),
            text,
            &quote! { 0 },
            |it| fail(Part::Constraint(it)),
        );
        let callbacks =
            self.reason_checks(text, |reason| fail(Part::Callback(reason)));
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

    /// `try_make`'s body over `__value`, which the runtime's
    /// `try_construct` shares: the check of its text, then the value.
    fn try_make_body(&self) -> TokenStream {
        let text = self.owner.as_str(&quote! { __value });
        let checked = self.checked(&text, &quote! { __value });
        return quote! { return #checked; };
    }

    /// Under `rt`, the runtime's traits: `Typekin`, whose `try_construct` is
    /// `try_make`'s body, and `Text`, with the field as `as_str`; a
    /// `String` text also `TextString`, with the field as `as_string`, and
    /// `TextEdit`.
    fn make_rt(&self) -> TokenStream {
        let Some(rt) = self.cfg.rt.as_ref()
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
                    let __value = __it;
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
            // Where `try_make` checks from a byte offset, an append checks
            // from the old length, as the inline edits do.
            let appended =
                self.appended_call(&quote! { __appended_from }).map(|call| {
                    return quote! {
                        #[inline(always)]
                        fn try_construct_appended(
                            __value: #ty_string,
                            __appended_from: ::core::primitive::usize,
                        ) -> ::core::result::Result<Self, Self::Error> {
                            return #call;
                        }
                    };
                });
            return quote! {
                impl #edit for #ty {
                    #appended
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

    /// `is_valid` where something calls it, `try_make`, `into_inner`, the
    /// character scan the validation calls, and as far as the owner has
    /// them `try_from_str` and `map`.
    fn make_core(&self) -> TokenStream {
        let ty = &self.ty;
        let raw = &self.raw;
        let ty_string = &self.ty_string;
        let konst = Konst::konst(self.ingress_konst());
        let validating = Konst::konst(self.validating_konst());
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
                #validating fn is_valid(__value: &::core::primitive::str) -> ::core::primitive::bool {
                    #validation
                }
            };
        });

        let raw_fn = self.raw_fn();
        return quote! {
            impl #ty {
                #scan

                #(#checks)*

                #is_valid

                #[inline(always)]
                pub #validating fn try_make(
                    __value: #raw,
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
            let konst = Konst::konst(self.ingress_konst());
            return quote! {
                /// The text.
                #[must_use]
                #[inline(always)]
                pub #konst fn #name(self) -> &'static ::core::primitive::str {
                    return self.0;
                }
            };
        }
        let konst = Konst::konst(self.konst(&[
            Konsts::TextAccess,
            Konsts::Text,
        ]));
        let text = self.owner.as_str(&quote! { self.0 });
        return quote! {
            /// The text.
            #[must_use]
            #[inline(always)]
            pub #konst fn #name(&self) -> &::core::primitive::str {
                return #text;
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
    /// `try_make`, and the macro yields a constant (ADR 0031).
    fn make_literal(&self) -> TokenStream {
        if !self.cfg.flags.has(TextFlag::LitMacro) {
            return TokenStream::new();
        }
        let check = self.names.get(TextName::LiteralCheck);
        let proven = self.names.get(TextName::LiteralProven);
        let proof = self.names.get(TextName::LiteralProof);
        let value = quote! { __value };
        let (same, conjuncts) = match &self.cfg.validation {
            TextValidation::Values(values) => {
                let member = values
                    .iter()
                    .map(|it| quote! { same(__value, #it) })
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
            quote! { #proof(__value) },
        );
        let violated = "typekin literal proof violated";
        let assertion = self
            .cfg
            .has_validation()
            .then(|| quote! { Self::is_valid(__proof.0) });
        let built = TextOwner::StaticStr
            .converted_to(self.owner, self.cfg.std, &quote! { __proof.0 })
            .expect("a `&'static str` converts to every owner");
        let made = zz::Validation::calls(assertion.into_iter().collect())
            .construct(
                zz::Check::DebugOnly(violated),
                zz::OnInvalid::Panic(violated.to_string()),
                quote! { Self(#built) },
            );
        let konst = Konst::konst(
            !self.owner.builds_from_str() && self.validating_konst(),
        );
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        let ty = &self.ty;

        return quote! {
            impl #ty {
                /// The literal macro's check: the text's proof when
                /// validation admits it.
                #[doc(hidden)]
                #must_use
                #[inline(always)]
                pub const fn #check(
                    __value: &'static ::core::primitive::str,
                ) -> ::core::option::Option<#proof> {
                    #same
                    #checked
                }

                /// The literal macro's value, built from a proof without
                /// validation; debug builds still check it.
                #[doc(hidden)]
                #must_use
                #[inline(always)]
                pub #konst fn #proven(__proof: #proof) -> Self {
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
            #visibility struct #name(&'static ::core::primitive::str);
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
            &self.cfg.lit,
            &self.messages,
        )?;
        return Ok(Some(lit.building_with(
            self.names.get(TextName::LiteralCheck),
            self.names.get(TextName::LiteralProven),
        )));
    }

    /// `impl #ty { forwards }`, the methods the owner has (`TextGroup`);
    /// under `rt`, nothing: the runtime's `Text`, `TextString`, and
    /// `TextEdit` provide them.
    fn make_forwards(&self) -> TokenStream {
        if self.cfg.rt.as_ref().is_some() {
            return TokenStream::new();
        }
        let ty = &self.ty;
        let site = self.inline_site();
        let forwards = site
            .methods()
            .into_iter()
            .filter(|it| self.owner.has(it.group))
            .map(|it| {
                let name = match it.form {
                    Form::Regular => self.names.get(TextName::from(it.name)),
                    form => self.names.get(TextName::from((form, it.name))),
                };
                return (it.render)(&name);
            })
            .collect::<TokenStream>();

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
            konst: Konst::konst(self.konst(&[Konsts::Text])),
            access_konst: Konst::konst(self.konst(&[
                Konsts::TextAccess,
                Konsts::Text,
            ])),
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

    /// `PartialEq`, `Eq`, `PartialOrd` and `Ord`, by `as_str`, and
    /// `PartialEq` with `str` and `&str` (not mirrored: an impl on `str`
    /// would reach every comparison of a `str` in the consumer's crate).
    fn make_comparison(&self) -> TokenStream {
        let ty = &self.ty;
        let (this, that) = (
            self.owner.as_str(&quote! { self.0 }),
            self.owner.as_str(&quote! { __that.0 }),
        );

        return quote! {
            impl ::core::cmp::PartialEq for #ty {
                #[inline(always)]
                fn eq(
                    &self,
                    __that: &Self,
                ) -> ::core::primitive::bool {
                    return #this == #that;
                }
            }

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

            impl ::core::cmp::Eq for #ty {}

            impl ::core::cmp::PartialOrd for #ty {
                #[inline(always)]
                fn partial_cmp(
                    &self,
                    __that: &Self,
                ) -> ::core::option::Option<::core::cmp::Ordering> {
                    return ::core::option::Option::Some(self.cmp(__that));
                }
            }

            impl ::core::cmp::Ord for #ty {
                #[inline(always)]
                fn cmp(
                    &self,
                    __that: &Self,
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
                fn from(__value: #ty) -> Self {
                    return __value.into_inner();
                }
            }
        };
        if self.cfg.has_validation() {
            return into_raw;
        }
        let konst = Konst::konst(self.konst(&[
            Konsts::From,
            Konsts::Text,
        ]));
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
        return self.konst(&[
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
        let (declaration, make, try_make, made, tried) = match self.runtime() {
            Some(runtime) => {
                let make = runtime.path("Make", ty);
                let try_make = runtime.path("TryMake", ty);
                let made = quote! { <__T as #make>::make(__value) };
                let tried = quote! { <__T as #try_make>::try_make(__value) };
                (runtime.declaration(), make, try_make, made, tried)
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

            #(#impls)*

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

    /// The friend protocol under `with = rt`: the runtime's traits under
    /// the item's token (ADR 0038).
    fn runtime(&self) -> Option<RuntimeProtocol> {
        return self.cfg.rt.clone().map(|rt| {
            return RuntimeProtocol {
                rt,
                token: self.names.get(TextName::Token),
            };
        });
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
                let written = spelled(&source);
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
    /// constraint nothing is. `const _` items evaluate them during `cargo
    /// check`.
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
                    const #name: ::core::primitive::bool = #value;
                };
                let check =
                    quote! { const _: ::core::primitive::bool = #ty::#name; };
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
        let source_values = self.names.get(TextName::SourceValues);
        let same = same_fn();
        return match &self.cfg.validation {
            TextValidation::Values(targets) => quote! {
                {
                    #same
                    match <#source>::#source_values {
                        ::core::option::Option::None => false,
                        ::core::option::Option::Some(__values @ _) => {
                            let mut __index = 0;
                            let mut __every = true;
                            while __index < __values.len() {
                                let __value = __values[__index];
                                if !(#(same(__value, #targets))||*) {
                                    __every = false;
                                }
                                __index += 1;
                            }
                            __every
                        }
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
    }

    /// Whether `source`'s values satisfy the declarative constraints: its
    /// published length range and characters lie in theirs, or every
    /// literal of its published domain passes them (ADR 0032).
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
            self.declared_conditions(&quote! { __values[__index] }),
        );
        return quote! {
            (#shape) || match <#source>::#source_values {
                ::core::option::Option::None => false,
                ::core::option::Option::Some(__values @ _) => {
                    let mut __index = 0;
                    let mut __every = true;
                    while __index < __values.len() {
                        if !(#declared) {
                            __every = false;
                        }
                        __index += 1;
                    }
                    __every
                }
            }
        };
    }

    /// What every text type publishes for `typekin` friends of other text
    /// types: its literal domain (`None` without one or with callbacks),
    /// the byte-length bounds and the characters its declarative
    /// constraints allow (every length and character without them), and its
    /// owner. A visible field publishes no literal domain, every length,
    /// and every character: code outside the type can store any text in it.
    /// Friends take its value with `into_inner`.
    fn make_typekin_source(&self) -> TokenStream {
        let ty = &self.ty;
        let source_values = self.names.get(TextName::SourceValues);
        let source_length = self.names.get(TextName::SourceLength);
        let source_chars = self.names.get(TextName::SourceChars);
        let source_owner = self.names.get(TextName::SourceOwner);
        let constraints = match self.visible_value {
            true => &Constraints::default(),
            false => &self.cfg.constraints,
        };
        let values = match &self.cfg.validation {
            TextValidation::Values(values) if !self.visible_value => {
                quote! { ::core::option::Option::Some(&[#(#values),*]) }
            }
            _ => quote! { ::core::option::Option::None },
        };
        let length = constraints.published_length();
        let chars = constraints.published_chars();
        let owner = self.owner as u8;

        let owners = TextOwner::all()
            .map(|it| format!("`{}` `{}`", it as u8, it.name()))
            .collect::<Vec<_>>()
            .join(", ");
        let owner_doc =
            format!(" This type's owner, for `typekin` friends: {owners}.");
        return quote! {
            impl #ty {
                /// The literals this type admits, for `typekin` friends of
                /// other text types; `None` without a literal `domain` or
                /// with a visible field.
                pub const #source_values: ::core::option::Option<&'static [&'static ::core::primitive::str]> = #values;
                /// The least and greatest byte length of this type's
                /// texts, for `typekin` friends; every length without
                /// `len` or with a visible field.
                pub const #source_length: (::core::primitive::u64, ::core::primitive::u64) = #length;
                /// The characters this type's texts hold, as sorted
                /// inclusive ranges of code points, for `typekin` friends;
                /// every character without character constraints or with a
                /// visible field.
                pub const #source_chars: &'static [(::core::primitive::u32, ::core::primitive::u32)] = #chars;
                #[doc = #owner_doc]
                pub const #source_owner: ::core::primitive::u8 = #owner;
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
        let friend_ty = self.friend_type(friend);
        let (value, implied) = self.friend_value(friend);
        let make = self.make_friend_body(&value, implied.as_ref());
        let try_make = self.try_make_friend_body(&value, implied.as_ref());
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.validation_panics(), Output::Unmarked);
        let Some(runtime) = self.runtime()
        else {
            let seal = self.names.get(TextName::MakeTrait);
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
        };
        // The runtime's `try_make` is `try_make` over the friend's owner;
        // a `typekin` friend's skips what its source implies. Its `make`
        // keeps the friend's own message.
        let raw = &self.raw;
        let (seal, try_make_trait, make_trait) = (
            runtime.path("Seal", ty),
            runtime.path("TryMake", ty),
            runtime.path("Make", ty),
        );
        let try_make = implied.is_some().then(|| {
            return quote! {
                #[inline(always)]
                fn try_make(
                    self,
                ) -> ::core::result::Result<#ty, #error> {
                    #try_make
                }
            };
        });
        return quote! {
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
        };
    }

    /// Whether validating a text and panicking on an invalid one can
    /// panic: there is validation to fail.
    fn validation_panics(&self) -> bool {
        return self.cfg.has_validation();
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
        let made =
            zz::unwrap_or_panic(quote! { #ty::try_make(__value) }, &message);
        let implied = implied.map(|name| {
            let rest =
                self.rest_conditions(&self.owner.as_str(&quote! { __value }));
            let made = zz::Validation::calls(rest).construct(
                zz::Check::Validate,
                zz::OnInvalid::Panic(message.clone()),
                quote! { #ty(__value) },
            );
            return quote! {
                if #ty::#name {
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
                    let callbacks = self.reason_checks(&text, |reason| {
                        return Self::part_error(
                            &error,
                            Part::Callback(reason),
                        );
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
                if #ty::#name {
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
        // Under `rt`, writing is the runtime's; reading stays here, which
        // validates the text before it builds the owner.
        let serialized = match self.cfg.rt.as_ref() {
            Some(rt) => {
                let serde = rt.item("serde");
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
    /// `valid` callback or a literal domain is the type's `Value` message,
    /// the text, and a callback's reason, in that order (ADR 0007); one by
    /// a declarative constraint or `parsed` is the error's `Display`: that
    /// part's message, then the length, the character, or the `FromStr`
    /// error (ADR 0032, ADR 0033).
    fn serde_check_fn(&self) -> Option<TokenStream> {
        if !self.cfg.has_validation() {
            return None;
        }
        let (ty, name) = (&self.ty, self.names.get(TextName::CheckSerde));
        let custom = quote! { <__E as ::serde::de::Error>::custom };
        let text = quote! { __value };
        let body = match self.cfg.reports_parts() {
            true => {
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
                            #custom(::core::format_args!("{}{}", #head, __value))
                        },
                        Part::Callback(Some(reason)) => quote! {
                            #custom(::core::format_args!(
                                "{}{}: {}",
                                #head,
                                __value,
                                #reason,
                            ))
                        },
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
                let is_valid = quote! { Self::is_valid(__value) };
                zz::Validation::calls(vec![is_valid]).construct(
                    zz::Check::Validate,
                    zz::OnInvalid::Err(quote! {
                        #custom(::core::format_args!("{}{}", #head, __value))
                    }),
                    quote! { () },
                )
            }
        };
        return Some(quote! {
            impl #ty {
                /// The text checked as `Deserialize` reports it.
                #[inline(always)]
                fn #name<__E>(
                    __value: &::core::primitive::str,
                ) -> ::core::result::Result<(), __E>
                where
                    __E: ::serde::de::Error,
                {
                    #body
                }
            }
        });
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
            let name = self.names.get(TextName::CheckSerde);
            return quote! {
                if let ::core::result::Result::Err(__error @ _) = #ty::#name::<__E>(#text) {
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

    /// Only the impls that mention the parsed type, runtime, or a friend
    /// need their names. Keep the others outside that import's scope.
    fn scopes(
        &self,
        envelope: &Envelope,
        parsed: Imports,
        isolate: bool,
    ) -> syn::Result<TokenStream> {
        let plain = Imports::None;
        let rt = self.cfg.rt.as_ref().map_or(plain, |rt| rt.imports());
        let serde = match self.owner.builds_from_str() {
            true => rt.max(parsed),
            false => rt,
        };
        let friends = self.cfg.friends.iter().fold(rt, |imports, friend| {
            let imports = imports.max(Imports::friend(friend));
            // Only a `typekin` friend repeats the `parsed` check inline.
            return match friend.typekin.is_some() {
                true => imports.max(parsed),
                false => imports,
            };
        });
        let parts: [(Imports, TextPart); 18] = [
            (parsed, Self::make_core),
            (plain, Self::make_literal),
            (plain, Self::make_forwards),
            (rt, Self::make_rt),
            (plain, Self::make_str_access),
            (plain, Self::make_debug),
            (plain, Self::make_hash),
            (plain, Self::make_comparison),
            (plain, Self::make_conversions),
            (plain, Self::make_from_str),
            (plain, Self::make_try_from),
            (plain, Self::make_default),
            (parsed, Self::make_default_or_panic),
            (plain, Self::make_display),
            (parsed, Self::make_parsed),
            (friends, Self::make_friendship),
            (plain, Self::make_typekin_source),
            (serde, Self::make_serde),
        ];
        // The parts beside the glob import keep their bindings reserved.
        let write = |imported: bool| {
            return parts
                .iter()
                .filter(|(imports, _)| {
                    return (isolate && *imports == Imports::Block) == imported;
                })
                .map(|(_, make)| make(self))
                .collect::<TokenStream>();
        };
        let imported = {
            let _reserve = Emission::reserve();
            write(true)
        };
        let mut scope = envelope.scope(TEXT_LINTS, || Ok(write(false)))?;
        if !imported.is_empty() {
            let Ok(imported) =
                Imports::Block.scope::<Infallible>(TEXT_LINTS, || Ok(imported));
            scope.extend(imported);
        }
        return Ok(scope);
    }

    fn ekran(mut self) -> syn::Result<TokenStream> {
        self.check_typekin_targets()?;
        let mut envelope = Envelope::new(&self.cfg, &self.item, &self.item.vis);
        envelope.prepare(&mut self.item, self.cfg.tree.as_ref())?;
        let lit = self.lit_macro(envelope.declared())?;
        let lit_definition =
            lit.as_ref().map(|lit| envelope.lit_definition(lit));
        // The named error declares its foreign payloads beside the text.
        // Without it, a reason is inferred and `parsed` occurs only in impls.
        let parsed = self
            .cfg
            .constraints
            .parsed
            .as_ref()
            .map_or(Imports::None, |it| Imports::ty(&it.ty));
        let module = self.cfg.error.named().is_some()
            && (parsed != Imports::None
                || self
                    .cfg
                    .validation
                    .reason()
                    .is_some_and(|ty| Imports::ty(ty) != Imports::None));
        if module {
            envelope.imports(Imports::Module);
        }
        let isolate = envelope.is_hidden() && !module;

        let _emission = envelope.emission();
        let lit_guard = lit
            .as_ref()
            .map(|lit| lit.guard(TokenStream::new(), &self.ty, None::<Ident>));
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
        let scope = self.scopes(&envelope, parsed, isolate)?;

        // Resolve the original field in the caller's own scope: `String`
        // and `Box` may be prelude names or explicit imports, and `Arc`
        // needs its import. Check it against the canonical hidden field
        // without bringing the caller's whole namespace into the module.
        let owner_check = isolate.then(|| {
            let field = self.item.fields.iter_mut().next().expect("text field");
            let written =
                std::mem::replace(&mut field.ty, syn::Type::Verbatim(self.raw));
            let ty = &self.ty;
            return quote! { const _: fn(#ty) -> #written = #ty::into_inner; };
        });
        let mut tokens = envelope.finish(
            quote! { #repr #derive_clone },
            self.item,
            quote! {
                #error
                #proof
                #lit_definition
                #lit_guard
                #scope
            },
        );
        tokens.extend(owner_check);
        return Ok(tokens);
    }
}
