//! The helper type of each generated type (ADR 0013).
//!
//! Typekin generates many private functions, for example the one that checks a
//! value. If they were methods of your type, they could be mixed up with your
//! own. So they belong to an empty type next to it, which is called `PortItems`
//! for a type `Port`. The code calls it the carrier.
//!
//! It is in the private module too, so nobody else can see it. The only
//! exception is the macro for literals of a text type. On stable, it needs a
//! public constant to get there (`HANDLE`, ADR 0026).
//!
//! If your type is generic, the carrier has the same parameters.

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

/// The public constant for the macro for literals.
pub(crate) const HANDLE: &str = "__TYPEKIN";

/// The name of the carrier: `PortItems` for `Port`.
pub(crate) fn items_name(ty: &str) -> String {
    return format!("{ty}Items");
}

/// The path of a carrier for calling its functions, as in
/// `self::PortItems::<T>::or_panic(raw)`. The `self::` makes sure that it is
/// really ours.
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

/// The carrier of one type.
pub(crate) struct Carrier {
    name: Ident,
    ty: Ident,
    generics: Generics,
}

impl Carrier {
    /// `generics` must not contain `Self`.
    pub(crate) fn new(
        name: Ident,
        ty: Ident,
        generics: Generics,
    ) -> Self {
        return Self { name, ty, generics };
    }

    /// The carrier as a type: `self::PortItems<T>`.
    pub(crate) fn ty(&self) -> TokenStream {
        let name = &self.name;
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { self::#name #arguments };
    }

    /// The carrier for calling its functions ([`path_of`]).
    pub(crate) fn path(&self) -> TokenStream {
        return path_of(&self.name, &self.generics);
    }

    /// The carrier itself. If your type is generic, it needs a `PhantomData`,
    /// because every parameter must be used. This one has no effect on `Send`,
    /// `Sync` or lifetimes.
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

    /// The public constant. Text types are not generic, so the carrier is a
    /// simple value here.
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

    /// An impl of the carrier with these functions.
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

    /// Your type, as the functions of the carrier have to write it:
    /// `Port::<T>`.
    pub(crate) fn target(&self) -> TokenStream {
        let ty = &self.ty;
        if self.generics.params.is_empty() {
            return quote! { #ty };
        }
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { #ty::#arguments };
    }

    /// Code that was written for an impl of your type. In the carrier, `Self`
    /// means something else, so it is replaced by the name of your type.
    pub(crate) fn body(
        &self,
        body: TokenStream,
    ) -> TokenStream {
        return replace_self(body, &self.target());
    }
}

/// Replaces every `Self` by `target`.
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
