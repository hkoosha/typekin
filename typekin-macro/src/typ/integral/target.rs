//! The name and the generic parameters of the type that is built, and how to
//! write them.
//!
//! A type such as `Offset<D>(u32)` doesn't store a `D`, which Rust doesn't
//! allow. So it gets a field for it that takes no space, `PhantomData<D>`.
//!
//! Inside `impl Offset<D>`, code can say `Self`. In an impl for another type,
//! such as `impl From<Offset<D>> for u32`, `Self` is something else. The
//! functions with `external` in their name write the type out there.

use std::collections::BTreeSet;

use proc_macro2::{
    Ident,
    TokenStream,
    TokenTree,
};
use quote::ToTokens as _;
use syn::ext::IdentExt as _;
use syn::visit_mut::{
    self,
    VisitMut,
};
use syn::{
    ConstParam,
    ExprPath,
    GenericParam,
    Generics,
    Path,
    Type,
    TypePath,
    WherePredicate,
    parse_quote,
};

use crate::typ::integral::flags::IntegralName;
use crate::typ::integral::produce::{
    OperatorOutput,
    Produce,
};
use crate::typ::integral::storage::StoragePlan;
use crate::zmachinery::carrier::path_of;
use crate::zmachinery::hide::{
    anchor_path,
    anchor_type,
};
use crate::zmachinery::names::Names;
use crate::zmachinery::quote::{
    generated,
    quote,
};

/// The type that is built.
pub(crate) struct IntegralTarget {
    pub(crate) ident: Ident,
    generics: Generics,
    /// What is in the `PhantomData` fields, one for each generic parameter.
    pub(crate) phantom_types: Vec<TokenStream>,
    /// Small types that stand for `const` parameters in there, because
    /// `PhantomData` only takes types.
    pub(crate) const_markers: Vec<TokenStream>,
    /// The names of the generic parameters.
    generic_names: BTreeSet<String>,
}

impl IntegralTarget {
    pub(crate) fn new(
        ident: Ident,
        generics: Generics,
    ) -> Self {
        let mut this = Self {
            ident,
            generic_names: Self::generic_names(&generics),
            generics,
            phantom_types: Vec::new(),
            const_markers: Vec::new(),
        };
        let parameters = this.generics.params.clone();
        for (index, parameter) in parameters.iter().enumerate() {
            let phantom = this.phantom_for(index, parameter);
            this.phantom_types.push(phantom);
        }
        return this;
    }

    /// The names of the generic parameters.
    fn generic_names(generics: &Generics) -> BTreeSet<String> {
        return generics
            .params
            .iter()
            .map(|parameter| match parameter {
                GenericParam::Lifetime(parameter) => {
                    parameter.lifetime.ident.to_string()
                }
                GenericParam::Type(parameter) => parameter.ident.to_string(),
                GenericParam::Const(parameter) => parameter.ident.to_string(),
            })
            .collect();
    }

