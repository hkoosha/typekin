//! The carrier and its handle (ADR 0026, ADR 0001): every hidden type's
//! items for other expansions, and for typekin's own code, hang off one
//! zero-sized struct, `{Type}Items`, declared in the hidden module beside
//! the item. The type gets one associated item for it, the handle
//! `__TYPEKIN`, a `#[doc(hidden)] pub const` of the carrier: another
//! expansion reads `<Source>::__TYPEKIN.within_table()` however the source
//! was imported, and the carrier's items cost the type no names.
//!
//! The carrier has the item's generic parameters and bounds; a
//! `PhantomData<fn() -> (…)>` of its type and lifetime parameters adds no
//! auto-trait or variance constraint. Its bodies write the type as
//! `Type::<Args>` where the type's own impls write `Self`
//! ([`Carrier::body`]).
//!
//! Trust is a token: a source's `voucher()` returns
//! `typekin::proof::Voucher<Source>`, which only an `unsafe` call mints, and
//! a target binds it to the source it names ([`vouched`]).

use proc_macro2::{
    Ident,
    TokenStream,
    TokenTree,
};
use quote::ToTokens;
use syn::{
    GenericParam,
    Generics,
};

use crate::zmachinery::rt::base::Rt;
use crate::zmachinery::zz_lib::unsafe_block;
use crate::zmachinery::zz_quote::quote;

/// The handle's name, `__TYPEKIN`, in every family's names table: the one
/// associated item typekin adds to a type beyond its API, and what every
/// other expansion spells to reach the carrier.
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
    handle: Ident,
    ty: Ident,
    generics: Generics,
}

impl Carrier {
    /// The carrier `name` of `ty` (with `generics`, free of `Self`),
    /// reached through `handle`.
    pub(crate) fn new(
        name: Ident,
        handle: Ident,
        ty: Ident,
        generics: Generics,
    ) -> Self {
        return Self {
            name,
            handle,
            ty,
            generics,
        };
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

    /// The handle, for the type's inherent impl.
    pub(crate) fn handle(&self) -> TokenStream {
        let handle = &self.handle;
        let ty = self.ty();
        let name = &self.name;
        let phantom = self
            .generics
            .params
            .iter()
            .any(|it| !matches!(it, GenericParam::Const(_)))
            .then(|| quote! { (::core::marker::PhantomData) });
        return quote! {
            #[doc(hidden)]
            pub const #handle: #ty = self::#name #phantom;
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

    /// `voucher()`: under `unsafe_code = allow` (`vouches`) the token that
    /// the type's published domain holds its values, minted at the type's
    /// name (U8, ADR 0011), so a `#![forbid(unsafe_code)]` crate is told
    /// there; else `None`.
    pub(crate) fn voucher(
        &self,
        name: &Ident,
        runtime: Option<&Rt>,
        vouches: bool,
    ) -> TokenStream {
        let voucher = Rt::proof(runtime, "Voucher");
        let target = self.target();
        let value = match vouches {
            true => {
                let minted =
                    unsafe_block(self.ty.span(), quote! { #voucher::new() });
                quote! { ::core::option::Option::Some(#minted) }
            }
            false => quote! { ::core::option::Option::None },
        };
        return quote! {
            #[must_use]
            #[inline(always)]
            pub const fn #name(
                &self,
            ) -> ::core::option::Option<#voucher<#target>> {
                return #value;
            }
        };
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

/// `<source>::__TYPEKIN.method(arguments)`: what `source` publishes
/// through its handle `handle`, with `method`'s span.
pub(crate) fn read(
    source: impl ToTokens,
    handle: &Ident,
    method: &Ident,
    arguments: TokenStream,
) -> TokenStream {
    return quote! { <#source>::#handle.#method(#arguments) };
}

/// Whether `source` vouches for what it publishes, as a `const` boolean
/// rustc decides: its handle's `voucher` (`method`) bound to a voucher of
/// `source` itself, so a look-alike can hand out no other type's, and
/// must write `unsafe` to mint its own.
pub(crate) fn vouched(
    runtime: Option<&Rt>,
    source: impl ToTokens,
    handle: &Ident,
    method: &Ident,
) -> TokenStream {
    let voucher = Rt::proof(runtime, "Voucher");
    let read = read(&source, handle, method, TokenStream::new());
    return quote! {
        {
            let __voucher: ::core::option::Option<#voucher<#source>> = #read;
            __voucher.is_some()
        }
    };
}
