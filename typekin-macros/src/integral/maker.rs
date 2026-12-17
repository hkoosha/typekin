use std::collections::{
    BTreeMap,
    BTreeSet,
};

use proc_macro2::{
    Ident,
    Span,
    TokenStream,
};
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::visit_mut::VisitMut as _;
use syn::{
    ConstParam,
    Field,
    Fields,
    GenericParam,
    Generics,
    ItemStruct,
    Path,
    Type,
    Visibility,
    parse_quote,
};

use crate::integral::cfg::{
    Cfg,
    Kind,
    Translation,
    translate,
};
use crate::integral::conv::{
    OperatorOutput,
    Produce,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::forward::OptionHelpers;
use crate::integral::profile::Slot;
use crate::integral::proof::{
    Enumeration,
    ProofMemo,
};
use crate::integral::storage::{
    Base,
    StoragePlan,
    storage_plan,
};
use crate::integral::within::WithinProof;
use crate::zmachinery::rt::base::{
    Conversions,
    DomainConsts,
};
use crate::zmachinery::zz_carrier::{
    Carrier,
    path_of,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    RuntimeProtocol,
};
use crate::zmachinery::zz_hide::{
    Envelope,
    anchor_path,
    anchor_type,
};
use crate::zmachinery::zz_lib::{
    CLAMP_VIOLATED,
    Check,
    Failure,
    FnAttrs,
    ItemAttr,
    Konst,
    LINT_ATTRIBUTES,
    Messages,
    NUMERIC_LINTS,
    OnInvalid,
    Output,
    StdTrait,
    Validation,
    check_attributes,
    derive_attr,
    inlines_validation,
    lint_allows,
    lint_scope,
    repr_transparent,
    take_derive,
};
use crate::zmachinery::zz_names::{
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_quote::{
    Emission,
    generated,
    quote,
    quote_into,
};
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    Int,
    N,
    Num,
    Width,
    pointer_width_cfg,
};

/// Float types typekin names but does not support (diagnostic only).
const UNSUPPORTED_FLOATS: [&str; 2] = [
    "f16",
    "f128",
];

/// What an integral item may write itself, with the flag of typekin's own.
const ITEM_ATTRS: [(ItemAttr, IntegralFlag); 8] = [
    (ItemAttr::Derive(StdTrait::Clone), IntegralFlag::Clone),
    (ItemAttr::Derive(StdTrait::Copy), IntegralFlag::Copy),
    (ItemAttr::Derive(StdTrait::Debug), IntegralFlag::Debug),
    (ItemAttr::Derive(StdTrait::Eq), IntegralFlag::Eq),
    (ItemAttr::Derive(StdTrait::Hash), IntegralFlag::Hash),
    (ItemAttr::Derive(StdTrait::Ord), IntegralFlag::Ord),
    (
        ItemAttr::Derive(StdTrait::PartialEq),
        IntegralFlag::PartialEq,
    ),
    (
        ItemAttr::Derive(StdTrait::PartialOrd),
        IntegralFlag::PartialOrd,
    ),
];

pub(crate) fn ekran(
    mut attr: Box<Cfg>,
    mut item: ItemStruct,
) -> syn::Result<TokenStream> {
    attr.derived_default = take_derive(&mut item.attrs, StdTrait::Default)?;
    let mut envelope = Envelope::new(&*attr, &mut item, attr.tree.as_ref())?;
    // Before any generated name is written: the target's markers and the
    // storage enum are named here.
    let _emission = envelope.emission();
    let target = IntegralTarget::new(item.ident.clone(), item.generics.clone());
    let field = value_field(&item)?;
    let raw = value_type(attr.kind, field)?;
    let field_visibility = field.vis.clone();
    attr.visible_value = !is_private(&field_visibility);
    attr.resolve_domain(raw)?;
    attr.settle(raw)?;
    let storage = storage_plan(&mut attr, &target, raw)?;
    value_privacy(&mut attr, &target, &storage, &field_visibility)?;
    check_attributes(&item, &LINT_ATTRIBUTES, &ITEM_ATTRS, attr.flags)?;
    let attributes = declaration_attributes(&attr, &target);

    envelope.prepare(&mut item);
    rewrite_value_field(&mut item, &target, &storage);

    let lit = match attr.lit_macro()? {
        true => Some(crate::zmachinery::zz_lit::LitMacro::new(
            &item.ident,
            &item.generics,
            envelope.declared(),
            &attr.lit,
            &attr.messages(&item.ident, raw),
        )?),
        false => None,
    };
    let lit_definition = lit.as_ref().map(|lit| envelope.lit_definition(lit));
    let storage_enum = storage.declaration(
        &attr.wide.konst.derive(quote! { ::core::clone::Clone }),
        &attr.storage_comparisons(),
    );
    let (impl_generics, where_clause) = target.impl_header(&[], &[]);
    let target_ty = target.ty();
    let manual_copy_clone = manual_copy_clone(&attr, &target);
    let markers = &target.const_markers;
    let const_markers = quote! { #(#markers)* };

    let maker = Maker::new_target(target, attr, storage)?;
    let carrier = maker.ekran_carrier();
    let lit_guard = lit.as_ref().map(|lit| {
        return lit.guard(
            &impl_generics,
            maker.carrier.ty(),
            &target_ty,
            &where_clause,
        );
    });
    item.attrs.extend(maker.type_docs());
    let beside = envelope.beside();
    let errors = maker.ekran_errors(&beside);
    for name in maker.error_names() {
        envelope.export(envelope.declared().clone(), name)?;
    }
    let scope = lint_scope(NUMERIC_LINTS, maker.ekran(&beside)?);

    let implementation = quote! {
        #const_markers

        #carrier

        #storage_enum

        #errors

        #lit_definition

        #manual_copy_clone
        #lit_guard

        #scope
    };

    return Ok(envelope.finish(attributes, item, implementation));
}

/// `repr(transparent)`, `derive(Copy)`, the (possibly const) `Clone`
/// derive of a declaration typekin can derive them on
/// (`Cfg::derives_copy_clone`), and its structural comparisons
/// (`Cfg::derive_comparisons`).
fn declaration_attributes(
    cfg: &Cfg,
    target: &IntegralTarget,
) -> TokenStream {
    let repr = repr_transparent();
    let derived = cfg.derives_copy_clone(target.has_generics());
    let derive_copy: Option<TokenStream> = (cfg.flags.has(IntegralFlag::Copy)
        && derived)
        .then(|| derive_attr(quote! { ::core::marker::Copy }));
    let derive_clone: Option<TokenStream> =
        (cfg.flags.has(IntegralFlag::Clone) && derived)
            .then(|| cfg.wide.konst.derive(quote! { ::core::clone::Clone }));
    let comparisons = cfg.derive_comparisons(target.has_generics());
    return quote! { #repr #derive_copy #derive_clone #comparisons };
}

/// The single unnamed value field of an integral declaration.
fn value_field(item: &ItemStruct) -> syn::Result<&Field> {
    let Fields::Unnamed(fields) = &item.fields
    else {
        return item.ident.fail(
            "expected a tuple struct with exactly one field \
            of primitive integral type",
        );
    };
    if fields.unnamed.len() != 1 {
        let span = fields
            .unnamed
            .iter()
            .nth(1)
            .map_or_else(|| item.ident.span(), syn::spanned::Spanned::span);
        return span.fail(
            "integral source declarations require exactly one primitive \
            value field; phantom fields are generated automatically",
        );
    }
    return Ok(fields.unnamed.first().unwrap());
}

/// The primitive type of the value field.
fn value_type(
    kind: Kind,
    field: &Field,
) -> syn::Result<Num> {
    let field_name = match crate::zmachinery::zz_lib::peeled(&field.ty) {
        Type::Path(path) if path.qself.is_none() => path.path.get_ident(),
        _ => None,
    };
    let raw = field_name.and_then(|it| Num::of(it.to_string()));
    let raw = match (kind, raw) {
        (Kind::Int, Some(raw @ Num::Int(_)))
        | (Kind::Float, Some(raw @ Num::Float(_))) => raw,
        (Kind::Int, Some(Num::Float(_))) => {
            return field.ty.fail(
                "integral value field must be a concrete primitive integer; \
                use #[typekin::float] for f32/f64",
            );
        }
        (Kind::Int, None) => {
            return field.ty.fail(
                "integral value field must be a concrete primitive integer",
            );
        }
        (Kind::Float, _)
            if field_name.is_some_and(|it| {
                UNSUPPORTED_FLOATS.iter().any(|name| it == name)
            }) =>
        {
            return field.ty.fail("f16 and f128 are not supported");
        }
        (Kind::Float, _) => {
            return field.ty.fail("float value field must be f32 or f64");
        }
    };
    return Ok(raw);
}

/// A field visible only in its own module.
pub(crate) fn is_private(visibility: &Visibility) -> bool {
    return match visibility {
        Visibility::Inherited => true,
        Visibility::Restricted(visibility) => visibility.path.is_ident("self"),
        Visibility::Public(_) => false,
    };
}

/// Rejects a visible value field where generics, storage rewriting or float
/// totality need one the wrapper owns (`Cfg::owns_value`).
fn value_privacy(
    cfg: &mut Cfg,
    target: &IntegralTarget,
    storage: &StoragePlan,
    field_visibility: &Visibility,
) -> syn::Result<()> {
    if target.has_generics() && cfg.visible_value {
        return field_visibility
            .fail("generic integral types require a private value field");
    }
    if storage.rewrites_field() && cfg.visible_value {
        return field_visibility.fail(visible_storage(storage));
    }
    if cfg.kind == Kind::Float && !cfg.owns_value() {
        cfg.require_private_totality();
    }
    return Ok(());
}

/// Why a visible value field cannot hold `storage`, which rewrites it: the
/// storage named, and the key that keeps the primitive where one does.
fn visible_storage(storage: &StoragePlan) -> &'static str {
    return match &storage.base {
        Base::NonZero => {
            "the domain excludes zero, so the value is stored as `NonZero`, \
            which needs a private tuple field; make the field private, or \
            keep the primitive with `without = non_zero`"
        }
        _ => "integral storage can only rewrite a private tuple field",
    };
}

/// Rewrites the value field to its storage type and appends the phantom
/// fields of the generic parameters.
fn rewrite_value_field(
    item: &mut ItemStruct,
    target: &IntegralTarget,
    storage: &StoragePlan,
) {
    let Fields::Unnamed(fields) = &mut item.fields
    else {
        unreachable!("the integral shape was validated above");
    };
    let field = fields
        .unnamed
        .first_mut()
        .expect("the integral shape was validated above");
    if storage.rewrites_field() {
        field.ty = syn::parse2(storage.field_type())
            .expect("storage plans emit valid field types");
    }
    for phantom_type in &target.phantom_types {
        fields.unnamed.push(parse_quote! {
            ::core::marker::PhantomData<#phantom_type>
        });
    }
}

/// `Copy` and `Clone` impls where typekin cannot derive them: on a generic
/// target, and on pattern storage (`Cfg::derives_copy_clone`).
fn manual_copy_clone(
    cfg: &Cfg,
    target: &IntegralTarget,
) -> TokenStream {
    let (impl_generics, where_clause) = target.impl_header(&[], &[]);
    let target_ty = target.ty();
    let manual = !cfg.derives_copy_clone(target.has_generics());
    // Outside the lint scope, so they carry its lints themselves.
    let allows = lint_allows(NUMERIC_LINTS);
    let manual_copy =
        (cfg.flags.has(IntegralFlag::Copy) && manual).then(|| {
            quote! {
                #allows
                impl #impl_generics ::core::marker::Copy for #target_ty
                #where_clause
                {}
            }
        });
    let manual_clone =
        (cfg.flags.has(IntegralFlag::Clone) && manual).then(|| {
            let konst = Konst::konst(matches!(cfg.wide.konst, Konst::Nightly));
            let value = target.construct_storage(quote! { self.0 });
            // A derive would bound the generic parameters by `Clone`; clippy
            // still asks for one whenever they are `Copy`.
            quote! {
                #allows
                #[allow(clippy::expl_impl_clone_on_copy)]
                #konst impl #impl_generics ::core::clone::Clone for #target_ty
                #where_clause
                {
                    #[inline(always)]
                    fn clone(&self) -> Self {
                        return #value;
                    }
                }
            }
        });
    return quote! { #manual_copy #manual_clone };
}

/// The integral core of a type another family declares (a bitflag value
/// type, a packed record), whose domain the caller has resolved for
/// `storage.raw` (`Cfg::resolve_domain`) and checked its own rules
/// against, and which it writes: the error types of
/// `error = Name` (`Maker::ekran_errors`), which go beside the item where
/// callers can name them, their names (`Maker::error_names`), which
/// `hide_in` re-exports, and the rest (`Maker::ekran`), for the caller's
/// lint scope.
pub(crate) fn ekran_with(
    ty: Ident,
    mut cfg: Box<Cfg>,
    storage: StoragePlan,
) -> syn::Result<Maker> {
    cfg.settle(storage.raw)?;
    return Maker::new_target(
        IntegralTarget::new(ty, Generics::default()),
        cfg,
        storage,
    );
}

/// How a computed raw result becomes `Self` (`Maker::constructor`), and
/// why the value is valid.
pub(crate) enum Constructor {
    /// Validated; an invalid value panics there (`or_panic`,
    /// `result_or_panic`).
    Panicking(Path),
    /// Validated; an invalid value or a missing result is passed on
    /// (`or_err`).
    Reporting(Path),
    /// Nothing to validate: the type has no validation, and the panicking
    /// constructor just builds.
    Unvalidated(Path),
    /// A proof shows the result valid: built through `proven`, which keeps
    /// a `debug_assert!`.
    Proven(Path),
    /// A proof shows the result valid, and the type has no `proven`:
    /// `Self` is built directly.
    Direct,
}

impl Constructor {
    /// The constructor called, `None` where `Self` is built directly.
    pub(crate) fn path(&self) -> Option<&Path> {
        return match self {
            Self::Panicking(path)
            | Self::Reporting(path)
            | Self::Unvalidated(path)
            | Self::Proven(path) => Some(path),
            Self::Direct => None,
        };
    }
}

pub(crate) struct IntegralTarget {
    pub(crate) ident: Ident,
    generics: Generics,
    phantom_types: Vec<TokenStream>,
    const_markers: Vec<TokenStream>,
    /// The user's generic parameter identifiers.
    generic_names: BTreeSet<String>,
}

impl IntegralTarget {
    fn new(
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

    /// The user's generic parameter identifiers.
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

    /// The `PhantomData` argument that uses generic parameter `index`.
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

    /// Declares a marker type carrying const parameter `index` and returns
    /// its use.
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
            // A nightly const type may itself depend on another
            // parameter. Keep its entire declaration scope, with
            // zero-sized fields for otherwise-unused parameters.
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

    pub(crate) fn uses_generic_names(
        &self,
        tokens: TokenStream,
    ) -> bool {
        return tokens.into_iter().any(|token| match token {
            proc_macro2::TokenTree::Ident(ident) => {
                ident == "Self"
                    || self.generic_names.contains(&ident.to_string())
            }
            proc_macro2::TokenTree::Group(group) => {
                self.uses_generic_names(group.stream())
            }
            _ => false,
        });
    }

    pub(crate) fn has_generics(&self) -> bool {
        return !self.generics.params.is_empty();
    }

    pub(crate) fn ty(&self) -> TokenStream {
        let ident = &self.ident;
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { #ident #arguments };
    }

    fn arguments(&self) -> TokenStream {
        let (_, arguments, _) = self.generics.split_for_impl();
        return quote! { #arguments };
    }

    pub(crate) fn impl_header(
        &self,
        extra_parameters: &[GenericParam],
        extra_predicates: &[syn::WherePredicate],
    ) -> (TokenStream, TokenStream) {
        return header_of(
            self.generics.clone(),
            extra_parameters,
            extra_predicates,
        );
    }

    /// `impl_header` outside an impl of the target, where `Self` is
    /// another type: over `external_generics`.
    pub(crate) fn external_header(
        &self,
        extra_parameters: &[GenericParam],
        extra_predicates: &[syn::WherePredicate],
    ) -> (TokenStream, TokenStream) {
        return header_of(
            self.external_generics(),
            extra_parameters,
            extra_predicates,
        );
    }

    pub(crate) fn external_generics(&self) -> Generics {
        let mut generics = self.generics.clone();
        TargetSelf(self.ty()).visit_generics_mut(&mut generics);
        return generics;
    }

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
        let mut path: syn::ExprPath = parse_quote! { #path };
        TargetSelf(self.ty()).visit_expr_path_mut(&mut path);
        return quote! { #path };
    }

    pub(crate) fn external_type(
        &self,
        ty: &Type,
    ) -> TokenStream {
        let mut ty = ty.clone();
        TargetSelf(self.ty()).visit_type_mut(&mut ty);
        return quote! { #ty };
    }

    pub(crate) fn operator_output(
        &self,
        configuration: &Produce,
        external: bool,
        failure: Option<&TokenStream>,
    ) -> OperatorOutput {
        let (ty, conversion) = match configuration {
            Produce::Wrapper(_) if external => (self.ty(), None),
            Produce::Wrapper(_) => (quote! { Self }, None),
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
        return OperatorOutput::of(
            configuration,
            ty,
            conversion,
            failure.cloned(),
        );
    }

    pub(crate) fn is_target(
        &self,
        path: &Path,
    ) -> bool {
        return path.is_ident("Self")
            || path.to_token_stream().to_string() == self.ty().to_string();
    }

    pub(crate) fn layout_assertion(&self) -> Ident {
        return generated("LAYOUT_ASSERT");
    }

    /// The carrier as an expression path, before every private helper
    /// (`zz_carrier::path_of`).
    pub(crate) fn items(&self) -> TokenStream {
        let name = Names::<IntegralName>::default()
            .resolve(self.ident.clone())
            .get(IntegralName::Items);
        return path_of(&name, &self.external_generics());
    }

    /// `Self` built from `raw`, which validation accepted or a proof showed
    /// valid. `NonZero` storage still rejects zero with a panic, with the
    /// literal `zero`.
    pub(crate) fn construct(
        &self,
        storage: &StoragePlan,
        raw: TokenStream,
        zero: &str,
    ) -> TokenStream {
        return self.construct_storage(storage.storage_expression(raw, zero));
    }

    /// `Self` holding `storage`, an expression of the field's type.
    fn construct_storage(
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

/// `generics` extended with `extra_parameters` (lifetimes join the
/// lifetimes, the rest go last) and `extra_predicates`, as an impl's
/// parameters and where clause.
fn header_of(
    mut generics: Generics,
    extra_parameters: &[GenericParam],
    extra_predicates: &[syn::WherePredicate],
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

struct TargetSelf(TokenStream);

impl syn::visit_mut::VisitMut for TargetSelf {
    fn visit_expr_path_mut(
        &mut self,
        path: &mut syn::ExprPath,
    ) {
        syn::visit_mut::visit_expr_path_mut(self, path);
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
        path: &mut syn::TypePath,
    ) {
        syn::visit_mut::visit_type_path_mut(self, path);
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

/// The integral friend protocol's trait names and conversion, from the names
/// table; under `with = rt` the runtime's traits, under the token.
pub(crate) struct FriendTraits {
    seal: Ident,
    make: Ident,
    math: Ident,
    bit: Ident,
    rel: Ident,
    within: Ident,
    rescale: Ident,
    conversion: Ident,
    arguments: TokenStream,
    /// `<T as Seal…>::conv_…` or `Seal…::conv_…`.
    conversion_path: TokenStream,
    /// The runtime's traits (`with = rt`), and the target they name.
    runtime: Option<(RuntimeProtocol, TokenStream)>,
}

impl FriendTraits {
    fn new(
        names: &ResolvedNames<IntegralName>,
        arguments: TokenStream,
        rhs_ty: &Ident,
        has_generics: bool,
        runtime: Option<(RuntimeProtocol, TokenStream)>,
    ) -> Self {
        let (seal, conversion, conversion_path) = match &runtime {
            Some((protocol, ty)) => {
                let seal = protocol.path("Seal", ty);
                (
                    names.get(IntegralName::SealTrait),
                    Ident::new("conversion", Span::call_site()),
                    quote! { <#rhs_ty as #seal>::conversion },
                )
            }
            None => {
                let seal = names.get(IntegralName::SealTrait);
                let conversion = names.get(IntegralName::Conversion);
                let path = match has_generics {
                    true => {
                        quote! { <#rhs_ty as #seal #arguments>::#conversion }
                    }
                    false => quote! { #seal #arguments::#conversion },
                };
                (seal, conversion, path)
            }
        };
        return Self {
            make: names.get(IntegralName::MakeTrait),
            math: names.get(IntegralName::MathTrait),
            bit: names.get(IntegralName::BitTrait),
            rel: names.get(IntegralName::RelTrait),
            within: names.get(IntegralName::WithinTrait),
            rescale: names.get(IntegralName::RescaleTrait),
            seal,
            conversion,
            arguments,
            conversion_path,
            runtime,
        };
    }

    pub(crate) fn seal(&self) -> &Ident {
        return &self.seal;
    }

    /// The runtime protocol under `with = rt`.
    pub(crate) fn runtime(&self) -> Option<&RuntimeProtocol> {
        return self.runtime.as_ref().map(|(it, _)| it);
    }

    /// The runtime's trait `name` for the target under the token.
    pub(crate) fn runtime_path(
        &self,
        name: &str,
    ) -> Option<TokenStream> {
        return self.runtime.as_ref().map(|(protocol, ty)| {
            return protocol.path(name, ty);
        });
    }

    /// The seal with its arguments: `#seal #arguments`, or the runtime's.
    pub(crate) fn seal_with_arguments(&self) -> TokenStream {
        if let Some(path) = self.runtime_path("Seal") {
            return path;
        }
        let seal = &self.seal;
        let arguments = &self.arguments;
        return quote! { #seal #arguments };
    }

    /// The seal's conversion method.
    pub(crate) fn conversion(&self) -> &Ident {
        return &self.conversion;
    }

    /// The path that converts a friend: `<T as Seal…>::conv_…` or
    /// `Seal…::conv_…`.
    pub(crate) fn conversion_path(&self) -> &TokenStream {
        return &self.conversion_path;
    }

    /// The protocol trait of `capability`. `Within`'s is declared only
    /// where `Make` reports failure.
    pub(crate) fn of(
        &self,
        capability: Capability,
    ) -> &Ident {
        return match capability {
            Capability::Make => &self.make,
            Capability::Math => &self.math,
            Capability::Bit => &self.bit,
            Capability::Rel => &self.rel,
            Capability::Within => &self.within,
            Capability::Rescale => &self.rescale,
        };
    }

    /// `#trait #arguments` for `capability`'s protocol trait, or the
    /// runtime's.
    pub(crate) fn bound(
        &self,
        capability: Capability,
    ) -> TokenStream {
        if let Some(path) =
            self.runtime_path(RuntimeProtocol::capability_trait(capability))
        {
            return path;
        }
        let name = self.of(capability);
        let arguments = &self.arguments;
        return quote! { #name #arguments };
    }

    /// What `try_of` bounds on: `Make`, or the runtime's `TryMake`.
    pub(crate) fn try_bound(&self) -> TokenStream {
        return self
            .runtime_path("TryMake")
            .unwrap_or_else(|| self.bound(Capability::Make));
    }
}

pub(crate) struct Ctx {
    pub(crate) cfg: Box<Cfg>,
    pub(crate) names: ResolvedNames<IntegralName>,
    pub(crate) friends: FriendTraits,
    pub(crate) ty: TokenStream,
    pub(crate) impl_generics: TokenStream,
    pub(crate) where_clause: TokenStream,
    pub(crate) rhs_ty: Ident,
    /// Whether the checks that run in release builds inline the validation
    /// (`Maker::validation`) rather than call `is_valid`
    /// (`Maker::validate`): while it is small, with its bindings reserved
    /// (`zz_lib::inlines_validation`).
    pub(crate) inline_validation: bool,
    /// `Self::raw`, through which generated code reads the value.
    pub(crate) raw_fn: Path,
    /// The carrier as an expression path, before every private helper
    /// (`zz_carrier::path_of`).
    pub(crate) items: TokenStream,
    /// The carrier's `or_panic`.
    pub(crate) fp_or_panic: Path,
    /// The error a failing operator passes on in its `Result` where it may
    /// not panic (`checked`): `Option<Raw>`, or the enum
    /// of `error = Name`.
    pub(crate) failure: Option<TokenStream>,
    /// The type's failure messages.
    pub(crate) messages: Messages,
    /// `error = Name`: the generated error enum.
    pub(crate) error: Option<Ident>,
}

impl Ctx {
    fn new(
        target: &IntegralTarget,
        cfg: Box<Cfg>,
        storage: &StoragePlan,
        el: Num,
    ) -> Self {
        let mut names = Names::<IntegralName>::default();
        if let Some(name) = cfg.wide.error.named() {
            names.choose(IntegralName::Error, name.clone());
        }
        let names = names.resolve(target.ident.clone());
        let error = cfg
            .wide
            .error
            .named()
            .map(|_| names.get(IntegralName::Error));
        let ty = target.ty();
        let (impl_generics, where_clause) = target.impl_header(&[], &[]);
        let arguments = target.arguments();
        let items = target.items();
        let or_panic = names.get(IntegralName::OrPanic);
        let fp_or_panic = parse_quote! { #items::#or_panic };
        let raw = names.get(IntegralName::RawFn);
        let raw_fn = parse_quote! { Self::#raw };
        let rhs_ty = generated("__T");
        let runtime = cfg.rt.clone().map(|rt| {
            let protocol = RuntimeProtocol {
                rt,
                token: names.get(IntegralName::Token),
            };
            return (protocol, ty.clone());
        });
        let friends = FriendTraits::new(
            &names,
            arguments,
            &rhs_ty,
            target.has_generics(),
            runtime,
        );
        let inline_validation = {
            let _reserve = Emission::reserve();
            inlines_validation(
                &cfg.validation.emit(&quote! { __value }).to_token_stream(),
            )
        };
        let failure = match translate(true, cfg.wide.panic_at, false) {
            Some(Translation::Pass) => Some(match &error {
                Some(error) => quote! { #error },
                None => quote! { ::core::option::Option<#el> },
            }),
            Some(Translation::Unwrap) | None => None,
        };
        let messages = cfg.messages(&target.ident, storage.raw);

        return Self {
            cfg,
            names,
            friends,
            ty,
            impl_generics,
            where_clause,
            rhs_ty,
            inline_validation,
            raw_fn,
            items,
            fp_or_panic,
            failure,
            messages,
            error,
        };
    }
}

pub(crate) struct Maker {
    pub(crate) num: Num,
    pub(crate) storage: StoragePlan,
    /// The raw type, as generated code names it.
    pub(crate) el: Num,
    pub(crate) target: IntegralTarget,
    pub(crate) ctx: Ctx,
    /// Exact casts, shared by `From`, `TryFrom` and the named methods.
    pub(crate) casts: Conversions,
    pub(crate) conditional_make: BTreeMap<Num, TokenStream>,
    /// The `Within` friends and how each is proven.
    pub(crate) within: Vec<(Friend, WithinProof)>,
    /// The `Rescale` friends, numbered by position.
    pub(crate) rescale: Vec<Friend>,
    /// The hull saturating arithmetic clamps into at each pointer width;
    /// `None` where no slot saturates or there is no domain.
    pub(crate) saturation: Option<[(Int, Int); Width::COUNT]>,
    /// The hull `Step` stops at at each pointer width; `None` without the
    /// `step` profile or without a domain.
    pub(crate) step_hulls: Option<[(Int, Int); Width::COUNT]>,
    /// The closure proofs already run.
    pub(crate) proofs: ProofMemo,
    /// The slot plans already made, by slot (`Maker::slot_plan`).
    pub(crate) plans: crate::integral::compute::PlanMemo,
    /// The `prove` entries rustc proves by enumeration.
    pub(crate) enumerations: Vec<Enumeration>,
    /// The carrier and its handle (ADR 0026).
    pub(crate) carrier: Carrier,
}

impl Maker {
    fn new_target(
        target: IntegralTarget,
        cfg: Box<Cfg>,
        storage: StoragePlan,
    ) -> syn::Result<Self> {
        cfg.check_denied()?;
        let el = storage.raw;
        let ctx = Ctx::new(&target, cfg, &storage, el);
        let carrier = Carrier::new(
            ctx.names.get(IntegralName::Items),
            ctx.names.get(IntegralName::Handle),
            target.ident.clone(),
            target.external_generics(),
        );
        let mut this = Self {
            num: storage.raw,
            storage,
            el,
            target,
            casts: Self::plan_casts(el, &ctx.cfg),
            ctx,
            conditional_make: BTreeMap::new(),
            within: Vec::new(),
            rescale: Vec::new(),
            saturation: None,
            step_hulls: None,
            proofs: ProofMemo::default(),
            plans: Default::default(),
            enumerations: Vec::new(),
            carrier,
        };

        this.fix_friendship()?;
        this.ctx.cfg.settle_slots(this.target.has_generics())?;
        this.within = this.plan_within()?;
        this.rescale = this.plan_rescale()?;
        this.saturation = this.plan_saturation()?;
        this.step_hulls = this.plan_step()?;
        this.check_typekin_targets()?;
        this.enumerations = this.plan_enumerations();

        return Ok(this);
    }

    /// The validation of `__value`, written under the setting in force.
    pub(crate) fn validation(&self) -> TokenStream {
        return self
            .ctx
            .cfg
            .validation
            .emit(&quote! { __value })
            .to_token_stream();
    }

    /// The raw value `self` holds, written under the setting in force.
    pub(crate) fn self_raw(&self) -> TokenStream {
        return self.storage.extract(quote! { self.0 });
    }

    /// The translation of a form whose output is fixed and whose value may
    /// be invalid (a friend's, a closure's): `None` where that may not
    /// panic, so the form is not generated.
    pub(crate) fn fixed_form(&self) -> Option<Translation> {
        return translate(true, self.ctx.cfg.wide.panic_at, true);
    }

    /// Whether a constructor that validates a raw value and panics on an
    /// invalid one can panic (`or_panic`, `result_or_panic`, `map`):
    /// there is validation to fail, or the storage tests for zero. Without
    /// either it just constructs.
    pub(crate) fn validation_panics(&self) -> bool {
        return self.ctx.cfg.validation.has_validation()
            || self.storage.write_panics();
    }

    /// `#[track_caller]` for a function that builds `Self` and has no
    /// panic of its own: only the storage's write test can panic.
    pub(crate) fn track_write(&self) -> Option<TokenStream> {
        return FnAttrs::of(self.storage.write_panics(), Output::Unmarked)
            .track_caller;
    }

    /// Whether a constructor that validates a raw value and returns an
    /// invalid one as `Err` (`try_make`, `try_map`, `or_err`) can panic:
    /// only in the storage's write test, and not where the storage refuses
    /// the value into validation's rejection (`StoragePlan::refusable`).
    pub(crate) fn rejecting_write_panics(&self) -> bool {
        let refused =
            self.storage.refuses() && self.ctx.cfg.validation.has_validation();
        return self.storage.write_panics() && !refused;
    }

    /// `#[track_caller]` for a constructor that returns an invalid value
    /// as `Err` and has no panic of its own (`rejecting_write_panics`).
    pub(crate) fn track_rejecting_write(&self) -> Option<TokenStream> {
        return FnAttrs::of(self.rejecting_write_panics(), Output::Unmarked)
            .track_caller;
    }

    /// The error in a form's output: `Option<Raw>` when its body `fails`
    /// and `translation` passes the `Result` on.
    pub(crate) fn passed_failure(
        &self,
        fails: bool,
        translation: Translation,
    ) -> Option<&TokenStream> {
        return match (translation, fails) {
            (Translation::Pass, true) => self.ctx.failure.as_ref(),
            (Translation::Pass, false) | (Translation::Unwrap, _) => None,
        };
    }

    /// What `slot`'s operator outputs: its produced type, in a `Result`
    /// when the body's failure is passed on. `external`: named outside an
    /// impl of the target, where `Self` is another type.
    pub(crate) fn output_of(
        &self,
        slot: &Slot,
        external: bool,
        fails: bool,
        translation: Translation,
    ) -> OperatorOutput {
        return self.target.operator_output(
            &slot.produce,
            external,
            self.passed_failure(fails, translation),
        );
    }

    /// How a computed raw result becomes `Self`. A failure that panics
    /// does so in `or_panic`; one that is passed on comes from `or_err`.
    /// A result that cannot fail skips validation through `proven` where
    /// the type has it, and is built directly otherwise (the shape of a
    /// float's domain proves it). An unvalidated type has only
    /// `or_panic`, which just constructs.
    pub(crate) fn constructor(
        &self,
        fails: bool,
        translation: Translation,
    ) -> Constructor {
        let or_panic = self.ctx.fp_or_panic.clone();
        return self.constructor_through(or_panic, fails, translation);
    }

    /// `constructor` for a named form (a forward, `Sum`, `Product`): its
    /// failure panics in `result_or_panic`, which is also what an
    /// unvalidated type constructs through.
    pub(crate) fn result_constructor(
        &self,
        fails: bool,
        translation: Translation,
    ) -> Constructor {
        let items = &self.ctx.items;
        let result_or_panic = parse_quote! { #items::result_or_panic };
        return self.constructor_through(result_or_panic, fails, translation);
    }

    /// `constructor`, `panicking` being the constructor a failure panics
    /// in.
    fn constructor_through(
        &self,
        panicking: Path,
        fails: bool,
        translation: Translation,
    ) -> Constructor {
        return match (translation, fails) {
            (Translation::Unwrap, _) => Constructor::Panicking(panicking),
            (Translation::Pass, true) => {
                let (items, or_err) =
                    (&self.ctx.items, self.ctx.names.get(IntegralName::OrErr));
                Constructor::Reporting(parse_quote! { #items::#or_err })
            }
            (Translation::Pass, false) => {
                if !self.ctx.cfg.validation.has_validation() {
                    Constructor::Unvalidated(panicking)
                }
                else if self.has_proven() {
                    let (items, proven) = (
                        &self.ctx.items,
                        self.ctx.names.get(IntegralName::ProvenFn),
                    );
                    Constructor::Proven(parse_quote! { #items::#proven })
                }
                else {
                    Constructor::Direct
                }
            }
        };
    }

    /// `value`, a computed raw result, as `Self` (or as `or_err`'s
    /// `Result`): through `constructor`, or built directly.
    pub(crate) fn constructed(
        &self,
        fails: bool,
        translation: Translation,
        value: TokenStream,
    ) -> TokenStream {
        return self.built(self.constructor(fails, translation), value);
    }

    /// `constructed` for a named form: through `result_constructor`.
    pub(crate) fn result_constructed(
        &self,
        fails: bool,
        translation: Translation,
        value: TokenStream,
    ) -> TokenStream {
        return self.built(self.result_constructor(fails, translation), value);
    }

    /// `value` built as `construction` says.
    fn built(
        &self,
        construction: Constructor,
        value: TokenStream,
    ) -> TokenStream {
        return match construction {
            Constructor::Panicking(path)
            | Constructor::Reporting(path)
            | Constructor::Unvalidated(path)
            | Constructor::Proven(path) => quote! { #path(#value) },
            Constructor::Direct => self.construct_self(value),
        };
    }

    /// `#konst impl<..> #path for Ty where .. { #body }`, `const` under
    /// `is_konst`.
    pub(crate) fn impl_trait(
        &self,
        is_konst: bool,
        path: TokenStream,
        body: TokenStream,
    ) -> TokenStream {
        let mut stream = TokenStream::new();
        self.append_trait(is_konst, path, body, &mut stream);
        return stream;
    }

    /// Write one impl directly into a group of trait impls.
    pub(crate) fn append_trait(
        &self,
        is_konst: bool,
        path: TokenStream,
        body: TokenStream,
        out: &mut TokenStream,
    ) {
        self.append_trait_with(is_konst, &[], &[], path, body, out);
    }

    /// `append_trait` over the target's generics extended with `parameters`
    /// (lifetimes join the lifetimes, the rest go last) and `predicates`.
    pub(crate) fn append_trait_with(
        &self,
        is_konst: bool,
        parameters: &[GenericParam],
        predicates: &[syn::WherePredicate],
        path: TokenStream,
        body: TokenStream,
        out: &mut TokenStream,
    ) {
        let ty = &self.ctx.ty;
        let extended;
        let (impl_generics, where_clause) = match (parameters, predicates) {
            ([], []) => (&self.ctx.impl_generics, &self.ctx.where_clause),
            _ => {
                extended = self.target.impl_header(parameters, predicates);
                (&extended.0, &extended.1)
            }
        };
        let konst = Konst::konst(is_konst);
        quote_into! { out =>
            #konst impl #impl_generics #path for #ty #where_clause {
                #body
            }
        };
    }

    /// `Self` built from a validated `raw` value.
    pub(crate) fn construct_self(
        &self,
        raw: TokenStream,
    ) -> TokenStream {
        return self.target.construct(
            &self.storage,
            raw,
            &self.ctx.messages.panic(self.storage.unstorable()),
        );
    }

    /// The literal a `failure` of this type panics with.
    pub(crate) fn message(
        &self,
        failure: Failure,
    ) -> String {
        return self.ctx.messages.panic(failure);
    }

    /// The error of `try_make`, `try_map` and `try_of`: the rejected raw
    /// value, or the enum of `error = Name`.
    pub(crate) fn rejection(&self) -> TokenStream {
        let el = &self.el;
        return match &self.ctx.error {
            Some(error) => quote! { #error },
            None => quote! { #el },
        };
    }

    /// `rejection`'s value for the rejected raw `raw`.
    pub(crate) fn rejected(
        &self,
        raw: TokenStream,
    ) -> TokenStream {
        return match &self.ctx.error {
            Some(error) => quote! { #error::Invalid(#raw) },
            None => raw,
        };
    }

    /// The error of an operation that has no result (overflow, division by
    /// zero) where failures are passed on: `None`, or the enum's
    /// `Arithmetic`.
    pub(crate) fn no_result(&self) -> TokenStream {
        return match &self.ctx.error {
            Some(error) => quote! { #error::Arithmetic },
            None => quote! { ::core::option::Option::None },
        };
    }

    /// The statements ending a constructor's body: the raw value named
    /// `raw` checked as `check` says, then `Self` built from it, else
    /// `on_invalid`. A check that runs only in debug builds calls
    /// `is_valid`; one that runs in every build, `validate`.
    pub(crate) fn construction(
        &self,
        raw: TokenStream,
        check: Check,
        on_invalid: OnInvalid,
    ) -> TokenStream {
        let validation = match check {
            Check::Validate => self.validate(&raw),
            Check::Guarded(_) | Check::DebugOnly(_) => self.validate_call(&raw),
        };
        return self.construction_by(validation, raw, check, on_invalid);
    }

    /// `(Self, second)` from `raw`, a value clamped into the domain, built
    /// as `make_clamped` builds it: checked only in debug builds.
    pub(crate) fn construction_paired(
        &self,
        raw: TokenStream,
        second: TokenStream,
    ) -> TokenStream {
        let force = self.forced_proofs();
        let validation = self.validate_call(&raw);
        let built = self.construct_self(raw);
        let body = validation.construct(
            Check::DebugOnly(CLAMP_VIOLATED),
            OnInvalid::Panic(CLAMP_VIOLATED.to_string()),
            quote! { (#built, #second) },
        );
        return quote! { #force #body };
    }

    /// The type's validation of `raw` where it runs in release builds: the
    /// condition itself (`ValidationCfg::emit`) while it is small, else a
    /// call of `is_valid` (`validate_call`). A bool-returning call costs
    /// optimized code (LLVM folds the condition's short circuits into
    /// selects), so only a condition whose copies cost more is shared.
    pub(crate) fn validate(
        &self,
        raw: &TokenStream,
    ) -> Validation {
        if self.ctx.inline_validation {
            return self.ctx.cfg.validation.emit(raw);
        }
        return self.validate_call(raw);
    }

    /// The type's validation of `raw` as one call of `is_valid`
    /// (`make_is_valid`), nothing to check without validation: where it
    /// never runs in release builds (`debug_assert!`s) or only in constant
    /// evaluation, and where `validate` shares it.
    pub(crate) fn validate_call(
        &self,
        raw: &TokenStream,
    ) -> Validation {
        let (items, is_valid) =
            (&self.ctx.items, self.ctx.names.get(IntegralName::IsValidFn));
        return self
            .ctx
            .cfg
            .validation
            .emit_call(&quote! { #items::#is_valid }, raw);
    }

    /// A constructor named `name` that a proof spares validation
    /// (`proven`, `within`, `rescaled`): debug builds still check it and
    /// panic with `violated`, the proof's "typekin … violated" message.
    /// `konst` makes it `const`.
    pub(crate) fn debug_checked_constructor(
        &self,
        name: &Ident,
        violated: &'static str,
        konst: bool,
    ) -> TokenStream {
        let el = &self.el;
        let body = self.construction(
            quote! { __raw },
            Check::DebugOnly(violated),
            OnInvalid::Panic(violated.to_string()),
        );
        let konst = Konst::konst(konst);
        let track_caller = self.track_write();
        return quote! {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(__raw: #el) -> Self {
                #body
            }
        };
    }

    /// `construction`, checking `validation` in place of the type's own:
    /// a `typekin` friend's, which skips what its domain implies. Where the
    /// storage may refuse the value (`StoragePlan::refusable`) and the
    /// check runs in every build, the refusal fails as `on_invalid` says,
    /// with the values validation rejects. A generic type's `refine` proof
    /// and closure enumerations are forced here (`forced_proofs`).
    pub(crate) fn construction_by(
        &self,
        validation: Validation,
        raw: TokenStream,
        check: Check,
        on_invalid: OnInvalid,
    ) -> TokenStream {
        let force = self.forced_proofs();
        if let (Check::Validate, Some(stored)) =
            (&check, self.storage.refusable(&raw))
            && validation.checks()
        {
            let constructed = self.target.construct_storage(quote! { __value });
            let body =
                validation.construct_stored(on_invalid, stored, constructed);
            return quote! { #force #body };
        }
        let body =
            validation.construct(check, on_invalid, self.construct_self(raw));
        return quote! { #force #body };
    }

    /// The integer value type, for integer-only emitters (their flags are
    /// off for floats).
    pub(crate) fn repr(&self) -> N {
        return self
            .num
            .int()
            .expect("integer-only emitter on a float type");
    }

    fn cast_enabled(
        cfg: &Cfg,
        target: Num,
    ) -> bool {
        return matches!(target, Num::Int(_))
            || cfg.flags.has(IntegralFlag::IntoFloat);
    }

    /// Primitive conversion targets: lossless ones with `safe`, lossy ones
    /// without (`lossless`); `f32` and `f64` only with `into_float`.
    pub(crate) fn cast_targets(
        &self,
        safe: bool,
    ) -> impl Iterator<Item = (Num, TokenStream)> + '_ {
        return Num::items().filter_map(move |target| {
            if !Self::cast_enabled(&self.ctx.cfg, target) {
                return None;
            }
            let cfg = pointer_width_cfg(|width| {
                return self.casts.has(target, width) == safe;
            })?;
            Some((target, cfg))
        });
    }

    /// Decide exactness once, even when only the fallible group needs it
    /// (its exact targets have a `try_into_*` that always returns `Ok`).
    fn plan_casts(
        raw: Num,
        cfg: &Cfg,
    ) -> Conversions {
        if !cfg.flags.has(IntegralFlag::Into)
            && !cfg.flags.has(IntegralFlag::TryInto)
        {
            return Conversions::NONE;
        }
        let held = Self::held(raw, cfg);
        return Conversions::new(|target, width| {
            return Self::cast_enabled(cfg, target)
                && Self::lossless(raw, &held, target, width);
        });
    }

    fn lossless(
        raw: Num,
        held: &[Option<(Int, Int)>; Width::COUNT],
        target: Num,
        width: Width,
    ) -> bool {
        if raw.can_safe_cast_to(target, width) {
            return true;
        }
        let Some((lo, hi)) = held[width.index()]
        else {
            return false;
        };
        return match target {
            Num::Int(it) => {
                it.at(width).contains(lo) && it.at(width).contains(hi)
            }
            Num::Float(float) => {
                let exact = 1u128 << float.mantissa_digits();
                lo.magnitude() <= exact && hi.magnitude() <= exact
            }
        };
    }

    /// The least and the greatest value an integer wrapper can hold at each
    /// width, from its API domain: `None` where the wrapper does not own its
    /// value field (`Cfg::owns_value`: any raw value can be stored), without
    /// a domain, or where the domain has no form. `valid` callbacks only
    /// reject more, so the domain's bounds hold beside them, and so does
    /// `refine` (ADR 0006): the generated conversions are API and do not
    /// follow it.
    fn held(
        raw: Num,
        cfg: &Cfg,
    ) -> [Option<(Int, Int)>; Width::COUNT] {
        return Width::ALL.map(|width| {
            if !cfg.owns_value() || raw.int().is_none() {
                return None;
            }
            let domain = cfg.validation.api_resolved()?;
            return domain.values(width).ok()?.hull();
        });
    }

    /// The checks and constants that are neither a trait nor an impl of
    /// one: the layout and `Rel` friend assertions, and the `Within` and
    /// `Rescale` proof machinery.
    fn ekran_declarations(&self) -> TokenStream {
        return [
            self.make_assertions(),
            self.ekran_within(),
            self.ekran_rescale(),
        ]
        .into_iter()
        .collect();
    }

    /// The inherent items: the `core` constants and forwards in their impl
    /// blocks, the block of the rest of the API and the handle, the
    /// carrier's published and private items, and the bit-access block.
    fn ekran_items(
        &self,
        domain_consts: Option<&DomainConsts>,
        try_make_friend: TokenStream,
        mut helpers: OptionHelpers,
        impls: &mut TokenStream,
    ) -> syn::Result<TokenStream> {
        let core_bits = self.make_core_bits();
        let forwards = self.make_forwards(&mut helpers, impls);
        let domain_consts = self.make_domain_consts(domain_consts);
        let first = self.make_first()?;
        let make_clamped = self.make_make_clamped();
        let from_f64_clamped = self.make_from_f64_clamped();
        let items = [
            self.make_fn_conv_of(),
            self.make_rescale(),
            self.make_fn_make(),
            self.make_fn_raw(),
            self.make_fn_conv_into(),
            self.make_map(),
            self.make_fn_conv_try_into_lossless(),
            self.make_fn_conv_try_into_lossy(),
            self.make_precedes(),
            domain_consts,
            first,
            self.make_counter(),
            make_clamped,
            from_f64_clamped,
            self.make_fn_make_try(),
            self.carrier.handle(),
        ];
        let private = [
            self.make_is_valid(),
            self.make_or_panic(),
            self.make_or_err(),
            try_make_friend,
            self.make_proven(),
            self.make_within(),
            self.make_rescaled(),
            self.make_typekin_friends(),
            self.make_within_proofs(),
            self.make_within_check(),
            self.make_refine_proof(),
            self.make_closure_proofs(),
            self.make_rescale_hulls(),
            self.forward_items(helpers),
        ];
        let bit_access = self.ekran_bit_access_items();

        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        let published = self.make_within_source();
        let private = self.carrier.body(quote! { #(#private)* });
        let carrier = self.carrier.items(quote! { #published #private });
        return Ok(quote! {
            #core_bits
            #forwards

            impl #impl_generics #ty #where_clause {
                #(#items)*
            }

            #carrier

            #bit_access
        });
    }

    /// The carrier's declaration, beside the item in the hidden module.
    pub(crate) fn ekran_carrier(&self) -> TokenStream {
        return self.carrier.declaration();
    }

    /// The trait impls. The operators follow `OPS`, each row's slots and
    /// each slot's forms.
    fn ekran_impls(
        &self,
        domain_consts: Option<&DomainConsts>,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        return [
            self.make_as_ref(),
            self.make_from_str(),
            self.make_serde(),
            self.make_cast_impls(true),
            self.make_cast_impls(false),
            self.make_range(),
            self.make_debug(),
            self.make_default(),
            self.make_hash(),
            self.make_eq(),
            self.make_ord(),
            self.make_operators(helpers),
            self.make_fmt(),
            self.make_partial_eq(),
            self.make_partial_ord(),
            self.make_primitive_comparisons(),
            self.make_fmt_exp(),
            self.make_iterator_folds(),
            self.make_rt(),
            self.make_rt_bounded(domain_consts),
            self.make_rt_forwards(helpers),
            self.make_rt_counter(),
        ]
        .into_iter()
        .collect();
    }

    /// Append one line after the caller's documentation on validated types.
    fn type_docs(&self) -> Option<syn::Attribute> {
        let domain = self.ctx.cfg.validation.summary()?;
        let storage = self.storage.layout_doc();
        let doc = format!("\n\ndomain = {domain}, storage = {storage}");
        return Some(parse_quote! { #[doc = #doc] });
    }

    /// Everything generated after the annotated item but its error types,
    /// by section: declarations, protocol traits, inherent items, trait
    /// impls. `visibility` is that of items beside the annotated one.
    pub(crate) fn ekran(
        &self,
        visibility: &Visibility,
    ) -> syn::Result<TokenStream> {
        self.check_prove()?;
        let domain_consts = self.domain_consts()?;
        let declarations = self.ekran_declarations();
        let (protocol, try_make_friend) = self.ekran_friendship(visibility);
        // Emit the impl bodies first: their proof overrides can call either
        // Option helper. Keep the helper definitions on the carrier.
        let mut helpers = OptionHelpers::default();
        let mut impls = self.ekran_impls(domain_consts.as_ref(), &mut helpers);
        let items = self.ekran_items(
            domain_consts.as_ref(),
            try_make_friend,
            helpers,
            &mut impls,
        )?;

        return Ok(quote! {
            #declarations

            #protocol

            #items

            #impls
        });
    }
}