    /// What is in the `PhantomData` field for one generic parameter.
    fn phantom_for(
        &mut self,
        index: usize,
        parameter: &GenericParam,
    ) -> TokenStream {
        return match parameter {
            GenericParam::Lifetime(parameter) => {
                let lifetime = &parameter.lifetime;
                quote! { &#lifetime () }
            }
            GenericParam::Type(parameter) => {
                let name = &parameter.ident;
                quote! { #name }
            }
            GenericParam::Const(parameter) => {
                self.const_marker(index, parameter)
            }
        };
    }

    /// Declares the small type for one `const` parameter, and returns how to
    /// use it.
    fn const_marker(
        &mut self,
        index: usize,
        parameter: &ConstParam,
    ) -> TokenStream {
        let name = &parameter.ident;
        let type_name = self.ident.unraw();
        let marker = generated(&format!("__Typekin{type_name}Const{index}"));
        let ty = &parameter.ty;
        if self.uses_generic_names(ty.to_token_stream()) {
            // On nightly, the type of a `const` parameter can use another
            // parameter. So this one gets all of them.
            let generics = self.external_generics();
            let (parameters, arguments, where_clause) =
                generics.split_for_impl();
            let fields = generics.params.iter().filter_map(|it| {
                return match it {
                    GenericParam::Lifetime(it) => {
                        let lifetime = &it.lifetime;
                        Some(quote! { &#lifetime () })
                    }
                    GenericParam::Type(it) => {
                        let name = &it.ident;
                        Some(quote! { #name })
                    }
                    GenericParam::Const(_) => None,
                };
            });
            self.const_markers.push(quote! {
                #[doc(hidden)]
                struct #marker #parameters(
                    #(::core::marker::PhantomData<#fields>),*
                ) #where_clause;
            });
            return quote! { #marker #arguments };
        }
        self.const_markers.push(quote! {
            #[doc(hidden)]
            struct #marker<const __VALUE: #ty>;
        });
        return quote! { #marker<#name> };
    }

    /// Whether the code uses a generic parameter of the type, or `Self`.
    pub(crate) fn uses_generic_names(
        &self,
        tokens: TokenStream,
    ) -> bool {
        return tokens.into_iter().any(|token| match token {
            TokenTree::Ident(ident) => {
                ident == "Self"
                    || self.generic_names.contains(&ident.to_string())
            }
            TokenTree::Group(group) => self.uses_generic_names(group.stream()),
            _ => false,
        });
    }

    /// Whether the type is generic.
    pub(crate) fn has_generics(&self) -> bool {
        return !self.generics.params.is_empty();
    }

    /// The type with its generic arguments, such as `Offset<D>`.
    pub(crate) fn ty(&self) -> TokenStream {
        let ident = &self.ident;
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { #ident #arguments };
    }

    /// Only the generic arguments, such as `<D>`.
    pub(crate) fn arguments(&self) -> TokenStream {
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { #arguments };
    }

    /// The generic parameters and the `where` of an impl for this type. More of
    /// both can be added.
    pub(crate) fn impl_header(
        &self,
        extra_parameters: &[GenericParam],
        extra_predicates: &[WherePredicate],
    ) -> (TokenStream, TokenStream) {
        return header_of(
            self.generics.clone(),
            extra_parameters,
            extra_predicates,
        );
    }

    /// The same for an impl of another type.
    pub(crate) fn external_header(
        &self,
        extra_parameters: &[GenericParam],
        extra_predicates: &[WherePredicate],
    ) -> (TokenStream, TokenStream) {
        return header_of(
            self.external_generics(),
            extra_parameters,
            extra_predicates,
        );
    }

    /// The generic parameters with the type written out instead of `Self`.
    pub(crate) fn external_generics(&self) -> Generics {
        let mut generics = self.generics.clone();
        TargetSelf(self.ty()).visit_generics_mut(&mut generics);
        return generics;
    }

    /// A path such as `Self::raw` with the type written out instead of `Self`.
    pub(crate) fn qualify_path(
        &self,
        path: &Path,
    ) -> TokenStream {
        if !self.has_generics() {
            let mut path = path.clone();
            if path.leading_colon.is_none()
                && let Some(segment) = path.segments.first_mut()
                && segment.ident == "Self"
            {
                segment.ident = self.ident.clone();
            }
            return quote! { #path };
        }
        let mut path: ExprPath = parse_quote! { #path };
        TargetSelf(self.ty()).visit_expr_path_mut(&mut path);
        return quote! { #path };
    }

    /// The same for a type.
    pub(crate) fn external_type(
        &self,
        ty: &Type,
    ) -> TokenStream {
        let mut ty = ty.clone();
        TargetSelf(self.ty()).visit_type_mut(&mut ty);
        return quote! { #ty };
    }

    /// What an operator returns, by the `produce` setting.
    pub(crate) fn operator_output(
        &self,
        configuration: &Produce,
        external: bool,
        failure: Option<&TokenStream>,
    ) -> OperatorOutput {
        let (ty, conversion) = match configuration {
            Produce::Type(_) if external => (self.ty(), None),
            Produce::Type(_) => (quote! { Self }, None),
            Produce::Raw { ty, .. } => (quote! { #ty }, None),
            Produce::Callback { conversion, target } => {
                let target = anchor_type(target);
                let ty = match external {
                    true => self.external_type(&target),
                    false => quote! { #target },
                };
                (ty, Some(self.qualify_path(&anchor_path(conversion))))
            }
        };
        return OperatorOutput {
            produced: ty,
            conversion,
            failure: failure.cloned(),
        };
    }

    /// Whether `path` is this type.
    pub(crate) fn is_target(
        &self,
        path: &Path,
    ) -> bool {
        return path.is_ident("Self")
            || path.to_token_stream().to_string() == self.ty().to_string();
    }

    /// The name of the constant that checks the size of a generic type.
    pub(crate) fn layout_assertion(&self) -> Ident {
        return generated("LAYOUT_ASSERT");
    }

    /// The hidden type with the private functions, such as `OffsetItems::<D>`.
    pub(crate) fn items(&self) -> TokenStream {
        let name = Names::<IntegralName>::default()
            .resolve(self.ident.clone())
            .get(IntegralName::Items);
        return path_of(&name, &self.external_generics());
    }

    /// Makes a value from a number that is known to be valid. Zero still can't
    /// be stored in a `NonZero`, and `zero` is the message for that.
    pub(crate) fn construct(
        &self,
        storage: &StoragePlan,
        raw: TokenStream,
        zero: &str,
    ) -> TokenStream {
        return self.construct_storage(storage.storage_expression(raw, zero));
    }

    /// Makes a value from what is stored. For a generic type, this also makes
    /// the compiler check its size.
    pub(crate) fn construct_storage(
        &self,
        storage: TokenStream,
    ) -> TokenStream {
        if !self.has_generics() {
            return quote! { Self(#storage) };
        }
        let markers = self
            .phantom_types
            .iter()
            .map(|_| quote! { ::core::marker::PhantomData });
        let items = self.items();
        let name = self.layout_assertion();
        let assertion = quote! { let () = #items::#name; };
        return quote! {{
            #assertion
            Self(#storage, #(#markers),*)
        }};
    }
}

/// The generic parameters and the `where` of an impl, with more of both added.
/// Lifetimes must come first.
fn header_of(
    mut generics: Generics,
    extra_parameters: &[GenericParam],
    extra_predicates: &[WherePredicate],
) -> (TokenStream, TokenStream) {
    for parameter in extra_parameters {
        if matches!(parameter, GenericParam::Lifetime(_)) {
            let index = generics
                .params
                .iter()
                .take_while(|it| matches!(it, GenericParam::Lifetime(_)))
                .count();
            generics.params.insert(index, parameter.clone());
        }
        else {
            generics.params.push(parameter.clone());
        }
    }
    if !extra_predicates.is_empty() {
        generics
            .make_where_clause()
            .predicates
            .extend(extra_predicates.iter().cloned());
    }
    let (parameters, _, where_clause) = generics.split_for_impl();
    return (quote! { #parameters }, quote! { #where_clause });
}

/// Writes the type out wherever the code says `Self`.
struct TargetSelf(TokenStream);

impl VisitMut for TargetSelf {
    fn visit_expr_path_mut(
        &mut self,
        path: &mut ExprPath,
    ) {
        visit_mut::visit_expr_path_mut(self, path);
        if path.qself.is_none()
            && path.path.leading_colon.is_none()
            && path
                .path
                .segments
                .first()
                .is_some_and(|it| it.ident == "Self")
        {
            if path.path.is_ident("Self") {
                return;
            }
            let target = &self.0;
            let tail = Path {
                leading_colon: None,
                segments: path.path.segments.iter().skip(1).cloned().collect(),
            };
            *path = parse_quote! { <#target>::#tail };
        }
    }

    fn visit_type_path_mut(
        &mut self,
        path: &mut TypePath,
    ) {
        visit_mut::visit_type_path_mut(self, path);
        if path.qself.is_none()
            && path.path.leading_colon.is_none()
            && path
                .path
                .segments
                .first()
                .is_some_and(|it| it.ident == "Self")
        {
            let target = &self.0;
            path.path.segments =
                path.path.segments.iter().skip(1).cloned().collect();
            *path = if path.path.segments.is_empty() {
                parse_quote! { #target }
            }
            else {
                let tail = &path.path;
                parse_quote! { <#target>::#tail }
            };
        }
    }
}
