//! What an integer type tells other types about its values (ADR 0026).
//!
//! It implements `IntKin`, which says which numbers the type can hold. Types
//! that have it as a friend read this, so that they can skip their own checks.
//! `friend_proofs` does that.

use proc_macro2::TokenStream;
use syn::ext::IdentExt as _;

use crate::domain::within::{
    Form,
    Opaque,
};
use crate::typ::integral::friend_proofs::of_sign;
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::base::{
    DomainConsts,
    Facet,
};
use crate::zmachinery::lib::unsafe_block;
use crate::zmachinery::lit::declaration;
use crate::zmachinery::quote::quote;
use crate::zmachinery::values::{
    Int,
    N,
    Width,
    by_width,
};

impl Maker {
    /// The impl of `IntKin`. If `unsafe` code is allowed, the type also
    /// promises that all of this is right. Only then do other types rely on it.
    pub(crate) fn make_int_kin(
        &self,
        extremes: Option<&DomainConsts>,
    ) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let facet = cfg.facet.as_ref();
        let el = &self.el;
        let of_sign = of_sign(self.repr().is_signed());
        let domain = Facet::proof(facet, "IntDomain");
        let table = self.validation_table();
        let ty = &self.target.ident;
        let hash = declaration(ty);
        let dsl = self.domain_dsl();
        let values = Width::ALL.map(|width| {
            let source = self.source_form(width);
            let extremes = extremes.map(|it| it.builder(width));
            let value = quote! {
                #domain::#of_sign(#el::BITS)
                    #source
                    #table
                    #extremes
                    #dsl
                    .with_declaration(#hash)
            };
            if !cfg.generates_unsafe(self.el) {
                return value;
            }
            // Only the promise is in the `unsafe` block, not your own
            // functions.
            let vouched =
                unsafe_block(ty.span(), quote! { __domain.vouched() });
            return quote! { { let __domain = #value; #vouched } };
        });
        let constants = by_width(values).into_iter().map(|(cfg, value)| {
            quote! { #cfg const DOMAIN: #domain<Self> = #value; }
        });
        return self.impl_trait(
            false,
            Facet::proof(facet, "IntKin"),
            quote! { #(#constants)* },
        );
    }

    /// The numbers that the type can hold, as ranges, or why there are none. If
    /// the field is not private, other code can store any number, so nothing is
    /// said here.
    fn source_form(
        &self,
        width: Width,
    ) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if !cfg.owns_value() {
            return TokenStream::new();
        }
        let facet = cfg.facet.as_ref();
        let form = if let Some(form) = &cfg.source_form {
            form.published(facet)
        }
        else if cfg.validation.has_validation() {
            match self.validation_form(width) {
                Ok(form) => form.published(facet),
                Err(reason) => {
                    let ty = self.target.ident.unraw().to_string();
                    let reason = reason.describe(&ty);
                    return quote! { .without_form(#reason) };
                }
            }
        }
        else {
            return TokenStream::new();
        };
        return quote! { .with_form(#form) };
    }

    /// The valid numbers as ranges, or why there are none.
    pub(crate) fn validation_form(
        &self,
        width: Width,
    ) -> Result<Form, Opaque> {
        let cfg = &self.ctx.cfg;
        let form = cfg.validation.form(self.repr(), width);
        return form.map_err(|it| cfg.opaque.clone().unwrap_or(it));
    }

    /// The smallest and the largest valid number at each pointer width. An
    /// error if a number in between is not valid.
    pub(crate) fn interval_hulls(
        &self
    ) -> Result<[(Int, Int); Width::COUNT], String> {
        let cfg = &self.ctx.cfg;
        return cfg
            .validation
            .interval_hulls(self.repr(), cfg.opaque.as_ref());
    }

    /// For `u8` and `i8`: a table that says for each of the 256 numbers whether
    /// it is valid. This also works if the domain calls your own functions, but
    /// they must be `const`.
    fn validation_table(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let decode = match self.repr() {
            N::U008 => quote! { __index as ::core::primitive::u8 },
            N::I008 => {
                quote! { (__index as ::core::primitive::i16 - 128) as ::core::primitive::i8 }
            }
            _ => return TokenStream::new(),
        };
        if !cfg.owns_value() || !cfg.validation.has_validation() {
            return quote! { .with_table(&[true; 256]) };
        }
        if !self.validation_konst() {
            return TokenStream::new();
        }
        let el = &self.el;
        let validation = self.validate_call(&quote! { __value });
        return quote! {
            .with_table(&const {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: #el = #decode;
                    __table[__index] = #validation;
                    __index += 1;
                }
                __table
            })
        };
    }

    /// Whether the check for a valid value can run in constants. If it calls
    /// your own functions, that is only so if they had to be `const` anyway.
    pub(crate) fn validation_konst(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return cfg.validation.callbacks.is_empty()
            || cfg.try_make_konst()
            || cfg.helper_konst();
    }
}
