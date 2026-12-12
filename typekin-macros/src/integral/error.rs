//! The error types of `error = Name`: the enum of fallible results, whose
//! payload is never wider than the raw type, and `{Type}ParseError`,
//! `FromStr`'s zero-sized error. Their messages are the type's failure
//! literals; only `Display` formats, appending the rejected value.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::quote;
use syn::Visibility;
use syn::ext::IdentExt as _;

use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::Maker;
use crate::zmachinery::zz_lib::{
    ErrorArm,
    ErrorEnum,
    Failure,
    Konst,
    Konsts,
    error_derive,
    unit_parse_error,
};
use crate::zmachinery::zz_names::ItemName;
use crate::zmachinery::zz_values::Num;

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
        if self.ctx.cfg.version.is_some() {
            names.push(self.ctx.names.item(IntegralName::Unsupported));
        }
        return names;
    }

    /// The error types of `error = Name`, and a version's error, declared
    /// with `visibility` beside the wrapper: in its lint scope callers
    /// could not name them.
    pub(crate) fn ekran_errors(
        &self,
        visibility: &Visibility,
    ) -> TokenStream {
        let unsupported = self.unsupported_error(visibility);
        let Some(error) = &self.ctx.error
        else {
            return unsupported;
        };
        let enumeration = self.error_enum(error, visibility);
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
            #parse
            #unsupported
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
                declaration: quote! {
                    /// Validation rejected the raw value.
                    Invalid(#el),
                },
                pattern: quote! { Self::Invalid(_) },
                message: self.message(Failure::Value),
                display: quote! { Self::Invalid(__value) },
                context: Some(
                    quote! { ::core::write!(__formatter, "{}", __value) },
                ),
            });
        }
        if self.ctx.cfg.wide.panic_at.fallible() {
            arms.push(ErrorArm {
                declaration: quote! {
                    /// The operation has no result: overflow or division by
                    /// zero.
                    Arithmetic,
                },
                pattern: quote! { Self::Arithmetic },
                message: self.message(Failure::Arithmetic),
                display: quote! { Self::Arithmetic },
                context: None,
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
            message_doc: quote! {
                /// What failed, naming the type and its validation.
            },
            debug: None,
            deref: false,
            arms,
        }
        .tokens();
    }

    /// A version's error (ADR 0017): the version `require_supported`
    /// found outside `supported`, as its raw value. Its `message()` is
    /// const like `require_supported`, and `Display` appends the version.
    fn unsupported_error(
        &self,
        visibility: &Visibility,
    ) -> TokenStream {
        if self.ctx.cfg.version.is_none() {
            return TokenStream::new();
        }
        let name = self.ctx.names.get(IntegralName::Unsupported);
        let el = &self.el;
        let derive = error_derive(true);
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        let doc = format!(
            " A [`{}`] this build does not read: the version found.",
            self.target.ident.unraw()
        );
        let message = self.message(Failure::Version);
        let head = self.ctx.messages.head(Failure::Version);
        return quote! {
            #[doc = #doc]
            #derive
            #visibility struct #name(pub #el);

            impl #name {
                /// What failed, naming the type and the versions it reads.
                #[must_use]
                #[inline(always)]
                pub #konst fn message(&self) -> &'static ::core::primitive::str {
                    return #message;
                }
            }

            impl ::core::fmt::Display for #name {
                #[inline(always)]
                fn fmt(
                    &self,
                    __formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    __formatter.write_str(#head)?;
                    return ::core::write!(__formatter, "{}", self.0);
                }
            }

            impl ::core::error::Error for #name {}
        };
    }
}
