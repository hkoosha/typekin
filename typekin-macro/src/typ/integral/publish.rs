//! What an integral type publishes through `IntKin` (`domain::within`, ADR
//! 0026): its raw type, its form per pointer width (or why it has none), and
//! for 8-bit raw types the table of its validation, all from its domain, and
//! whether it vouches for them. `friend_proofs` reads it on the other side.

use proc_macro2::TokenStream;
use syn::ext::IdentExt as _;

use crate::domain::within::{
    Form,
    Opaque,
};
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::base::{
    DomainConsts,
    Facet,
};
use crate::zmachinery::lib::unsafe_block;
use crate::zmachinery::lit::declaration;
use crate::zmachinery::quote::quote;
use crate::zmachinery::values::{
    N,
    Width,
    by_width,
};

impl Maker {
    /// A type's domain, with its extremes: a visible field widens the form
    /// and the table to every raw value, not the extremes.
    pub(crate) fn make_int_kin(
        &self,
        extremes: Option<&DomainConsts>,
    ) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let facet = cfg.facet.as_ref();
        let el = &self.el;
        let signed = self.repr().is_signed();
        let domain = Facet::proof(facet, "IntDomain");
        let table = self.validation_table();
        let ty = &self.target.ident;
        let hash = declaration(ty);
        let dsl = self.domain_dsl();
        let values = Width::ALL.map(|width| {
            let source = self.source_form(width);
            let extremes = extremes.map(|it| it.builder(width));
            let value = quote! {
                #domain::new(#signed, #el::BITS)
                    #source
                    #table
                    #extremes
                    #dsl
                    .with_declaration(#hash)
            };
            if !cfg.generates_unsafe(self.el) {
                return value;
            }
            // Only the promise is unsafe, not validation or user callbacks.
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

    /// `IntDomain::new` already covers every raw value. Narrow it only
    /// for an owned field: to a generated validation's own form (packed's)
    /// or what the domain admits.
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

    /// What validation admits at `width`; a generated
    /// validation (packed's) gives its own reason for having no form.
    pub(crate) fn validation_form(
        &self,
        width: Width,
    ) -> Result<Form, Opaque> {
        let cfg = &self.ctx.cfg;
        let form = cfg.validation.form(self.repr(), width);
        return form.map_err(|it| cfg.opaque.clone().unwrap_or(it));
    }

    /// An 8-bit integer-backed type's validation at every raw value, as
    /// `source_form` publishes it, when it is const-callable: entry `i`
    /// holds raw `i` (`u8`) or `i - 128` (`i8`).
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

    /// Whether validation runs in const items: a domain alone always does,
    /// and callbacks do when a generated `const fn` (`try_make`,
    /// `or_panic`) already runs them, so rustc already requires them to be
    /// const.
    pub(crate) fn validation_konst(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return cfg.validation.callbacks.is_empty()
            || cfg.try_make_konst()
            || cfg.helper_konst();
    }
}
