//! Builds an integer or float type: from the struct that you wrote to the
//! finished code.
//!
//! `ekran` is the start. It checks the struct, decides how the value is stored,
//! and puts all parts together. `Maker` holds what the parts have in common.
//! Each of the other files here adds methods to it that write one part, such as
//! `items` or `impls`.

use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens,
    format_ident,
    quote,
};
use syn::{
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
use typekin_proof::internal::closure::Question;

use crate::machinery::carrier::Carrier;
use crate::machinery::facet::base::{
    Conversions,
    DomainConsts,
};
use crate::machinery::friend::{
    Capability,
    FacetProtocol,
    Friend,
};
use crate::machinery::hide::Envelope;
use crate::machinery::lib::{
    CLAMP_VIOLATED,
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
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
    inlines_validation,
    lint_allows,
    lint_scope,
    peeled,
    repr_transparent,
    take_derive,
};
use crate::machinery::names::{
    Names,
    ResolvedNames,
    generated,
};
use crate::machinery::runner::MkErr;
use crate::machinery::values::{
    Int,
    N,
    Num,
    Width,
    pointer_width_cfg,
};
use crate::typ::float::maker::UNSUPPORTED_FLOATS;
use crate::typ::numeric::cfg::{
    Cfg,
    Kind,
    Translation,
    translate,
};
use crate::typ::numeric::compute::{
    Body,
    PlanMemo,
};
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericName,
};
use crate::typ::numeric::forward::OptionHelpers;
use crate::typ::numeric::friend_proofs::WithinProof;
use crate::typ::numeric::overlay::Slot;
use crate::typ::numeric::produce::OperatorOutput;
use crate::typ::numeric::proof::{
    ProofMemo,
    question_code,
    unless_closed,
};
use crate::typ::numeric::storage::{
    Base,
    StoragePlan,
    storage_plan,
};
use crate::typ::numeric::target::NumericTarget;

/// What you may derive yourself, and the flag that you have to turn off for
/// that.
const ITEM_ATTRS: [(StdTrait, NumericFlag); 6] = [
    (StdTrait::Debug, NumericFlag::Debug),
    (StdTrait::Eq, NumericFlag::Eq),
    (StdTrait::Hash, NumericFlag::Hash),
    (StdTrait::Ord, NumericFlag::Ord),
    (StdTrait::PartialEq, NumericFlag::PartialEq),
    (StdTrait::PartialOrd, NumericFlag::PartialOrd),
];

/// Writes everything for `#[typekin::integral]` and the float macros.
pub(crate) fn ekran(
    mut attr: Box<Cfg>,
    mut item: ItemStruct,
) -> syn::Result<TokenStream> {
    attr.derived_default = take_derive(&mut item.attrs, StdTrait::Default)?;
    let mut envelope = Envelope::new(&*attr, &mut item, attr.tree.as_ref())?;
    // From here on, generated items and parameters are written without `__`
    // where that is safe. So this must come first.
    let _taken = envelope.taken();
    let target = NumericTarget::new(item.ident.clone(), item.generics.clone());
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

    let storage_enum = storage.declaration(
        &attr.wide.konst.derive_clone(),
        &attr.storage_comparisons(),
    );
    let manual_copy_clone = manual_copy_clone(&attr, &target);
    let markers = &target.const_markers;
    let const_markers = quote! { #(#markers)* };

    let maker = Maker::new_target(target, attr, storage)?;
    let carrier = maker.ekran_carrier();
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

        #manual_copy_clone

        #scope
    };

    return Ok(envelope.finish(attributes, item, implementation));
}

