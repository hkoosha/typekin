use std::cell::Cell;
use std::collections::{
    BTreeMap,
    BTreeSet,
};
use std::fmt::Debug;

use proc_macro2::{
    Ident,
    Literal,
    Span,
    TokenStream,
};
use quote::{
    ToTokens,
    format_ident,
    quote,
};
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
    IntegralFlag,
    IntegralName,
    Kind,
    PanicAt,
    Translation,
    translate,
};
use crate::integral::conv::{
    OperatorOutput,
    Produce,
};
use crate::integral::items::CLAMP_VIOLATED;
use crate::integral::profile::Slot;
use crate::integral::proof::{
    ProofMemo,
    Proving,
};
use crate::integral::within::WithinProof;
use crate::zmachinery::rt::base::DomainConsts;
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
};
use crate::zmachinery::zz_hide::Envelope;
use crate::zmachinery::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    ItemAttr,
    Konst,
    LINT_ATTRIBUTES,
    Messages,
    NUMERIC_LINTS,
    Named as _,
    OnInvalid,
    Output,
    StdTrait,
    Validation,
    check_attributes,
    derive_attr,
    lint_scope,
    repr_transparent,
    take_derive,
};
use crate::zmachinery::zz_names::{
    Names,
    ResolvedNames,
};
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    Int,
    N,
    Num,
    Width,
    by_width,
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
    let target = IntegralTarget::new(item.ident.clone(), item.generics.clone());
    let attributes = declaration_attributes(&attr, &target);
    let field = value_field(&item)?;
    let (raw, el) = value_type(attr.kind, field)?;
    let field_visibility = field.vis.clone();
    attr.settle(raw, target.has_generics())?;
    attr.settle_version(raw, &field.ty)?;
    let storage = storage_plan(&mut attr, &target, raw, &field_visibility)?;
    value_privacy(&mut attr, &target, &storage, &field_visibility)?;
    check_attributes(&item, &LINT_ATTRIBUTES, &ITEM_ATTRS, attr.flags)?;
    let storage_enum = storage.declaration(
        &attr.wide.konst.derive(quote! { ::core::clone::Clone }),
        &attr
            .derive_partial_eq(false)
            .unwrap_or_else(|| derive_attr(quote! { ::core::cmp::PartialEq })),
    );

    let mut envelope = Envelope::new(&attr.hide_in, &item, &item.vis);
    envelope.prepare(&mut item, attr.tree.as_ref())?;
    rewrite_value_field(&mut item, &target, &storage);

    let (impl_generics, where_clause) = target.impl_header(&[], &[]);
    let target_ty = target.ty();
    let manual_copy_clone = manual_copy_clone(&attr, &target);
    let markers = &target.const_markers;
    let const_markers = quote! { #(#markers)* };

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
    let lit_guard = lit
        .as_ref()
        .map(|lit| lit.guard(&impl_generics, &target_ty, &where_clause));
    let lit_definition = lit.as_ref().map(|lit| envelope.lit_definition(lit));

    let maker = Maker::new_target(target, el, attr, storage)?;
    item.attrs.extend(maker.type_docs());
    let expansion = maker.expansion(&envelope.beside())?;
    for name in expansion.error_names {
        envelope.export(envelope.declared().clone(), name);
    }
    let errors = expansion.errors;
    let scope = lint_scope(NUMERIC_LINTS, expansion.scoped);

    let implementation = quote::quote! {
        #const_markers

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
/// (`Cfg::derives_copy_clone`), and its structural `PartialEq`.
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
    let derive_eq = cfg.derive_partial_eq(target.has_generics());
    return quote! { #repr #derive_copy #derive_clone #derive_eq };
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

/// The primitive type of the value field and its identifier.
fn value_type(
    kind: Kind,
    field: &Field,
) -> syn::Result<(Num, Ident)> {
    let field_name = match &field.ty {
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
    let el = field_name.expect("a typed field has a name").clone();
    return Ok((raw, el));
}

/// The storage of the value: what `storage = narrow | pattern | niche`
/// asks for (`Cfg::settle_narrow_storage`, `settle_pattern_storage`,
/// `settle_niche_storage`), else enum storage where
/// `Cfg::settle_enum_storage` chooses it, else `NonZero` or the primitive,
/// inside `Wrapping` or not. Under `unsafe_code = allow` its writes skip
/// the safe test and its reads assume the domain's hull
/// (`Cfg::assumed_hull`) where the storage type does not state it.
fn storage_plan(
    cfg: &mut Cfg,
    target: &IntegralTarget,
    raw: Num,
    field_visibility: &Visibility,
) -> syn::Result<StoragePlan> {
    let private = is_private(field_visibility);
    let narrow = cfg.settle_narrow_storage(raw, private)?;
    let pattern = cfg.settle_pattern_storage(raw, private)?;
    let niche = cfg.settle_niche_storage(raw, private)?;
    let hull = cfg.settle_enum_storage(raw, private)?;
    let plan = match (narrow, pattern, niche, hull) {
        (Some(narrow), ..) => StoragePlan::narrow(raw, narrow),
        (_, Some(hull), ..) => StoragePlan::pattern(raw, hull),
        (_, _, Some(codes), _) => StoragePlan::niche(raw, codes),
        (_, _, _, Some(hull)) => {
            let names = Names::<IntegralName>::default()
                .resolve(target.ident.clone(), target.occupied_names.clone());
            let name = names.get(IntegralName::StorageEnum);
            StoragePlan::enumerated(raw, hull, name)
        }
        (None, None, None, None) => StoragePlan::new(
            raw,
            cfg.requires_non_zero_storage(),
            cfg.requires_wrapping_storage(),
        ),
    };
    let span = target.ident.span();
    if !cfg.unsafe_assuming(raw) {
        return Ok(match cfg.unsafe_local(raw) {
            true => plan.local(span),
            false => plan,
        });
    }
    let assumed = match plan.base {
        Base::Enum { .. } | Base::Pattern { .. } => None,
        Base::Plain | Base::NonZero | Base::Narrow(_) | Base::Niche(_) => {
            cfg.assumed_hull(raw, private)
        }
    };
    return Ok(plan.unchecked(assumed, span));
}

/// A field visible only in its own module.
fn is_private(visibility: &Visibility) -> bool {
    return match visibility {
        Visibility::Inherited => true,
        Visibility::Restricted(visibility) => visibility.path.is_ident("self"),
        Visibility::Public(_) => false,
    };
}

/// Rejects a visible value field where generics, storage rewriting or float
/// totality need it private; records the visibility on `cfg`.
fn value_privacy(
    cfg: &mut Cfg,
    target: &IntegralTarget,
    storage: &StoragePlan,
    field_visibility: &Visibility,
) -> syn::Result<()> {
    let private = is_private(field_visibility);
    if target.has_generics() && !private {
        return field_visibility
            .fail("generic integral types require a private value field");
    }
    if storage.rewrites_field() && !private {
        return field_visibility
            .fail("integral storage can only rewrite a private tuple field");
    }
    cfg.visible_value = !private;
    if cfg.kind == Kind::Float && !private {
        cfg.require_private_totality()?;
    }
    return Ok(());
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

/// `value` as an unsuffixed literal, negated where negative.
fn int_literal(value: Int) -> TokenStream {
    let magnitude = Literal::u128_unsuffixed(value.magnitude());
    return match value.is_negative() {
        true => quote! { -#magnitude },
        false => quote! { #magnitude },
    };
}

/// Whether `value` (an identifier) lies in `lo..=hi`: both compares joined
/// by a non-short-circuit `&`, which LLVM folds into one range compare,
/// where the branch of `&&` can stay a separate test.
fn hull_test(
    lo: Int,
    hi: Int,
    value: &TokenStream,
) -> TokenStream {
    let lo = int_literal(lo);
    let hi = int_literal(hi);
    return quote! { (#lo <= #value) & (#value <= #hi) };
}

/// Every value of `lo..=hi`, in order.
fn hull_members(
    lo: Int,
    hi: Int,
) -> Vec<Int> {
    return match (lo, hi) {
        (Int::NonNegative(lo), Int::NonNegative(hi)) => {
            (lo..=hi).map(Int::NonNegative).collect()
        }
        (Int::Negative(lo), Int::NonNegative(hi)) => (1..=lo)
            .rev()
            .map(Int::Negative)
            .chain((0..=hi).map(Int::NonNegative))
            .collect(),
        (Int::Negative(lo), Int::Negative(hi)) => {
            (hi..=lo).rev().map(Int::Negative).collect()
        }
        (Int::NonNegative(_), Int::Negative(_)) => Vec::new(),
    };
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
    let manual_copy =
        (cfg.flags.has(IntegralFlag::Copy) && manual).then(|| {
            quote! {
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

/// A wrapper's generated code after its item, for a caller that adds its
/// own: the error types of `error = Name`, which go beside the item where
/// callers can name them, their names, which `hide_in` re-exports, and the
/// rest, for the caller's lint scope.
#[derive(Debug, Default)]
pub(crate) struct Expansion {
    pub(crate) errors: TokenStream,
    pub(crate) error_names: Vec<Ident>,
    pub(crate) scoped: TokenStream,
}

/// The integral code of a type another family declares (a bitflag value
/// type, a packed record); `visibility` is that of its error types.
pub(crate) fn ekran_with(
    ty: Ident,
    el: Ident,
    mut cfg: Box<Cfg>,
    storage: StoragePlan,
    visibility: &Visibility,
) -> syn::Result<Expansion> {
    cfg.settle(storage.raw, false)?;
    return Maker::new_target(
        IntegralTarget::new(ty, Generics::default()),
        el,
        cfg,
        storage,
    )?
    .expansion(visibility);
}

pub(crate) struct IntegralTarget {
    pub(crate) ident: Ident,
    generics: Generics,
    phantom_types: Vec<TokenStream>,
    const_markers: Vec<TokenStream>,
    occupied_names: BTreeSet<String>,
}

impl IntegralTarget {
    fn new(
        ident: Ident,
        generics: Generics,
    ) -> Self {
        let mut this = Self {
            ident,
            occupied_names: Self::generic_names(&generics),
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

    /// The user's generic parameter identifiers, avoided by fresh names.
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
        let marker =
            self.fresh_ident(&format!("__Typekin{type_name}Const{index}"));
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
        let value = self.fresh_ident("VALUE");
        self.const_markers.push(quote! {
            #[doc(hidden)]
            struct #marker<const #value: #ty>;
        });
        return quote! { #marker<#name> };
    }

    fn uses_generic_names(
        &self,
        tokens: TokenStream,
    ) -> bool {
        return tokens.into_iter().any(|token| match token {
            proc_macro2::TokenTree::Ident(ident) => {
                ident == "Self"
                    || self.occupied_names.contains(&ident.to_string())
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
                let ty = match external {
                    true => self.external_type(target),
                    false => quote! { #target },
                };
                (ty, Some(self.qualify_path(conversion)))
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

    pub(crate) fn fresh_ident(
        &self,
        preferred: &str,
    ) -> Ident {
        let mut name = preferred.to_owned();
        if self.occupied_names.contains(&name) {
            name = format!("__Typekin{preferred}");
            while self.occupied_names.contains(&name) {
                name.push('_');
            }
        }
        return Ident::new(&name, Span::mixed_site());
    }

    pub(crate) fn fresh_lifetime(
        &self,
        preferred: &str,
    ) -> syn::Lifetime {
        let mut name = preferred.to_owned();
        if self.occupied_names.contains(&name) {
            name = format!("__typekin_{preferred}");
            while self.occupied_names.contains(&name) {
                name.push('_');
            }
        }
        return syn::Lifetime::new(&format!("'{name}"), Span::mixed_site());
    }

    pub(crate) fn layout_assertion(&self) -> Ident {
        return self.fresh_ident("__TYPEKIN_LAYOUT_ASSERT");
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
        let target = self.ty();
        let name = self.layout_assertion();
        let assertion = quote! { let () = <#target>::#name; };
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

/// What holds the raw value, inside `Wrapping` or not.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Base {
    /// The raw type itself.
    Plain,
    /// `::core::num::NonZero*`: zero cannot be stored.
    NonZero,
    /// The enum `name`, `#[repr(raw)]`, with one variant per value of
    /// `lo..=hi`: rustc and LLVM know the hull, and nothing outside it can
    /// be stored (ADR 0012).
    Enum { lo: Int, hi: Int, name: Ident },
    /// The narrower primitive `ty` of the raw type's signedness, which
    /// holds the hull (`storage = narrow`): `size_of` shrinks.
    Narrow(N),
    /// `::core::num::NonZero*` holding the raw value encoded per pointer
    /// width so that an excluded value lands on 0 (`storage = niche`, ADR
    /// 0034): `Option` takes that niche.
    Niche([Niche; Width::COUNT]),
    /// `pattern_type!(raw is lo..=hi)` (`storage = pattern`, U6 of ADR
    /// 0039): rustc and LLVM know the hull at any size.
    Pattern { lo: Int, hi: Int },
}

/// How niche storage encodes the raw value at one pointer width (ADR 0012):
/// the excluded value it moves onto 0 decides.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Niche {
    /// `!raw`: unsigned `MAX` or signed `-1` is excluded.
    Not,
    /// `raw ^ MIN`: signed `MIN` is excluded.
    Flip,
    /// `raw.wrapping_sub(e)`: the excluded `e`.
    Shift(Int),
}

impl Niche {
    /// The stored value of `raw` (`decode`: the raw value of the stored
    /// `raw`), both of the raw type `ty`.
    fn code(
        self,
        ty: &Ident,
        decode: bool,
    ) -> TokenStream {
        return match (self, decode) {
            (Self::Not, _) => quote! { !raw },
            (Self::Flip, _) => quote! { raw ^ #ty::MIN },
            (Self::Shift(excluded), false) => {
                let excluded = int_literal(excluded);
                quote! { raw.wrapping_sub(#excluded) }
            }
            (Self::Shift(excluded), true) => {
                let excluded = int_literal(excluded);
                quote! { raw.wrapping_add(#excluded) }
            }
        };
    }
}

/// How a wrapper stores its raw value. Every read of the field goes through
/// `extract`, every write through `storage_expression`.
#[derive(Clone, Debug)]
pub(crate) struct StoragePlan {
    pub(crate) raw: Num,
    pub(crate) base: Base,
    pub(crate) wrapping: bool,
    /// `unsafe_code = local` or `allow` (ADR 0011): enum storage is built
    /// by `transmute` after its hull test (U5), and `NonZero` storage lends
    /// the raw value by a pointer cast (U7).
    local: bool,
    /// `unsafe_code = allow`: writes that validation or a proof already
    /// checked skip the storage's safe test (U2), and pattern storage
    /// transmutes (U6).
    unchecked: bool,
    /// The hull every stored value lies in, which reads assume (U1).
    assumed: Option<(Int, Int)>,
    /// Where the storage's `unsafe` blocks are reported: the annotated
    /// type's name, so rustc's `unsafe_code` lint sees them
    /// (`zz_lib::unsafe_block`).
    unsafe_span: Span,
}

impl StoragePlan {
    pub(crate) fn primitive(raw: impl Into<Num>) -> Self {
        return Self::new(raw, false, false);
    }

    pub(crate) fn new(
        raw: impl Into<Num>,
        non_zero: bool,
        wrapping: bool,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: match non_zero {
                true => Base::NonZero,
                false => Base::Plain,
            },
            wrapping,
            local: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Enum storage over `lo..=hi`, in the enum `name`.
    pub(crate) fn enumerated(
        raw: impl Into<Num>,
        (lo, hi): (Int, Int),
        name: Ident,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Enum { lo, hi, name },
            wrapping: false,
            local: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Narrow storage: the raw value in the primitive `narrow`.
    pub(crate) fn narrow(
        raw: impl Into<Num>,
        narrow: N,
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Narrow(narrow),
            wrapping: false,
            local: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Niche storage, encoding per pointer width as `codes` say.
    pub(crate) fn niche(
        raw: impl Into<Num>,
        codes: [Niche; Width::COUNT],
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Niche(codes),
            wrapping: false,
            local: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// Pattern-type storage over `lo..=hi`: it exists only under
    /// `unsafe_code = allow`, so `storage_plan` always makes it
    /// `unchecked` (U6).
    pub(crate) fn pattern(
        raw: impl Into<Num>,
        (lo, hi): (Int, Int),
    ) -> Self {
        return Self {
            raw: raw.into(),
            base: Base::Pattern { lo, hi },
            wrapping: false,
            local: false,
            unchecked: false,
            assumed: None,
            unsafe_span: Span::call_site(),
        };
    }

    /// This storage under `unsafe_code = local`: enum storage transmutes
    /// (U5), `NonZero` storage lends by a pointer cast (U7), each `unsafe`
    /// block reported at `span`, the annotated type's name.
    pub(crate) fn local(
        self,
        span: Span,
    ) -> Self {
        return Self {
            local: true,
            unsafe_span: span,
            ..self
        };
    }

    /// This storage under `unsafe_code = allow`: `local`, and writes skip
    /// the safe test (behind a debug-build check), and reads assume
    /// `assumed`, the hull every valid value lies in.
    pub(crate) fn unchecked(
        self,
        assumed: Option<(Int, Int)>,
        span: Span,
    ) -> Self {
        return Self {
            local: true,
            unchecked: true,
            assumed,
            unsafe_span: span,
            ..self
        };
    }

    /// `unsafe { body }` reported at the annotated type's name.
    fn unsafe_block(
        &self,
        body: TokenStream,
    ) -> TokenStream {
        return crate::zmachinery::zz_lib::unsafe_block(self.unsafe_span, body);
    }

    fn rewrites_field(&self) -> bool {
        return self.base != Base::Plain || self.wrapping;
    }

    /// Whether writing a raw value to the storage can panic: `NonZero`
    /// tests it for zero, niche storage its encoding, enum, narrow and
    /// pattern storage their range, also after validation or a proof ruled
    /// the value out (unchecked writes: in debug builds).
    pub(crate) fn write_panics(&self) -> bool {
        return self.base != Base::Plain;
    }

    /// What a write the storage cannot hold panics with.
    pub(crate) fn unstorable(&self) -> Failure {
        return match self.base {
            Base::Enum { .. }
            | Base::Narrow(_)
            | Base::Niche(_)
            | Base::Pattern { .. } => Failure::Unstorable,
            Base::Plain | Base::NonZero => Failure::Zero,
        };
    }

    /// The primitive the field holds: the raw type, or narrow storage's.
    fn held(&self) -> Ident {
        return match self.base {
            Base::Narrow(narrow) => format_ident!("{}", narrow.name()),
            _ => format_ident!("{}", self.raw.name()),
        };
    }

    fn non_zero_name(&self) -> &'static str {
        return self
            .raw
            .int()
            .expect("NonZero storage is integer-only")
            .non_zero_rust_name();
    }

    pub(crate) fn field_type(&self) -> TokenStream {
        let raw = format_ident!("{}", self.raw.name());
        let storage = match &self.base {
            Base::NonZero | Base::Niche(_) => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                quote! { ::core::num::#non_zero }
            }
            Base::Enum { name, .. } => quote! { #name },
            Base::Narrow(narrow) => {
                let narrow = format_ident!("{}", narrow.name());
                quote! { #narrow }
            }
            Base::Pattern { .. } => self.pattern_type(),
            Base::Plain => quote! { #raw },
        };

        return if self.wrapping {
            quote! { ::core::num::Wrapping<#storage> }
        }
        else {
            storage
        };
    }

    /// The pattern type of pattern storage: the raw type over the hull.
    fn pattern_type(&self) -> TokenStream {
        let Base::Pattern { lo, hi } = self.base
        else {
            unreachable!("only pattern storage has a pattern type");
        };
        let raw = format_ident!("{}", self.raw.name());
        let lo = int_literal(lo);
        let hi = int_literal(hi);
        return quote! { ::core::pat::pattern_type!(#raw is #lo..=#hi) };
    }

    /// `raw` as niche storage stores it (`decode`: the raw value of the
    /// stored `raw`), per pointer width where the encodings differ.
    fn niche_coded(
        &self,
        raw: TokenStream,
        decode: bool,
    ) -> TokenStream {
        let Base::Niche(codes) = self.base
        else {
            return raw;
        };
        let ty = format_ident!("{}", self.raw.name());
        let coded = by_width(codes.map(|it| it.code(&ty, decode)));
        let coded = match coded.as_slice() {
            [(_, single)] => single.clone(),
            _ => {
                let lets = coded.iter().map(|(cfg, it)| {
                    return quote! { #cfg let coded = #it; };
                });
                quote! {{ #(#lets)* coded }}
            }
        };
        return quote! {{
            let raw: #ty = #raw;
            #coded
        }};
    }

    /// The storage holding `raw`. `NonZero` storage checks for zero with the
    /// safe constructor (niche storage the encoded value), enum storage for
    /// its hull with the enum's constructor, narrow storage that the value
    /// survives the narrowing, each panicking with the literal
    /// `unstorable`, whether or not validation already ruled the value out;
    /// a validating constructor takes `refusable` instead where there is
    /// one. Under `unsafe_code = allow`, `NonZero` and niche storage are
    /// built with `new_unchecked` (U2), narrow storage casts, and pattern
    /// storage transmutes (U6), each testing only in debug builds; enum
    /// storage keeps its hull test under every level.
    pub(crate) fn storage_expression(
        &self,
        raw: TokenStream,
        unstorable: &str,
    ) -> TokenStream {
        let panic = crate::zmachinery::zz_lib::panic_with(unstorable);
        let checked = |stored: TokenStream| {
            return quote! {
                match #stored {
                    ::core::option::Option::Some(value) => value,
                    ::core::option::Option::None => {
                        #panic
                    }
                }
            };
        };
        let storage = match &self.base {
            Base::NonZero | Base::Niche(_) if self.unchecked => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                let coded = self.niche_coded(raw, false);
                let build = self.unsafe_block(quote! {
                    ::core::num::#non_zero::new_unchecked(value)
                });
                quote! {
                    {
                        let value = #coded;
                        if ::core::cfg!(debug_assertions) && value == 0 {
                            #panic
                        }
                        // SAFETY: validation or a proof (ADR 0005) ruled
                        // zero out, or the value niche storage moves onto
                        // zero; debug builds test it above.
                        #build
                    }
                }
            }
            Base::NonZero | Base::Niche(_) | Base::Enum { .. } => {
                checked(self.refusable(&raw).expect(
                    "safe NonZero, niche and enum storage refuse values",
                ))
            }
            Base::Pattern { lo, hi } => {
                let pattern = self.pattern_type();
                let raw_ty = format_ident!("{}", self.raw.name());
                let held = hull_test(*lo, *hi, &quote! { value });
                let build = self.unsafe_block(quote! {
                    ::core::mem::transmute::<#raw_ty, #pattern>(value)
                });
                quote! {
                    {
                        let value: #raw_ty = #raw;
                        #[allow(unused_comparisons)]
                        let held = #held;
                        if ::core::cfg!(debug_assertions) && !held {
                            #panic
                        }
                        // SAFETY: validation or a proof (ADR 0005) ruled out
                        // every value outside the hull, which the pattern
                        // type holds (U6); debug builds test it above.
                        #build
                    }
                }
            }
            Base::Narrow(narrow) => {
                let narrow = format_ident!("{}", narrow.name());
                let raw_ty = format_ident!("{}", self.raw.name());
                let guard = match self.unchecked {
                    true => quote! { ::core::cfg!(debug_assertions) && },
                    false => TokenStream::new(),
                };
                quote! {
                    {
                        let value = #raw;
                        if #guard (value as #narrow) as #raw_ty != value {
                            #panic
                        }
                        value as #narrow
                    }
                }
            }
            Base::Plain => raw,
        };

        return self.holding(storage);
    }

    /// The safe constructor of the field's content from `raw`, an
    /// `Option`, where a write can be refused: `NonZero` and niche storage
    /// outside `unsafe_code = allow`, and enum storage. A validating
    /// constructor rejects its `None` with the values validation rejects
    /// (`Validation::construct_stored`), so LLVM merges the storage's test
    /// into validation's own tests rather than keeping a panic where it
    /// cannot see that validation excludes the value (a `mul` atom).
    pub(crate) fn refusable(
        &self,
        raw: &TokenStream,
    ) -> Option<TokenStream> {
        return match &self.base {
            Base::NonZero | Base::Niche(_) if !self.unchecked => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                let coded = self.niche_coded(raw.clone(), false);
                Some(quote! { ::core::num::#non_zero::new(#coded) })
            }
            Base::Enum { name, .. } => {
                Some(quote! { #name::__typekin_store(#raw) })
            }
            _ => None,
        };
    }

    /// Whether the storage has a `refusable` constructor.
    pub(crate) fn refuses(&self) -> bool {
        return self.refusable(&TokenStream::new()).is_some();
    }

    /// The field holding `content`, the storage's own value: in `Wrapping`
    /// or not.
    pub(crate) fn holding(
        &self,
        content: TokenStream,
    ) -> TokenStream {
        return if self.wrapping {
            quote! { ::core::num::Wrapping(#content) }
        }
        else {
            content
        };
    }

    pub(crate) fn extract(
        &self,
        storage: TokenStream,
    ) -> TokenStream {
        let raw = self.extract_plain(storage);
        let Some((lo, hi)) = self.assumed.filter(|_| self.unchecked)
        else {
            return raw;
        };
        let held = hull_test(lo, hi, &quote! { raw });
        let assume = self.unsafe_block(quote! {
            ::core::hint::assert_unchecked(held)
        });
        return quote! {
            {
                let raw = #raw;
                #[allow(unused_comparisons)]
                let held = #held;
                ::core::debug_assert!(held, "typekin storage invariant violated");
                // SAFETY: every write held a valid value, which lies in the
                // hull (U1); debug builds test it above.
                #assume;
                raw
            }
        };
    }

    /// The raw value in `storage`, without assumptions.
    fn extract_plain(
        &self,
        storage: TokenStream,
    ) -> TokenStream {
        let storage = if self.wrapping {
            quote! { (#storage).0 }
        }
        else {
            storage
        };

        let raw = format_ident!("{}", self.raw.name());
        return match self.base {
            Base::NonZero => quote! { (#storage).get() },
            Base::Niche(_) => {
                self.niche_coded(quote! { (#storage).get() }, true)
            }
            Base::Enum { .. } | Base::Narrow(_) => {
                quote! { ((#storage) as #raw) }
            }
            Base::Pattern { .. } => {
                let pattern = self.pattern_type();
                let read = self.unsafe_block(quote! {
                    ::core::mem::transmute::<#pattern, #raw>(#storage)
                });
                quote! {
                    // SAFETY: every value of the pattern type is a value of
                    // its raw type.
                    #read
                }
            }
            Base::Plain => storage,
        };
    }

    /// A borrow of the raw value in `storage`: the raw type itself lends
    /// one, `NonZero` storage under `unsafe_code = local` or `allow` by a
    /// pointer cast (U7, documented on the borrowing method by
    /// `borrow_doc`). `None` where the storage lends none: enum, narrow,
    /// niche and pattern storage hold no raw value, and safe `NonZero`
    /// storage has no safe borrow; `Cfg::settle` turns `AsRef` off for
    /// them, with a diagnostic where it was asked for (a plan an
    /// `ekran_with` caller builds can still lack one).
    pub(crate) fn extract_ref(
        &self,
        storage: TokenStream,
    ) -> Option<TokenStream> {
        let field = match self.wrapping {
            true => quote! { (#storage).0 },
            false => storage,
        };
        let raw = format_ident!("{}", self.raw.name());
        return match self.base {
            Base::Plain => Some(quote! { &#field }),
            Base::NonZero if self.local => {
                let non_zero = format_ident!("{}", self.non_zero_name());
                // U7 goes once `rust-version` (Cargo.toml) reaches 1.101,
                // which stabilizes `impl From<&NonZero<T>> for &T`
                // (`more_from_nonzero`): borrow through it instead, for
                // `unsafe_code = deny` too, and drop the `deny` rejection in
                // `Cfg::settle_as_ref`.
                let cast = self.unsafe_block(quote! {
                    &*::core::ptr::from_ref(non_zero).cast::<#raw>()
                });
                Some(quote! {
                    {
                        let non_zero: &::core::num::#non_zero = &#field;
                        // SAFETY: `NonZero<T>` has the layout of `T` and its
                        // values are valid `T`s, so a shared borrow of one
                        // reads as a `T` (U7); debug builds compare below.
                        let raw = #cast;
                        ::core::debug_assert!(
                            *raw == non_zero.get(),
                            "typekin storage invariant violated",
                        );
                        raw
                    }
                })
            }
            Base::NonZero
            | Base::Enum { .. }
            | Base::Narrow(_)
            | Base::Niche(_)
            | Base::Pattern { .. } => None,
        };
    }

    /// The doc line of a method that borrows through `extract_ref`, where
    /// that is a pointer cast (U7): when the cast goes.
    pub(crate) fn borrow_doc(&self) -> Option<&'static str> {
        return (self.base == Base::NonZero && self.local).then_some(
            " Borrows out of `NonZero` storage by a pointer cast (typekin's \
            `unsafe_code = local` or `allow`); once typekin's `rust-version` \
            reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, \
            this becomes that safe conversion.",
        );
    }

    /// What the storage holds, for the annotated type's `# Layout` doc
    /// paragraph: the stored type, which bit patterns are valid, and the
    /// key that keeps the primitive. `None` where the field holds the raw
    /// type (or `Wrapping` of it) and reads assume nothing.
    pub(crate) fn layout_doc(&self) -> Option<String> {
        let raw = self.raw.name();
        let assumed = self.assumed.filter(|_| self.unchecked);
        let assumes = assumed.map(|(lo, hi)| {
            format!(
                ", and every read assumes `{lo}..={hi}` \
                (`unsafe_code = allow`)"
            )
        });
        let drop = assumed
            .map(|_| "; `unsafe_code = local` drops the read assumption");
        let (stored, valid, primitive) = match &self.base {
            Base::Plain => {
                let (lo, hi) = assumed?;
                return Some(format!(
                    " Stored as `{raw}`, but every read assumes \
                    `{lo}..={hi}` (`unsafe_code = allow`): a stored value \
                    outside it, which only `unsafe` code builds \
                    (`transmute`, FFI, `bytemuck`), is undefined behavior. \
                    `unsafe_code = local` drops the assumption."
                ));
            }
            Base::NonZero => {
                let non_zero = self.non_zero_name();
                let stored = match self.wrapping {
                    true => format!("`Wrapping<{non_zero}>`"),
                    false => format!("`{non_zero}`"),
                };
                let valid = "the bit pattern 0 is invalid".to_string();
                (stored, valid, "without = non_zero")
            }
            Base::Enum { lo, hi, .. } => (
                format!("a `#[repr({raw})]` enum over `{lo}..={hi}`"),
                format!("only the bit patterns of `{lo}..={hi}` are valid"),
                "storage = default",
            ),
            Base::Narrow(narrow) => {
                let narrow = narrow.name();
                (
                    format!("`{narrow}`"),
                    format!("its size is that of `{narrow}`, not `{raw}`"),
                    "storage = default",
                )
            }
            Base::Niche(codes) => (
                format!("`{}`", self.non_zero_name()),
                format!(
                    "it holds {}, not the value, so the bit pattern 0 is \
                    invalid",
                    self.niche_doc(codes)
                ),
                "storage = default",
            ),
            Base::Pattern { lo, hi } => (
                format!("`pattern_type!({raw} is {lo}..={hi})`"),
                format!("only the bit patterns of `{lo}..={hi}` are valid"),
                "storage = default",
            ),
        };
        let assumes = assumes.unwrap_or_default();
        let drop = drop.unwrap_or_default();
        return Some(format!(
            " Stored as {stored}: {valid}{assumes}. Building it from other \
            bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and \
            rustc's `improper_ctypes` lints do not flag this type: pass the \
            raw `{raw}` across FFI and build it with `try_make`. \
            `{primitive}` keeps the primitive{drop}."
        ));
    }

    /// The encoding of niche storage `codes` as documentation text: one
    /// expression, or one per pointer width where they differ.
    fn niche_doc(
        &self,
        codes: &[Niche; Width::COUNT],
    ) -> String {
        let raw = self.raw.name();
        let code = |niche: &Niche| {
            return match niche {
                Niche::Not => "`!raw`".to_string(),
                Niche::Flip => format!("`raw ^ {raw}::MIN`"),
                Niche::Shift(excluded) => {
                    format!("`raw.wrapping_sub({excluded})`")
                }
            };
        };
        if codes.iter().all(|it| *it == codes[0]) {
            return code(&codes[0]);
        }
        let per_width = Width::ALL
            .iter()
            .zip(codes)
            .map(|(width, niche)| {
                let bits = width.bits();
                return format!("{} on {bits}-bit targets", code(niche));
            })
            .collect::<Vec<_>>();
        return per_width.join(", ");
    }

    /// The enum of enum storage, declared beside the item: one variant per
    /// value of the hull, `#[repr(raw)]`, and its `const` constructor, which
    /// tests the hull and builds the variant with a `match`, or under
    /// `unsafe_code = local` or `allow` with `transmute` (U5), which LLVM
    /// folds where the `match` became a jump table. It derives `Copy`,
    /// `clone` and `partial_eq` (the wrapper's own derives, const where
    /// those are) and `Eq`: the wrapper's traits go through `raw()`.
    pub(crate) fn declaration(
        &self,
        clone: &TokenStream,
        partial_eq: &TokenStream,
    ) -> TokenStream {
        let Base::Enum { lo, hi, name } = &self.base
        else {
            return TokenStream::new();
        };
        let raw = format_ident!("{}", self.raw.name());
        let members = hull_members(*lo, *hi);
        let variants = members
            .iter()
            .map(|it| match it {
                Int::NonNegative(magnitude) => format_ident!("V{magnitude}"),
                Int::Negative(magnitude) => format_ident!("M{magnitude}"),
            })
            .collect::<Vec<_>>();
        let values = members.iter().map(|it| int_literal(*it));
        let values = values.collect::<Vec<_>>();
        let held = hull_test(*lo, *hi, &quote! { raw });
        let transmute = self.unsafe_block(quote! {
            ::core::mem::transmute::<#raw, Self>(raw)
        });
        let store = match self.local {
            true => quote! {
                if #held {
                    // SAFETY: every value of the hull is the discriminant
                    // of a variant.
                    return ::core::option::Option::Some(#transmute);
                }
                return ::core::option::Option::None;
            },
            false => quote! {
                return match raw {
                    #(#values => ::core::option::Option::Some(Self::#variants),)*
                    _ => ::core::option::Option::None,
                };
            },
        };
        // Built by `transmute`, the variants are never named.
        let dead_code = self.local.then(|| quote! { #[allow(dead_code)] });
        let copy = derive_attr(quote! { ::core::marker::Copy });
        let eq = derive_attr(quote! { ::core::cmp::Eq });
        return quote! {
            #[doc(hidden)]
            #dead_code
            #copy
            #clone
            #partial_eq
            #eq
            #[repr(#raw)]
            enum #name {
                #(#variants = #values,)*
            }

            impl #name {
                #[inline(always)]
                #[allow(unused_comparisons)]
                const fn __typekin_store(
                    raw: #raw,
                ) -> ::core::option::Option<Self> {
                    #store
                }
            }
        };
    }

    pub(crate) fn layout_assertions(
        &self,
        target: TokenStream,
    ) -> TokenStream {
        let raw = self.held();
        return quote! {
            if !(::core::mem::size_of::<#target>()
                == ::core::mem::size_of::<#raw>())
            {
                ::core::panic!(
                    "invalid integral storage size"
                );
            };
            if !(::core::mem::align_of::<#target>()
                == ::core::mem::align_of::<#raw>())
            {
                ::core::panic!(
                    "invalid integral storage alignment"
                );
            };
        };
    }
}

/// The integral friend protocol's trait names and conversion, from the names
/// table.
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
}

impl FriendTraits {
    fn new(
        names: &ResolvedNames<IntegralName>,
        arguments: TokenStream,
        rhs_ty: &Ident,
        has_generics: bool,
    ) -> Self {
        let seal = names.get(IntegralName::SealTrait);
        let conversion = names.get(IntegralName::Conversion);
        let conversion_path = match has_generics {
            true => quote! { <#rhs_ty as #seal #arguments>::#conversion },
            false => quote! { #seal #arguments::#conversion },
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
        };
    }

    pub(crate) fn seal(&self) -> &Ident {
        return &self.seal;
    }

    /// `#seal #arguments`.
    pub(crate) fn seal_with_arguments(&self) -> TokenStream {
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

    /// The protocol trait of `capability`; `Cmp` has none. `Within`'s is
    /// declared only where `Make` reports failure.
    pub(crate) fn of(
        &self,
        capability: Capability,
    ) -> Option<&Ident> {
        return match capability {
            Capability::Make => Some(&self.make),
            Capability::Math => Some(&self.math),
            Capability::Bit => Some(&self.bit),
            Capability::Rel => Some(&self.rel),
            Capability::Within => Some(&self.within),
            Capability::Rescale => Some(&self.rescale),
            Capability::Cmp => None,
        };
    }

    /// `#trait #arguments` for `capability`'s protocol trait.
    pub(crate) fn bound(
        &self,
        capability: Capability,
    ) -> TokenStream {
        let name = self
            .of(capability)
            .expect("integral capabilities have protocol traits");
        let arguments = &self.arguments;
        return quote! { #name #arguments };
    }
}

pub(crate) struct Ctx {
    pub(crate) cfg: Box<Cfg>,
    pub(crate) names: ResolvedNames<IntegralName>,
    pub(crate) friends: FriendTraits,
    pub(crate) ty: TokenStream,
    pub(crate) impl_generics: TokenStream,
    pub(crate) where_clause: TokenStream,
    pub(crate) arguments: TokenStream,
    pub(crate) rhs_ty: Ident,
    pub(crate) validation: TokenStream,
    pub(crate) self_raw: TokenStream,
    /// `Self::raw`, through which generated code reads the value.
    pub(crate) raw_fn: Path,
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
        el: &Ident,
    ) -> Self {
        let mut names = Names::<IntegralName>::default();
        if let Some(name) = cfg.wide.error.named() {
            names.choose(IntegralName::Error, name.clone());
        }
        if let Some(name) = cfg.version.as_ref().and_then(|it| it.error.clone())
        {
            names.choose(IntegralName::Unsupported, name);
        }
        let names =
            names.resolve(target.ident.clone(), target.occupied_names.clone());
        let error = cfg
            .wide
            .error
            .named()
            .map(|_| names.get(IntegralName::Error));
        let ty = target.ty();
        let (impl_generics, where_clause) = target.impl_header(&[], &[]);
        let arguments = target.arguments();
        let or_panic = names.get(IntegralName::OrPanic);
        let fp_or_panic = parse_quote! { Self::#or_panic };
        let raw = names.get(IntegralName::RawFn);
        let raw_fn = parse_quote! { Self::#raw };
        let rhs_ty = target.fresh_ident("T");
        let friends = FriendTraits::new(
            &names,
            arguments.clone(),
            &rhs_ty,
            target.has_generics(),
        );
        let validation =
            cfg.validation.emit(&quote! { value }).to_token_stream();
        let self_raw = storage.extract(quote! { self.0 });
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
            arguments,
            rhs_ty,
            validation,
            self_raw,
            raw_fn,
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
    pub(crate) el: Ident,
    pub(crate) target: IntegralTarget,
    pub(crate) ctx: Ctx,
    pub(crate) conditional_make: BTreeMap<Num, TokenStream>,
    empty_friend_checks: TokenStream,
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
    /// The domain proofs read now (`Maker::on_api`).
    pub(crate) proving: Cell<Proving>,
}

impl Maker {
    fn new_target(
        target: IntegralTarget,
        el: Ident,
        cfg: Box<Cfg>,
        storage: StoragePlan,
    ) -> syn::Result<Self> {
        let ctx = Ctx::new(&target, cfg, &storage, &el);
        let mut this = Self {
            num: storage.raw,
            storage,
            el,
            target,
            ctx,
            conditional_make: BTreeMap::new(),
            empty_friend_checks: TokenStream::new(),
            within: Vec::new(),
            rescale: Vec::new(),
            saturation: None,
            step_hulls: None,
            proofs: ProofMemo::default(),
            proving: Cell::default(),
        };

        // Built-in friendships may add capabilities to an explicit empty list.
        this.empty_friend_checks = this.make_empty_friend_checks();
        this.fix_friendship()?;
        this.within = this.plan_within()?;
        this.rescale = this.plan_rescale()?;
        this.saturation = this.plan_saturation()?;
        this.step_hulls = this.plan_step()?;
        this.check_typekin_targets()?;

        return Ok(this);
    }

    /// The translation of a form whose output is fixed and whose value may
    /// be invalid (a friend's, a closure's): `None` where that may not
    /// panic, so the form is not generated.
    pub(crate) fn fixed_form(&self) -> Option<Translation> {
        return translate(true, self.ctx.cfg.wide.panic_at, true);
    }

    /// Whether a constructor that validates a raw value and panics on an
    /// invalid one can panic (`_or_panic`, `_result_or_panic`, `map`):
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
    /// invalid one as `Err` (`try_make`, `try_map`, `_or_err`) can panic:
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

    /// The constructor a computed raw result goes through. A failure that
    /// panics does so in `_or_panic`; one that is passed on comes from
    /// `_or_err`. A result that cannot fail skips validation through
    /// `_proven` where the type has it; `None` then says to build `Self`
    /// directly (the shape of a float's domain proves it). An unvalidated
    /// type has only `_or_panic`, which just constructs.
    pub(crate) fn constructor(
        &self,
        fails: bool,
        translation: Translation,
    ) -> Option<Path> {
        let or_panic = self.ctx.fp_or_panic.clone();
        return self.constructor_through(or_panic, fails, translation);
    }

    /// `constructor` for a named form (a forward, `Sum`, `Product`): its
    /// failure panics in `_result_or_panic`, which is also what an
    /// unvalidated type constructs through.
    pub(crate) fn result_constructor(
        &self,
        fails: bool,
        translation: Translation,
    ) -> Option<Path> {
        let result_or_panic = parse_quote! { Self::_result_or_panic };
        return self.constructor_through(result_or_panic, fails, translation);
    }

    /// `constructor`, `panicking` being the constructor a failure panics
    /// in.
    fn constructor_through(
        &self,
        panicking: Path,
        fails: bool,
        translation: Translation,
    ) -> Option<Path> {
        return match (translation, fails) {
            (Translation::Unwrap, _) => Some(panicking),
            (Translation::Pass, true) => {
                let or_err = self.ctx.names.get(IntegralName::OrErr);
                Some(parse_quote! { Self::#or_err })
            }
            (Translation::Pass, false) => {
                if !self.ctx.cfg.validation.has_validation() {
                    Some(panicking)
                }
                else if self.has_proven() {
                    let proven = self.ctx.names.get(IntegralName::ProvenFn);
                    Some(parse_quote! { Self::#proven })
                }
                else {
                    None
                }
            }
        };
    }

    /// `value`, a computed raw result, as `Self` (or as `_or_err`'s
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

    /// `value` through `constructor`; without one, `Self` built directly.
    fn built(
        &self,
        constructor: Option<Path>,
        value: TokenStream,
    ) -> TokenStream {
        return match constructor {
            Some(constructor) => quote! { #constructor(#value) },
            None => self.construct_self(value),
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
        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        let konst = Konst::konst(is_konst);
        return quote! {
            #konst impl #impl_generics #path for #ty #where_clause {
                #body
            }
        };
    }

    /// `impl_trait` over the target's generics extended with `parameters`
    /// (lifetimes join the lifetimes, the rest go last) and `predicates`.
    pub(crate) fn impl_trait_with(
        &self,
        is_konst: bool,
        parameters: &[GenericParam],
        predicates: &[syn::WherePredicate],
        path: TokenStream,
        body: TokenStream,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let (impl_generics, where_clause) =
            self.target.impl_header(parameters, predicates);
        let konst = Konst::konst(is_konst);
        return quote! {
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
    /// `on_invalid`.
    pub(crate) fn construction(
        &self,
        raw: TokenStream,
        check: Check,
        on_invalid: OnInvalid,
    ) -> TokenStream {
        let validation = self.ctx.cfg.validation.emit(&raw);
        return self.construction_by(validation, raw, check, on_invalid);
    }

    /// `(Self, second)` from `raw`, a value clamped into the domain, built
    /// as `make_clamped` builds it: checked only in debug builds.
    pub(crate) fn construction_paired(
        &self,
        raw: TokenStream,
        second: TokenStream,
    ) -> TokenStream {
        let force = self.refine_force();
        let validation = self.ctx.cfg.validation.emit(&raw);
        let built = self.construct_self(raw);
        let body = validation.construct(
            Check::DebugOnly(CLAMP_VIOLATED),
            OnInvalid::Panic(CLAMP_VIOLATED.to_string()),
            quote! { (#built, #second) },
        );
        return quote! { #force #body };
    }

    /// A constructor named `name` that a proof spares validation
    /// (`_proven`, `_within`, `_rescaled`): debug builds still check it and
    /// panic with `violated`, the proof's "typekin … violated" message.
    /// `doc` explains the proof, and `konst` makes it `const`.
    pub(crate) fn debug_checked_constructor(
        &self,
        name: &Ident,
        violated: &'static str,
        doc: TokenStream,
        konst: bool,
    ) -> TokenStream {
        let el = &self.el;
        let body = self.construction(
            quote! { raw },
            Check::DebugOnly(violated),
            OnInvalid::Panic(violated.to_string()),
        );
        let konst = Konst::konst(konst);
        let track_caller = self.track_write();
        return quote! {
            #doc
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(raw: #el) -> Self {
                #body
            }
        };
    }

    /// `construction`, checking `validation` in place of the type's own:
    /// a `typekin` friend's, which skips what its domain implies. Where the
    /// storage may refuse the value (`StoragePlan::refusable`) and the
    /// check runs in every build, the refusal fails as `on_invalid` says,
    /// with the values validation rejects. A generic type's `refine` proof
    /// is forced here (`refine_force`).
    pub(crate) fn construction_by(
        &self,
        validation: Validation,
        raw: TokenStream,
        check: Check,
        on_invalid: OnInvalid,
    ) -> TokenStream {
        let force = self.refine_force();
        if let (Check::Validate, Some(stored)) =
            (&check, self.storage.refusable(&raw))
            && validation.checks()
        {
            let constructed = self
                .target
                .construct_storage(self.storage.holding(quote! { value }));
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

    /// Primitive conversion targets: lossless ones with `safe`, lossy ones
    /// without (`lossless`).
    pub(crate) fn cast_targets(
        &self,
        safe: bool,
    ) -> impl Iterator<Item = (Num, TokenStream)> + '_ {
        let held = self.held();
        return Num::items().filter_map(move |target| {
            let cfg = pointer_width_cfg(|width| {
                return self.lossless(&held, target, width) == safe;
            })?;
            Some((target, cfg))
        });
    }

    /// Whether `target` holds every value the wrapper can hold exactly at
    /// `width`: every raw value, or every value from `held`'s bounds.
    pub(crate) fn lossless(
        &self,
        held: &[Option<(Int, Int)>; Width::COUNT],
        target: Num,
        width: Width,
    ) -> bool {
        if self.num.can_safe_cast_to(target, width) {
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
    /// width, from its API domain: `None` where the value field is visible
    /// (any raw value can be stored), without a domain, or where the domain
    /// has no form. `valid` callbacks only reject more, so the domain's
    /// bounds hold beside them, and so does `refine` (ADR 0006): the
    /// generated conversions are API and do not follow it.
    pub(crate) fn held(&self) -> [Option<(Int, Int)>; Width::COUNT] {
        return Width::ALL.map(|width| {
            if self.ctx.cfg.visible_value || self.num.int().is_none() {
                return None;
            }
            let domain = self.ctx.cfg.validation.api_resolved()?;
            return domain.values(width).ok()?.hull();
        });
    }

    /// The checks and constants that are neither a trait nor an impl of
    /// one: the friend conversion checks, the layout assertions, and the
    /// `Within` and `Rescale` proof machinery.
    fn ekran_declarations(&self) -> TokenStream {
        return [
            self.empty_friend_checks.clone(),
            self.make_assertions(),
            self.ekran_within(),
            self.ekran_rescale(),
        ]
        .into_iter()
        .collect();
    }

    /// The inherent items: the `core` constants and forwards in their impl
    /// blocks, the block of everything else, and the bit-access block.
    fn ekran_items(
        &self,
        domain_consts: Option<&DomainConsts>,
    ) -> syn::Result<TokenStream> {
        let core_int = self.make_core_int();
        let core_float = self.make_core_float();
        let forwards = self.make_forwards();
        let domain_consts = self.make_domain_consts(domain_consts);
        let first = self.make_first()?;
        let version = self.make_version();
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
            version,
            self.make_counter(),
            make_clamped,
            from_f64_clamped,
            self.make_fn_make_try(),
            self.make_or_panic(),
            self.make_or_err(),
            self.make_try_make_friend(),
            self.make_proven(),
            self.make_within(),
            self.make_rescaled(),
            self.make_typekin_friends(),
            self.make_within_proofs(),
            self.make_refine_proof(),
            self.make_rescale_hulls(),
            self.make_within_source(),
            self.forward_items(),
        ];
        let bit_access = self.ekran_bit_access_items();

        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        return Ok(quote! {
            #core_int
            #core_float
            #forwards

            impl #impl_generics #ty #where_clause {
                #(#items)*
            }

            #[allow(clippy::unnecessary_cast)]
            impl #impl_generics #ty #where_clause {
                #bit_access
            }
        });
    }

    /// The trait impls. The operators follow `OPS`, each row's slots and
    /// each slot's forms.
    fn ekran_impls(
        &self,
        domain_consts: Option<&DomainConsts>,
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
            self.make_operators(),
            self.make_fmt(),
            self.make_partial_eq(),
            self.make_partial_ord(),
            self.make_primitive_comparisons(),
            self.make_fmt_exp(),
            self.make_iterator_folds(),
            self.make_rt(),
            self.make_rt_bounded(domain_consts),
            self.make_rt_map(),
            self.make_rt_forwards(),
            self.make_rt_conversions(),
            self.make_rt_counter(),
        ]
        .into_iter()
        .collect();
    }

    /// The paragraphs typekin appends to the annotated item's own
    /// documentation: `# Domain`, the validation as written and what a
    /// failing operation does, on a validated type; `# Layout`, the
    /// storage's facts (`StoragePlan::layout_doc`), where it has any.
    fn type_docs(&self) -> Vec<syn::Attribute> {
        let cfg = &self.ctx.cfg;
        let failure = match cfg.wide.panic_at {
            PanicAt::Nothing => {
                " Under the `checked` profile no generated operation panics: \
                each one that can fail returns a `Result`."
            }
            PanicAt::Anything => {
                " An operation whose result would leave the domain panics; \
                the fallible forms (`try_*`, `checked_*`) report it instead."
            }
        };
        let domain = cfg.validation.summary().map(|it| {
            return (" # Domain", format!(" {it}{failure}"));
        });
        let layout = self.storage.layout_doc().map(|it| (" # Layout", it));
        return domain
            .into_iter()
            .chain(layout)
            .flat_map(|(heading, text)| {
                return [
                    parse_quote! { #[doc = ""] },
                    parse_quote! { #[doc = #heading] },
                    parse_quote! { #[doc = ""] },
                    parse_quote! { #[doc = #text] },
                ];
            })
            .collect();
    }

    /// The error types beside the item, then everything else generated
    /// after it, by section: declarations, protocol traits, inherent items,
    /// trait impls.
    fn expansion(
        &self,
        visibility: &Visibility,
    ) -> syn::Result<Expansion> {
        return Ok(Expansion {
            errors: self.ekran_errors(visibility),
            error_names: self.error_names(),
            scoped: self.ekran(visibility)?,
        });
    }

    /// Everything generated after the annotated item but its error types,
    /// by section: declarations, protocol traits, inherent items, trait
    /// impls. `visibility` is that of items beside the annotated one.
    fn ekran(
        &self,
        visibility: &Visibility,
    ) -> syn::Result<TokenStream> {
        self.check_prove()?;
        let domain_consts = self.domain_consts()?;
        let declarations = self.ekran_declarations();
        let protocol = self.ekran_friendship(visibility);
        let items = self.ekran_items(domain_consts.as_ref())?;
        let impls = self.ekran_impls(domain_consts.as_ref());

        return Ok(quote! {
            #declarations

            #protocol

            #items

            #impls
        });
    }
}
