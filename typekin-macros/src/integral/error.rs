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

use crate::integral::cfg::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::Maker;
use crate::zz_lib::{
    Failure,
    Konst,
    Konsts,
    derive_attr,
    unit_error,
};
use crate::zz_values::Num;

impl Maker {
    /// The error types `ekran_errors` declares, which `hide_in` re-exports.
    pub(crate) fn error_names(&self) -> Vec<Ident> {
        let mut names = Vec::new();
        if let Some(error) = &self.ctx.error {
            names.push(error.clone());
            if self.ctx.cfg.flags.has(IntegralFlag::FromStr) {
                names.push(self.ctx.names.get(IntegralName::ParseError));
            }
        }
        if self.ctx.cfg.version.is_some() {
            names.push(self.ctx.names.get(IntegralName::Unsupported));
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
            let name = self.ctx.names.get(IntegralName::ParseError);
            let doc = format!(
                " Why text did not parse as a [`{}`].",
                self.target.ident.unraw(),
            );
            return unit_error(
                &name,
                visibility,
                &doc,
                &self.message(Failure::Parse),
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
    /// below `panic_at = anything` (D2e); `message()` is const like
    /// `try_make`.
    fn error_enum(
        &self,
        error: &Ident,
        visibility: &Visibility,
    ) -> TokenStream {
        let el = &self.el;
        let derive = derive_attr(match self.num {
            Num::Int(_) => quote! {
                ::core::clone::Clone,
                ::core::marker::Copy,
                ::core::fmt::Debug,
                ::core::cmp::PartialEq,
                ::core::cmp::Eq
            },
            Num::Float(_) => quote! {
                ::core::clone::Clone,
                ::core::marker::Copy,
                ::core::fmt::Debug,
                ::core::cmp::PartialEq
            },
        });
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::TryMake]));
        let doc = format!(
            " Why a [`{}`] could not be built.",
            self.target.ident.unraw()
        );
        let mut variants = TokenStream::new();
        let mut messages = TokenStream::new();
        let mut displays = TokenStream::new();
        if self.ctx.cfg.validation.has_validation() {
            let message = self.message(Failure::Value);
            let head = self.ctx.messages.head(Failure::Value);
            variants.extend(quote! {
                /// Validation rejected the raw value.
                Invalid(#el),
            });
            messages.extend(quote! { Self::Invalid(_) => #message, });
            displays.extend(quote! {
                Self::Invalid(value) => {
                    formatter.write_str(#head)?;
                    ::core::write!(formatter, "{}", value)
                }
            });
        }
        if self.ctx.cfg.wide.panic_at.fallible() {
            let message = self.message(Failure::Arithmetic);
            variants.extend(quote! {
                /// The operation has no result: overflow or division by
                /// zero.
                Arithmetic,
            });
            messages.extend(quote! { Self::Arithmetic => #message, });
            displays.extend(quote! {
                Self::Arithmetic => formatter.write_str(#message),
            });
        }
        return quote! {
            #[doc = #doc]
            #derive
            #visibility enum #error {
                #variants
            }

            impl #error {
                /// What failed, naming the type and its validation.
                #[must_use]
                #[inline(always)]
                pub #konst fn message(&self) -> &'static str {
                    return match self {
                        #messages
                    };
                }
            }

            impl ::core::fmt::Display for #error {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return match self {
                        #displays
                    };
                }
            }

            impl ::core::error::Error for #error {}
        };
    }

    /// A version's error (ADR 0050): the version `require_supported`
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
        let derive = derive_attr(quote! {
            ::core::clone::Clone,
            ::core::marker::Copy,
            ::core::fmt::Debug,
            ::core::cmp::PartialEq,
            ::core::cmp::Eq,
            ::core::hash::Hash
        });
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
                pub #konst fn message(&self) -> &'static str {
                    return #message;
                }
            }

            impl ::core::fmt::Display for #name {
                #[inline]
                fn fmt(
                    &self,
                    formatter: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    formatter.write_str(#head)?;
                    return ::core::write!(formatter, "{}", self.0);
                }
            }

            impl ::core::error::Error for #name {}
        };
    }
}