/// The attributes of the struct: `repr(transparent)`, and everything that is
/// derived.
fn declaration_attributes(
    cfg: &Cfg,
    target: &NumericTarget,
) -> TokenStream {
    let repr = repr_transparent();
    let derived = cfg.derives_copy_clone(target.has_generics());
    let derive_copy =
        derived.then(|| derive_attr(quote! { ::core::marker::Copy }));
    let derive_clone = derived.then(|| cfg.wide.konst.derive_clone());
    let comparisons = cfg.derive_comparisons(target.has_generics());
    return quote! { #repr #derive_copy #derive_clone #comparisons };
}

/// The only field of the struct.
fn value_field(item: &ItemStruct) -> syn::Result<&Field> {
    let Fields::Unnamed(fields) = &item.fields
    else {
        return item.ident.fail(
            "expected a tuple struct with exactly one primitive field, \
            such as `struct Percent(u8);`",
        );
    };
    if fields.unnamed.len() != 1 {
        let span = fields
            .unnamed
            .iter()
            .nth(1)
            .map_or_else(|| item.ident.span(), syn::spanned::Spanned::span);
        return span.fail(
            "expected exactly one primitive value field; phantom fields \
            are generated automatically",
        );
    }
    return Ok(fields.unnamed.first().unwrap());
}

/// The primitive in that field.
fn value_type(
    kind: Kind,
    field: &Field,
) -> syn::Result<Num> {
    let field_name = match peeled(&field.ty) {
        Type::Path(path) if path.qself.is_none() => path.path.get_ident(),
        _ => None,
    };
    let raw = field_name.and_then(|it| Num::of(it.to_string()));
    let raw = match (kind, raw) {
        (Kind::Int, Some(raw @ Num::Int(_)))
        | (
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat,
            Some(raw @ Num::Float(_)),
        ) => raw,
        (Kind::Int, Some(Num::Float(_))) => {
            return field.ty.fail(
                "integral value field must be a concrete primitive integer; \
                use #[typekin::normalized_float] for f32/f64",
            );
        }
        (Kind::Int, None) => {
            return field.ty.fail(
                "integral value field must be a concrete primitive integer",
            );
        }
        (Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat, _)
            if field_name.is_some_and(|it| {
                UNSUPPORTED_FLOATS.iter().any(|name| it == name)
            }) =>
        {
            return field.ty.fail("f16 and f128 are not supported");
        }
        (Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat, _) => {
            return field.ty.fail("float value field must be f32 or f64");
        }
    };
    return Ok(raw);
}

/// Whether a field can only be used in its own module.
pub(crate) fn is_private(visibility: &Visibility) -> bool {
    return match visibility {
        Visibility::Inherited => true,
        Visibility::Restricted(visibility) => visibility.path.is_ident("self"),
        Visibility::Public(_) => false,
    };
}

/// Stops the build if the field is not private, but must be: for generic types,
/// and if the value is not stored as the primitive.
fn value_privacy(
    cfg: &mut Cfg,
    target: &NumericTarget,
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
    if matches!(cfg.kind, Kind::IeeeFloat | Kind::NormalizedFloat)
        && !cfg.owns_value()
    {
        // Other code could store NaN.
        cfg.clear_totality();
    }
    return Ok(());
}

/// The error message for that.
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

/// Changes the field to how the value is really stored, such as `NonZeroU8`,
/// and adds a `PhantomData` field for each generic parameter.
fn rewrite_value_field(
    item: &mut ItemStruct,
    target: &NumericTarget,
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

/// `Copy` and `Clone`, if they can't be derived.
fn manual_copy_clone(
    cfg: &Cfg,
    target: &NumericTarget,
) -> TokenStream {
    if cfg.derives_copy_clone(target.has_generics()) {
        return TokenStream::new();
    }
    let (impl_generics, where_clause) = target.impl_header(&[], &[]);
    let target_ty = target.ty();
    // This is outside the part where lints are turned off, so it turns them off
    // itself.
    let allows = lint_allows(NUMERIC_LINTS);
    let konst = Konst::konst(cfg.konst_for(&[Konsts::Clone]));
    let value = target.construct_storage(quote! { self.0 });
    // A derive would require `T: Clone` for each generic parameter. Clippy asks
    // for one anyway.
    return quote! {
        #allows
        impl #impl_generics ::core::marker::Copy for #target_ty
        #where_clause
        {}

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
    };
}

/// The start for a type that is a part of another one: the number of a bitflag,
/// or a packed struct. That one writes the struct itself.
pub(crate) fn ekran_with(
    ty: Ident,
    mut cfg: Box<Cfg>,
    storage: StoragePlan,
) -> syn::Result<Maker> {
    cfg.settle(storage.raw)?;
    return Maker::new_target(
        NumericTarget::new(ty, Generics::default()),
        cfg,
        storage,
    );
}

/// The function that makes a value from the result of an operator or method.
pub(crate) enum Constructor {
    /// It checks the result, and panics if it is not valid.
    Panicking(Path),
    /// It checks the result, and returns an error if it is not valid.
    Reporting(Path),
    /// There is no domain, so there is nothing to check.
    Unvalidated(Path),
    /// The result is always valid. Only debug builds check it.
    Proven(Path),
    /// The result is always valid, and no function is needed.
    Direct,
}

impl Constructor {
    /// The function. `None` for `Direct`.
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

/// The facet crate's traits for the friends of this type.
pub(crate) struct FriendTraits {
    protocol: FacetProtocol,
    /// This type, as the traits name it.
    ty: TokenStream,
    /// The function that reads the raw value of a friend.
    conversion_path: TokenStream,
}

impl FriendTraits {
    fn new(
        protocol: FacetProtocol,
        ty: TokenStream,
        rhs_ty: &Ident,
    ) -> Self {
        let seal = protocol.path("Seal", &ty);
        return Self {
            conversion_path: quote! { <#rhs_ty as #seal>::conversion },
            protocol,
            ty,
        };
    }

    /// The facet crate's traits, for any right-hand side.
    pub(crate) fn protocol(&self) -> &FacetProtocol {
        return &self.protocol;
    }

    /// The trait that reads the raw value of a friend.
    pub(crate) fn seal(&self) -> TokenStream {
        return self.protocol.path("Seal", &self.ty);
    }

    /// Its method with the full path.
    pub(crate) fn conversion_path(&self) -> &TokenStream {
        return &self.conversion_path;
    }

    /// The trait for a capability.
    pub(crate) fn bound(
        &self,
        capability: Capability,
    ) -> TokenStream {
        return self.protocol.path(capability.name(), &self.ty);
    }

    /// The trait that a value must have for `try_of`.
    pub(crate) fn try_bound(&self) -> TokenStream {
        return self.protocol.path("TryMake", &self.ty);
    }

    /// The same if every friend has this error. The trait must be told, so that
    /// `try_of` can return it.
    pub(crate) fn try_bound_rejecting(
        &self,
        rejection: &TokenStream,
    ) -> TokenStream {
        return self.protocol.try_make_bound(&self.ty, rejection);
    }
}

/// What all parts need: the settings, and names that they use again and again.
pub(crate) struct Ctx {
    pub(crate) cfg: Box<Cfg>,
    pub(crate) names: ResolvedNames<NumericName>,
    pub(crate) friends: FriendTraits,
    pub(crate) ty: TokenStream,
    pub(crate) impl_generics: TokenStream,
    pub(crate) where_clause: TokenStream,
    pub(crate) rhs_ty: Ident,
    /// Whether the check for a valid value is small enough to be written
    /// wherever it is needed. Otherwise it is in one function, `is_valid`.
    inline_validation: bool,
    /// `Self::raw`.
    pub(crate) raw_fn: Path,
    /// The hidden type with the private functions, such as `PercentItems`.
    pub(crate) items: TokenStream,
    /// `PercentItems::or_panic`.
    pub(crate) fp_or_panic: Path,
    /// The error that an operator returns under `checked`. `None` if it panics
    /// instead.
    pub(crate) failure: Option<TokenStream>,
    /// The error messages of the type.
    pub(crate) messages: Messages,
    /// The name in `error = Name`.
    pub(crate) error: Option<Ident>,
}

impl Ctx {
    fn new(
        target: &NumericTarget,
        mut cfg: Box<Cfg>,
        el: Num,
    ) -> Self {
        cfg.validation.bind_owner(target.ty());
        let mut names = Names::<NumericName>::default();
        if let Some(name) = cfg.wide.error.named() {
            names.choose(NumericName::Error, name.clone());
        }
        let names = names.resolve(target.ident.clone());
        let error = cfg
            .wide
            .error
            .named()
            .map(|_| names.get(NumericName::Error));
        let ty = target.ty();
        let (impl_generics, where_clause) = target.impl_header(&[], &[]);
        let items = target.items();
        let or_panic = names.get(NumericName::OrPanic);
        let fp_or_panic = parse_quote! { #items::#or_panic };
        let raw = names.get(NumericName::RawFn);
        let raw_fn = parse_quote! { Self::#raw };
        let rhs_ty = generated("__T");
        let protocol = FacetProtocol {
            token: names.get(NumericName::Token),
        };
        let friends = FriendTraits::new(protocol, ty.clone(), &rhs_ty);
        let inline_validation = inlines_validation(
            &cfg.validation.emit(&quote! { value }).to_token_stream(),
        );
        let failure = match translate(true, cfg.wide.panic_at, false) {
            Some(Translation::Pass) => Some(match &error {
                Some(error) => quote! { #error },
                None => quote! { ::core::option::Option<#el> },
            }),
            Some(Translation::Unwrap) | None => None,
        };
        let messages = cfg.messages(&target.ident, el);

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

/// Writes the code of one type. The fields after `ctx` are decisions that are
/// made once, before anything is written.
pub(crate) struct Maker {
    pub(crate) storage: StoragePlan,
    /// The primitive.
    pub(crate) el: Num,
    pub(crate) target: NumericTarget,
    pub(crate) ctx: Ctx,
    /// To which primitives every value can be converted without a loss.
    pub(crate) casts: Conversions,
    /// Friends that only fit on some pointer widths, with their `cfg`.
    pub(crate) conditional_make: BTreeMap<Num, TokenStream>,
    /// The `Within` friends, and who proves them.
    pub(crate) within: Vec<(Friend, WithinProof)>,
    /// The `Rescale` friends.
    pub(crate) rescale: Vec<Friend>,
    /// The range at whose ends saturating operators stop. `None` if there are
    /// no such operators, or no domain.
    pub(crate) saturation: Option<[(Int, Int); Width::COUNT]>,
    /// The range at whose ends `Step` stops. `None` without the `step` overlay,
    /// or without a domain.
    pub(crate) step_hulls: Option<[(Int, Int); Width::COUNT]>,
    /// The proofs that were calculated so far.
    pub(crate) proofs: ProofMemo,
    /// What was decided about each operator so far.
    pub(crate) plans: PlanMemo,
    /// The hidden type with the private functions (ADR 0026).
    pub(crate) carrier: Carrier,
}

impl Maker {
    /// Prepares everything before the code is written.
    fn new_target(
        target: NumericTarget,
        cfg: Box<Cfg>,
        storage: StoragePlan,
    ) -> syn::Result<Self> {
        cfg.features.check()?;
        let el = storage.raw;
        let ctx = Ctx::new(&target, cfg, el);
        let carrier = Carrier::new(
            ctx.names.get(NumericName::Items),
            target.ident.clone(),
            target.external_generics(),
        );
        let mut this = Self {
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
            plans: PlanMemo::default(),
            carrier,
        };

        this.fix_friendship()?;
        this.ctx.cfg.settle_slots(this.target.has_generics());
        this.within = this.plan_within()?;
        this.rescale = this.plan_rescale()?;
        this.saturation = this.plan_saturation()?;
        this.step_hulls = this.plan_step()?;

        return Ok(this);
    }

    /// The check for a valid value, for the variable `value`.
    pub(crate) fn validation(&self) -> TokenStream {
        return self
            .ctx
            .cfg
            .validation
            .emit(&quote! { value })
            .to_token_stream();
    }

    /// The code that reads the number in `self`.
    pub(crate) fn self_raw(&self) -> TokenStream {
        return self.storage.extract(quote! { self.0 });
    }

    /// What to do with an invalid value in a function that can't return an
    /// error, such as `of`. `None` under `checked`: then there is no such
    /// function.
    pub(crate) fn fixed_form(&self) -> Option<Translation> {
        return translate(true, self.ctx.cfg.wide.panic_at, true);
    }

    /// Whether a function that checks a value and panics can really panic.
    /// Without a domain it can't.
    pub(crate) fn validation_panics(&self) -> bool {
        return self.ctx.cfg.validation.has_validation()
            || self.storage.write_panics();
    }

    /// The `#[track_caller]` of a function that can only panic when it stores
    /// the value.
    pub(crate) fn track_write(&self) -> Option<TokenStream> {
        return FnAttrs::of(self.storage.write_panics(), Output::Unmarked)
            .track_caller;
    }

    /// Whether a function that returns an error can still panic when it stores
    /// the value. Not if a value that can't be stored is never valid anyway.
    pub(crate) fn rejecting_write_panics(&self) -> bool {
        return self
            .storage
            .rejecting_write_panics(self.ctx.cfg.validation.has_validation());
    }

    /// The `#[track_caller]` for that.
    pub(crate) fn track_rejecting_write(&self) -> Option<TokenStream> {
        return FnAttrs::of(self.rejecting_write_panics(), Output::Unmarked)
            .track_caller;
    }

    /// The error in the return type of an operator. `None` if it doesn't return
    /// a `Result`.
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

    /// What an operator returns. `external` means that the code is outside an
    /// impl of the type, where it can't say `Self`.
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

    /// The function that makes a value from the result of an operator.
    pub(crate) fn constructor(
        &self,
        body: &Body,
        translation: Translation,
    ) -> Constructor {
        let or_panic = self.ctx.names.get(NumericName::OrPanic);
        return self.constructor_through(or_panic, body, translation);
    }

    /// The same for a method such as `pow`. If it panics, the message says that
    /// the result is not valid.
    pub(crate) fn result_constructor(
        &self,
        body: &Body,
        translation: Translation,
    ) -> Constructor {
        let result_or_panic = format_ident!("result_or_panic");
        return self.constructor_through(result_or_panic, body, translation);
    }

    /// The same, with `panicking` as the function that may panic.
    fn constructor_through(
        &self,
        panicking: Ident,
        body: &Body,
        translation: Translation,
    ) -> Constructor {
        let panicking = self.helper_path(&panicking, body.asked);
        return match (translation, body.fails) {
            (Translation::Unwrap, _) => Constructor::Panicking(panicking),
            (Translation::Pass, true) => {
                let (items, or_err) =
                    (&self.ctx.items, self.ctx.names.get(NumericName::OrErr));
                Constructor::Reporting(parse_quote! { #items::#or_err })
            }
            (Translation::Pass, false) => {
                if !self.ctx.cfg.validation.has_validation() {
                    Constructor::Unvalidated(panicking)
                }
                else if self.has_proven() {
                    let (items, proven) = (
                        &self.ctx.items,
                        self.ctx.names.get(NumericName::ProvenFn),
                    );
                    Constructor::Proven(parse_quote! { #items::#proven })
                }
                else {
                    Constructor::Direct
                }
            }
        };
    }

    /// The private function `name`, which checks a value. With a question, it
    /// is the variant that skips the check if the compiler says yes.
    pub(crate) fn helper_path(
        &self,
        name: &Ident,
        asked: Option<Question>,
    ) -> Path {
        let items = &self.ctx.items;
        let Some(question) = asked
        else {
            return parse_quote! { #items::#name };
        };
        let name = unless_closed(name);
        let code = question_code(question);
        return parse_quote! { #items::#name::<#code> };
    }

    /// The code that makes a value from the result of an operator.
    pub(crate) fn constructed(
        &self,
        body: &Body,
        translation: Translation,
        value: TokenStream,
    ) -> TokenStream {
        return self.built(self.constructor(body, translation), value);
    }

    /// The same for a method.
    pub(crate) fn result_constructed(
        &self,
        body: &Body,
        translation: Translation,
        value: TokenStream,
    ) -> TokenStream {
        return self.built(self.result_constructor(body, translation), value);
    }

    /// Calls the function on `value`.
    fn built(
        &self,
        construction: Constructor,
        value: TokenStream,
    ) -> TokenStream {
        return match construction.path() {
            Some(path) => quote! { #path(#value) },
            None => self.construct_self(value),
        };
    }

    /// An impl of the trait `path` for this type.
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

    /// The same, added to `out`.
    pub(crate) fn append_trait(
        &self,
        is_konst: bool,
        path: TokenStream,
        body: TokenStream,
        out: &mut TokenStream,
    ) {
        self.append_trait_with(is_konst, &[], &[], path, body, out);
    }

    /// The same, with more generic parameters and more requirements in the
    /// `where`.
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
        out.extend(quote! {
            #konst impl #impl_generics #path for #ty #where_clause {
                #body
            }
        });
    }

    /// Makes a value from a number that is known to be valid.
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

    /// The panic message for a failure.
    pub(crate) fn message(
        &self,
        failure: Failure,
    ) -> String {
        return self.ctx.messages.panic(failure);
    }

    /// The error type of `try_make` and `try_map`: the number itself, or the
    /// enum of `error = Name`. `try_of` has it too, except for a friend whose
    /// value may not fit: without an enum, its error is an `Option`.
    pub(crate) fn rejection(&self) -> TokenStream {
        let el = &self.el;
        return match &self.ctx.error {
            Some(error) => quote! { #error },
            None => quote! { #el },
        };
    }

    /// The error for the number `raw`.
    pub(crate) fn rejected(
        &self,
        raw: TokenStream,
    ) -> TokenStream {
        return match &self.ctx.error {
            Some(error) => quote! { #error::Invalid(#raw) },
            None => raw,
        };
    }

    /// The error if the value of a friend doesn't fit into the primitive, so
    /// that there is no number to return.
    pub(crate) fn unrepresentable(&self) -> TokenStream {
        return match &self.ctx.error {
            Some(error) => quote! { #error::Unrepresentable },
            None => quote! { ::core::option::Option::None },
        };
    }

    /// Whether there is a friend whose value may not fit into the primitive.
    pub(crate) fn narrows(&self) -> bool {
        let mut friends = self.ctx.cfg.friends.iter();
        return friends.any(|it| self.narrow_source(it).is_some());
    }

    /// The error if there is no result, such as after an overflow.
    pub(crate) fn no_result(&self) -> TokenStream {
        return match &self.ctx.error {
            Some(error) => quote! { #error::Arithmetic },
            None => quote! { ::core::option::Option::None },
        };
    }

    /// The body of every function that makes a value: checks the number `raw`
    /// as `check` says, makes the value, or does what `on_invalid` says. If the
    /// value could not be stored, that counts as invalid too.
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
        if let (Check::Validate, Some(stored)) =
            (&check, self.storage.refusable(&raw))
            && validation.checks()
        {
            let constructed = self.target.construct_storage(quote! { value });
            return validation.construct_stored(
                on_invalid,
                stored,
                constructed,
            );
        }
        return validation.construct(
            check,
            on_invalid,
            self.construct_self(raw),
        );
    }

    /// The same for a function that returns a pair. The number is already
    /// limited to the domain, so only debug builds check it.
    pub(crate) fn construction_paired(
        &self,
        raw: TokenStream,
        second: TokenStream,
    ) -> TokenStream {
        let validation = self.validate_call(&raw);
        let built = self.construct_self(raw);
        return validation.construct(
            Check::DebugOnly(CLAMP_VIOLATED),
            OnInvalid::Panic(CLAMP_VIOLATED.to_string()),
            quote! { (#built, #second) },
        );
    }

    /// The check for release builds. A small one is written right here, because
    /// that is faster than a call.
    fn validate(
        &self,
        raw: &TokenStream,
    ) -> Validation {
        if self.ctx.inline_validation {
            return self.ctx.cfg.validation.emit(raw);
        }
        return self.validate_call(raw);
    }

    /// The check as a call of `is_valid`. For debug builds and constants, where
    /// speed doesn't matter.
    pub(crate) fn validate_call(
        &self,
        raw: &TokenStream,
    ) -> Validation {
        let (items, is_valid) =
            (&self.ctx.items, self.ctx.names.get(NumericName::IsValidFn));
        return self
            .ctx
            .cfg
            .validation
            .emit_call(&quote! { #items::#is_valid }, raw);
    }

    /// A function that makes a value from a number that is always valid. Only
    /// debug builds check it, and `violated` is their message.
    pub(crate) fn debug_checked_constructor(
        &self,
        name: &Ident,
        violated: &'static str,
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
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(raw: #el) -> Self {
                #body
            }
        };
    }

    /// The integer primitive. Only for code that floats never use.
    pub(crate) fn repr(&self) -> N {
        return self.el.int().expect("integer-only emitter on a float type");
    }

    /// Whether the type has conversions to `target`. Bitflags have none to
    /// floats.
    fn cast_enabled(
        cfg: &Cfg,
        target: Num,
    ) -> bool {
        return matches!(target, Num::Int(_))
            || cfg.flags.has(NumericFlag::IntoFloat);
    }

    /// The primitives that the type can be converted to: those that can hold
    /// every value (`safe`), or the others. Each has a `cfg`, because `usize`
    /// differs between targets.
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

    /// Decides which primitives can hold every value.
    fn plan_casts(
        raw: Num,
        cfg: &Cfg,
    ) -> Conversions {
        if !cfg.flags.has(NumericFlag::Into)
            && !cfg.flags.has(NumericFlag::TryInto)
        {
            return Conversions::NONE;
        }
        let held = Self::held(raw, cfg);
        return Conversions::new(|target, width| {
            return Self::cast_enabled(cfg, target)
                && Self::lossless(raw, &held, target, width);
        });
    }

    /// Whether `target` can hold every value from `lo` to `hi`. A `u32` with
    /// `domain = 0..=100` fits into a `u8`.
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

    /// The smallest and the largest value that the type can hold. `None` if
    /// that is not known, or if other code could store anything. Your own
    /// functions don't matter: they only make the domain smaller.
    fn held(
        raw: Num,
        cfg: &Cfg,
    ) -> [Option<(Int, Int)>; Width::COUNT] {
        return Width::ALL.map(|width| {
            if !cfg.owns_value() || raw.int().is_none() {
                return None;
            }
            let domain = cfg.validation.resolved()?;
            return domain.values(width).ok()?.hull();
        });
    }

    /// Checks that the compiler does, such as the size of the type and the
    /// proofs for friends.
    fn ekran_declarations(&self) -> TokenStream {
        return [
            self.make_assertions(),
            self.ekran_within(),
            self.ekran_rescale(),
        ]
        .into_iter()
        .collect();
    }

    /// All methods of the type, and its private functions.
    fn ekran_items(
        &self,
        try_make_friend: TokenStream,
        mut helpers: OptionHelpers,
        impls: &mut TokenStream,
    ) -> syn::Result<TokenStream> {
        let core_bits = self.make_core_bits();
        let forwards = self.make_forwards(&mut helpers, impls);
        let items = [
            self.make_fn_conv_of(),
            self.make_rescale(),
            self.make_fn_make(),
            self.make_fn_raw(),
            self.make_fn_conv_into(),
            self.make_fn_conv_try_into_lossless(),
            self.make_fn_conv_try_into_lossy(),
            self.make_precedes(),
            self.make_first()?,
            self.make_counter(),
            self.make_make_clamped(),
            self.make_from_f64_clamped(),
            self.make_fn_make_try(),
            self.make_fn_make_or_panic(),
        ];
        let private = [
            self.make_is_valid(),
            self.make_or_panic(),
            self.make_or_err(),
            try_make_friend,
            self.make_proven(),
            self.make_within(),
            self.make_rescaled(),
            self.make_within_proofs(),
            self.make_friend_proofs(),
            self.make_rescale_hulls(),
            self.make_asked(&helpers),
            self.forward_items(helpers),
        ];
        let bit_access = self.ekran_bit_access_items();

        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        let private = self.carrier.body(quote! { #(#private)* });
        let carrier = self.carrier.items(private);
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

    /// The declaration of the hidden type with the private functions.
    pub(crate) fn ekran_carrier(&self) -> TokenStream {
        return self.carrier.declaration();
    }

    /// All trait impls.
    fn ekran_impls(
        &self,
        domain_consts: Option<&DomainConsts>,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        return [
            match self.el {
                Num::Int(_) => self.make_int_kin(domain_consts),
                Num::Float(_) => self.make_float_kin(domain_consts),
            },
            self.make_as_ref(),
            self.make_from_str(),
            self.make_serialize(),
            self.make_deserialize(),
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
            self.make_iterator_folds(),
            self.make_facet(),
            self.make_facet_forwards(helpers),
            self.make_facet_counter(),
        ]
        .into_iter()
        .collect();
    }

    /// The last line of the documentation of the type: its domain, and how it
    /// is stored.
    fn type_docs(&self) -> Option<syn::Attribute> {
        let domain = self.ctx.cfg.validation.summary()?;
        let storage = self.storage.layout_doc();
        let doc = format!("\n\ndomain = {domain}, storage = {storage}");
        return Some(parse_quote! { #[doc = #doc] });
    }

    /// Everything except the struct itself and its error types. `visibility` is
    /// the one of the struct.
    pub(crate) fn ekran(
        &self,
        visibility: &Visibility,
    ) -> syn::Result<TokenStream> {
        let domain_consts = self.domain_consts();
        let declarations = self.ekran_declarations();
        let (protocol, try_make_friend) = self.ekran_friendship(visibility);
        // The impls come first, because they decide which private functions are
        // needed.
        let mut helpers = OptionHelpers::default();
        let mut impls = self.ekran_impls(domain_consts.as_ref(), &mut helpers);
        let items = self.ekran_items(try_make_friend, helpers, &mut impls)?;

        return Ok(quote! {
            #declarations

            #protocol

            #items

            #impls
        });
    }
}
