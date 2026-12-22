//! Private generated helpers live on a zero-sized `{Type}Items` beside
//! the item in its hidden module (ADR 0013). Only a stable text literal
//! macro needs a public handle to that carrier (ADR 0026).
//!
//! The carrier has the item's generic parameters and bounds; a
//! `PhantomData<fn() -> (…)>` of its type and lifetime parameters adds no
//! auto-trait or variance constraint. Its bodies write the type as
//! `Type::<Args>` where the type's own impls write `Self`
//! ([`Carrier::body`]).

use proc_macro2::{
    Ident,
    TokenStream,
    TokenTree,
};
use syn::{
    GenericParam,
    Generics,
};

use crate::zmachinery::quote::quote;

/// Stable text literal macros call the carrier through this handle.
pub(crate) const HANDLE: &str = "__TYPEKIN";

/// The carrier's name for the type named `ty`: `{Type}Items`.
pub(crate) fn items_name(ty: &str) -> String {
    return format!("{ty}Items");
}

/// The carrier `name` of a type with `generics` as an expression path:
/// `self::PortItems::<Args>`, what code beside the item writes before a
/// private helper (`self::PortItems::<T>::or_panic(raw)`). Through the
/// module, as [`Carrier::ty`].
pub(crate) fn path_of(
    name: &Ident,
    generics: &Generics,
) -> TokenStream {
    if generics.params.is_empty() {
        return quote! { self::#name };
    }
    let (_, arguments, _) = generics.split_for_impl();
    return quote! { self::#name::#arguments };
}

/// One type's carrier: its name, the type, and the type's generics with
/// `Self` written as the type.
pub(crate) struct Carrier {
    name: Ident,
    ty: Ident,
    generics: Generics,
}

impl Carrier {
    /// The carrier `name` of `ty` (with `generics`, free of `Self`).
    pub(crate) fn new(
        name: Ident,
        ty: Ident,
        generics: Generics,
    ) -> Self {
        return Self { name, ty, generics };
    }

    /// The carrier's type as code beside the item names it: through the
    /// module, so a caller's item of its name that a glob import of the
    /// caller's names brings into a block does not capture it.
    pub(crate) fn ty(&self) -> TokenStream {
        let name = &self.name;
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { self::#name #arguments };
    }

    /// The carrier as an expression path ([`path_of`]).
    pub(crate) fn path(&self) -> TokenStream {
        return path_of(&self.name, &self.generics);
    }

    /// The declaration in the hidden module beside the item: a unit struct
    /// where no type or lifetime parameter needs a phantom. A type
    /// parameter stands in the tuple as `PhantomData<T>`, which is sized
    /// where `T: ?Sized` is not.
    pub(crate) fn declaration(&self) -> TokenStream {
        let name = &self.name;
        let (_, _, where_clause) = self.generics.split_for_impl();
        let parameters = &self.generics.params;
        let phantoms = self
            .generics
            .params
            .iter()
            .filter_map(|it| match it {
                GenericParam::Lifetime(it) => {
                    let lifetime = &it.lifetime;
                    Some(quote! { &#lifetime () })
                }
                GenericParam::Type(it) => {
                    let name = &it.ident;
                    Some(quote! { ::core::marker::PhantomData<#name> })
                }
                GenericParam::Const(_) => None,
            })
            .collect::<Vec<_>>();
        let generics = (!parameters.is_empty()).then(|| {
            return quote! { <#parameters> };
        });
        if phantoms.is_empty() {
            return quote! {
                #[doc(hidden)]
                pub struct #name #generics #where_clause;
            };
        }
        return quote! {
            #[doc(hidden)]
            pub struct #name #generics(
                ::core::marker::PhantomData<fn() -> (#(#phantoms,)*)>,
            ) #where_clause;
        };
    }

    /// Text-backed types are not generic: the carrier is a unit struct.
    pub(crate) fn handle(
        &self,
        handle: &Ident,
    ) -> TokenStream {
        let ty = self.ty();
        let name = &self.name;
        return quote! {
            #[doc(hidden)]
            pub const #handle: #ty = self::#name;
        };
    }

    /// `items` in an inherent impl of the carrier; nothing without items.
    pub(crate) fn items(
        &self,
        items: TokenStream,
    ) -> TokenStream {
        if items.is_empty() {
            return TokenStream::new();
        }
        let (parameters, _, where_clause) = self.generics.split_for_impl();
        let ty = self.ty();
        return quote! {
            impl #parameters #ty #where_clause {
                #items
            }
        };
    }

    /// The type as the carrier's bodies write it: `Type::<Args>`, valid
    /// in type and expression position alike.
    pub(crate) fn target(&self) -> TokenStream {
        let ty = &self.ty;
        if self.generics.params.is_empty() {
            return quote! { #ty };
        }
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { #ty::#arguments };
    }

    /// `body`, written as the type's own impls write it, for the carrier:
    /// every `Self` becomes the type ([`Self::target`]), in macro inputs
    /// too. `body` holds no nested impl, whose `Self` would be another.
    pub(crate) fn body(
        &self,
        body: TokenStream,
    ) -> TokenStream {
        return replace_self(body, &self.target());
    }
}

/// `tokens` with every `Self` identifier written as `target`.
fn replace_self(
    tokens: TokenStream,
    target: &TokenStream,
) -> TokenStream {
    return tokens
        .into_iter()
        .flat_map(|token| -> TokenStream {
            return match token {
                TokenTree::Ident(ident) if ident == "Self" => target
                    .clone()
                    .into_iter()
                    .map(|mut it| {
                        it.set_span(ident.span());
                        return it;
                    })
                    .collect(),
                TokenTree::Group(group) => {
                    let mut replaced = proc_macro2::Group::new(
                        group.delimiter(),
                        replace_self(group.stream(), target),
                    );
                    replaced.set_span(group.span());
                    TokenTree::Group(replaced).into()
                }
                other => other.into(),
            };
        })
        .collect();
}
