//! The error types of `error = Name`. `Name` is an enum that says why a value
//! could not be made. `{Type}ParseError` is the error of `parse()`.
//!
//! The error only stores the invalid number. The message is put together when
//! it is printed.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::ToTokens as _;
use syn::Visibility;
use syn::ext::IdentExt as _;

use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::maker::Maker;
use crate::zmachinery::lib::{
    ErrorArm,
    ErrorEnum,
    Failure,
    Konsts,
    callback_names,
    error_derive,
    unit_parse_error,
};
use crate::zmachinery::names::ItemName;
use crate::zmachinery::quote::quote;
use crate::zmachinery::values::Num;

impl Maker {
    /// The names of the error types, so that they can be used outside the
    /// hidden module.
    pub(crate) fn error_names(&self) -> Vec<ItemName> {
        let mut names = Vec::new();
        if self.ctx.error.is_some() {
            names.push(self.ctx.names.item(IntegralName::Error));
            if self.ctx.cfg.flags.has(IntegralFlag::FromStr) {
                names.push(self.ctx.names.item(IntegralName::ParseError));
            }
        }
        return names;
    }

    /// Declares the error types.
    pub(crate) fn ekran_errors(
        &self,
        visibility: &Visibility,
    ) -> TokenStream {
        let Some(error) = &self.ctx.error
        else {
            return TokenStream::new();
        };
        let enumeration = self.error_enum(error, visibility);
        let rejected_by = self.rejected_by(error);
        let parse = self.ctx.cfg.flags.has(IntegralFlag::FromStr).then(|| {
            return unit_parse_error(
                &self.ctx.names.get(IntegralName::ParseError),
                visibility,
                &self.target.ident,
                &self.ctx.messages,
                self.ctx.cfg.konst_for(&[Konsts::TryMake]),
            );
        });
        return quote! {
            #enumeration
            #rejected_by
            #parse
        };
    }

    /// The enum: `Invalid(5)` if the value was not valid, and `Arithmetic` if
    /// there was no result, such as after an overflow under `checked` (ADR
    /// 0007).
    fn error_enum(
        &self,
        error: &Ident,
        visibility: &Visibility,
    ) -> TokenStream {
        let el = &self.el;
        let mut arms = Vec::new();
        if self.ctx.cfg.validation.has_validation() {
            arms.push(ErrorArm {
                declaration: quote! { Invalid(#el), },
                pattern: quote! { Self::Invalid(_) },
                message: self.message(Failure::Value),
                display: quote! { Self::Invalid(__value) },
                context: Some(
                    quote! { ::core::write!(__formatter, "{}", __value) },
                ),
                head: self.failed_part(&quote! { *__value }),
            });
        }
        if self.ctx.cfg.wide.panic_at.fallible() {
            arms.push(ErrorArm {
                declaration: quote! { Arithmetic, },
                pattern: quote! { Self::Arithmetic },
                message: self.message(Failure::Arithmetic),
                display: quote! { Self::Arithmetic },
                context: None,
                head: None,
            });
        }
        return ErrorEnum {
            name: error,
            visibility,
            doc: &format!(
                " Why a [`{}`] could not be built.",
                self.target.ident.unraw()
            ),
            derive: Some(error_derive(matches!(self.el, Num::Int(_)))),
            konst: self.ctx.cfg.konst_for(&[Konsts::TryMake]),
            debug: None,
            deref: false,
            arms,
        }
        .tokens();
    }

    /// Whether the error can call your functions again, to find out which one
    /// rejected the value. It can't if a function uses a generic parameter of
    /// the type, because the error has none. It also doesn't for packed types.
    fn reruns_callbacks(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return cfg.verdict.is_none()
            && !(self.target.has_generics()
                && cfg.validation.callbacks.iter().any(|it| {
                    return self
                        .target
                        .uses_generic_names(it.path.to_token_stream());
                }));
    }

    /// `rejected_by()`: the name of your function that rejected the value. Only
    /// if the domain calls functions.
    fn rejected_by(
        &self,
        error: &Ident,
    ) -> TokenStream {
        let validation = &self.ctx.cfg.validation;
        if validation.callbacks.is_empty() || !self.reruns_callbacks() {
            return TokenStream::new();
        }
        let checks = validation.parts(&quote! { *__value });
        // The callbacks come last.
        let sets = checks.len() - validation.callbacks.len();
        let checks = checks.into_iter().enumerate().map(|(index, (it, _))| {
            let name = match index.checked_sub(sets) {
                None => quote! { ::core::option::Option::None },
                Some(index) => {
                    let name = callback_names([&validation.callbacks[index]]);
                    quote! { ::core::option::Option::Some(#name) }
                }
            };
            return quote! { if !(#it) { #name } else };
        });
        let arithmetic = self.ctx.cfg.wide.panic_at.fallible().then(|| {
            return quote! { Self::Arithmetic => ::core::option::Option::None, };
        });
        return quote! {
            impl #error {
                /// The name of the first function in the domain that
                /// rejects the value; `None` where another check does. The
                /// functions run again, so one that changes its answer can
                /// hide the failure.
                #[must_use]
                pub fn rejected_by(
                    &self
                ) -> ::core::option::Option<&'static ::core::primitive::str> {
                    return match self {
                        Self::Invalid(__value @ _) => {
                            #(#checks)* { ::core::option::Option::None }
                        }
                        #arithmetic
                    };
                }
            }
        };
    }

    /// The start of the message, which names the check that failed, such as
    /// `Phone: value rejected by is_known: `. For that it runs the checks
    /// again, one by one. If all of them pass this time, the message names them
    /// all. `None` if there is only one check, or if you set the message
    /// yourself.
    fn failed_part(
        &self,
        value: &TokenStream,
    ) -> Option<TokenStream> {
        let cfg = &self.ctx.cfg;
        let parts = cfg.validation.parts(value);
        if parts.len() < 2
            || cfg.wide.wording.message.is_some()
            || !self.reruns_callbacks()
        {
            return None;
        }
        let messages = &self.ctx.messages;
        let checks = parts.into_iter().map(|(check, verdict)| {
            let head = messages.rejection(Failure::Value, &verdict);
            let head = format!("{head}: ");
            return quote! { if !(#check) { #head } else };
        });
        let whole = messages.head(Failure::Value);
        return Some(quote! { #(#checks)* { #whole } });
    }
}
