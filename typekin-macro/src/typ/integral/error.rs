//! The error types of `error = Name`: the enum of fallible results, whose
//! payload is never wider than the raw type, and `{Type}ParseError`,
//! `FromStr`'s zero-sized error. Their messages are the type's failure
//! literals; only `Display` formats, appending the rejected value.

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
    /// The error types `ekran_errors` declares, which `hide_in` re-exports.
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

    /// The error types of `error = Name`, declared with `visibility` beside
    /// the type: in its lint scope callers could not name them.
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

    /// The enum: `Invalid(Raw)` where there is validation, `Arithmetic`
    /// under `checked` (ADR 0019); `message()` is const like
    /// `try_make`.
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
            derive: Some(error_derive(matches!(self.num, Num::Int(_)))),
            konst: self.ctx.cfg.konst_for(&[Konsts::TryMake]),
            debug: None,
            deref: false,
            arms,
        }
        .tokens();
    }

    /// Whether the error can run the functions of the domain again: not
    /// packed's own, nor one that names a parameter of a generic type,
    /// which the error does not have.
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

    /// `rejected_by`: the name of the function that rejected the value, for
    /// code that tells failures apart; found as `failed_part` finds it.
    fn rejected_by(
        &self,
        error: &Ident,
    ) -> TokenStream {
        let validation = &self.ctx.cfg.validation;
        if validation.callbacks.is_empty() || !self.reruns_callbacks() {
            return TokenStream::new();
        }
        let sets = validation.parts(&quote! { *__value }).len()
            - validation.callbacks.len();
        let checks = validation.parts(&quote! { *__value });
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

    /// The message head of the first check that rejects `value`, a rejected
    /// raw value: `Phone: value rejected by is_known: `. Validation joins
    /// its checks into one condition, which cannot tell; only `Display`
    /// asks, and runs them again. The whole verdict where all pass now, as
    /// a function may change its answer. `None` where one check, or
    /// `message = ".."`, leaves nothing to tell apart, or where the error
    /// cannot run them (`reruns_callbacks`).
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
