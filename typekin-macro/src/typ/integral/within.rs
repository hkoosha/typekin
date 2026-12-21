//! `Within` friends of integral targets, and what every integral source
//! publishes through `IntKin` (`domain::within`, ADR 0026).
//!
//! A source publishes its raw type, its form per pointer width (or why it
//! has none), and for 8-bit raw types the table of its validation, all from
//! its API domain (`domain`, not `refine`; ADR 0006), and whether it vouches
//! for them. A target proves each wrapper friend in a constant that rustc
//! evaluates: the table against the target's own (accepted) validation when
//! both are const-callable, else the source's form against the target's
//! with the shared check. Primitive sources are decided here, at expansion.
//! The same machinery proves that `refine`'s callbacks reject every value
//! its set admits outside `domain`.

use proc_macro2::{
    Literal,
    TokenStream,
};
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::parse_quote;
use typekin_proof::within::{
    self,
    WITHIN_BUDGET,
};

use crate::domain::within::{
    Form,
    Opaque,
    subset,
};
use crate::typ::integral::flags::IntegralName;
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::base::{
    DomainConsts,
    Facet,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
};
use crate::zmachinery::zz_lib::{
    Check,
    Failure,
    Konsts,
    OnInvalid,
    callback_names,
    panic_with,
    unsafe_block,
};
use crate::zmachinery::zz_lit::declaration;
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::zz_values::{
    Int,
    N,
    Num,
    Width,
    by_width,
};

/// How a `Within` friend is proven.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WithinProof {
    /// Typekin proved a primitive source at expansion.
    Expanded,
    /// rustc evaluates the friend's proof constant at compile time, from an
    /// 8-bit primitive's table or from a wrapper's published constants.
    Compiled { index: usize, primitive: Option<N> },
}

/// One pointer width's verdict on a primitive source.
#[derive(Clone, Eq, PartialEq)]
enum Verdict {
    Proven,
    Refuted(String),
    Unproven(String),
}

impl Maker {
    // -------------------------------------------------------------------------
    // Source side

    /// A type's API domain. Publish the accepted extremes separately: a
    /// `refine` can change them without changing the form or table.
    pub(crate) fn make_within_source(
        &self,
        extremes: Option<&DomainConsts>,
    ) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let facet = cfg.facet.as_ref();
        let el = &self.el;
        let signed = self.repr().is_signed();
        let domain = Facet::proof(facet, "IntDomain");
        let table = self.within_table();
        let ty = &self.target.ident;
        let hash = declaration(ty);
        let values = Width::ALL.map(|width| {
            let source = self.source_form(width);
            let extremes = extremes.map(|it| it.builder(width));
            let value = quote! {
                #domain::new(#signed, #el::BITS)
                    #source
                    #table
                    #extremes
                    .with_declaration(#hash)
            };
            if !cfg.generates_unsafe(self.num) {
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
        let nightly = facet.is_some() && cfg.konst_for(&[Konsts::Facet]);
        let read = nightly.then(|| {
            let reader = Facet::proof(facet, "FieldReader");
            let body = self.construction(
                quote! { __value },
                Check::Validate,
                OnInvalid::None,
            );
            quote! {
                type Raw = #el;
                type Reader = #reader<Self>;

                #[inline(always)]
                fn read(__value: #el) -> ::core::option::Option<Self> {
                    #body
                }
            }
        });
        return self.impl_trait(
            nightly,
            Facet::proof(facet, "IntKin"),
            quote! {
                #(#constants)*
                #read
            },
        );
    }

    /// Fully qualified so that an inherent `DOMAIN` cannot stand in for
    /// the domain bound to `source` by the trait.
    pub(crate) fn int_domain(
        &self,
        source: impl ToTokens,
    ) -> TokenStream {
        let kin = Facet::proof(self.ctx.cfg.facet.as_ref(), "IntKin");
        return quote! { <#source as #kin>::DOMAIN };
    }

    /// `IntDomain::new` already covers every raw value. Narrow it only
    /// for an owned field: to a generated validation's own form (packed's)
    /// or what the API domain admits (`domain`, not `refine`).
    fn source_form(
        &self,
        width: Width,
    ) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if !cfg.owns_value() {
            return TokenStream::new();
        }
        let data = if let Some(form) = &cfg.source_form {
            form.tokens()
        }
        else if cfg.validation.has_validation() {
            match cfg.validation.api_form(self.repr(), width) {
                Ok(form) => form.tokens(),
                Err(reason) => {
                    let reason = cfg.opaque.as_ref().unwrap_or(&reason);
                    let ty = self.target.ident.unraw().to_string();
                    let reason = reason.describe(&ty);
                    return quote! { .with_no_form(#reason) };
                }
            }
        }
        else {
            return TokenStream::new();
        };
        let form = Facet::proof(cfg.facet.as_ref(), "Form");
        return quote! { .with_form(#form::new #data) };
    }

    /// What validation (the accepted domain) admits at `width`; a generated
    /// validation (packed's) gives its own reason for having no form.
    fn validation_form(
        &self,
        width: Width,
    ) -> Result<Form, Opaque> {
        let cfg = &self.ctx.cfg;
        let form = cfg.validation.form(self.repr(), width);
        return form.map_err(|it| cfg.opaque.clone().unwrap_or(it));
    }

    /// An 8-bit wrapper's API validation at every raw value, as
    /// `source_form` publishes it, when it is const-callable: entry `i`
    /// holds raw `i` (`u8`) or `i - 128` (`i8`).
    fn within_table(&self) -> TokenStream {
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
        if !cfg.validation.api_view().callbacks.is_empty()
            && !self.validation_konst()
        {
            return TokenStream::new();
        }
        let el = &self.el;
        let validation = match cfg.validation.refined() {
            true => cfg.validation.api_emit(&quote! { __value }),
            false => self.validate_call(&quote! { __value }),
        };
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

    // -------------------------------------------------------------------------
    // Target side: planning

    /// Every `Within` friend and its proof, made for the type whose domain
    /// stands for the friend's (its `via` type, else itself): primitive
    /// sources are decided now, and a refuted or unprovable one fails at
    /// its span.
    pub(crate) fn plan_within(
        &self
    ) -> syn::Result<Vec<(Friend, WithinProof)>> {
        let mut plan = Vec::new();
        let mut compiled = 0;
        for friend in &self.ctx.cfg.friends {
            if !friend.has(Capability::Within) {
                continue;
            }
            if self.target.is_target(friend.ty.path()) {
                return friend.ty.path().fail(
                    "a type is always within itself; remove this friend",
                );
            }
            let path = friend.domain_source();
            if self.target.is_target(path) {
                return path.fail(
                    "a type is always within itself; `via` must name another \
                    type",
                );
            }
            let proof = match (self.num, friend.domain_primitive()) {
                (Num::Float(_), _) => {
                    self.plan_float_within(friend, compiled)?
                }
                (Num::Int(_), Some(Num::Float(_))) => {
                    return friend
                        .capability(Capability::Within)
                        .expect("a `Within` friend")
                        .fail("`Within` cannot convert a float to an integer");
                }
                (Num::Int(_), Some(Num::Int(source))) => {
                    match self.decide_primitive(friend, source)? {
                        true => WithinProof::Expanded,
                        false => WithinProof::Compiled {
                            index: compiled,
                            primitive: Some(source),
                        },
                    }
                }
                (Num::Int(_), None) => WithinProof::Compiled {
                    index: compiled,
                    primitive: None,
                },
            };
            if let WithinProof::Compiled { .. } = proof {
                compiled += 1;
            }
            plan.push((friend.clone(), proof));
        }
        return Ok(plan);
    }

    /// The target's raw range at `width`.
    fn target_bounds(
        &self,
        width: Width,
    ) -> (Int, Int) {
        return self.repr().bounds_for_pointer_width(width);
    }

    /// The target's raw type, for the shared integer engines.
    fn int_raw(&self) -> TokenStream {
        let signed = self.repr().is_signed();
        let el = &self.el;
        return quote! { (#signed, #el::BITS) };
    }

    /// A primitive domain source at every width: `true` when proven,
    /// `false` when rustc proves it from the table (an 8-bit source, a
    /// target opaque at some width), an error when refuted at some width or
    /// unprovable.
    fn decide_primitive(
        &self,
        friend: &Friend,
        source: N,
    ) -> syn::Result<bool> {
        let label = friend.spelled();
        let verdicts = Width::ALL
            .map(|width| self.primitive_verdict(source, &label, width));
        if verdicts.iter().all(|it| *it == Verdict::Proven) {
            return Ok(true);
        }
        let refuted = verdicts
            .iter()
            .position(|it| matches!(it, Verdict::Refuted(_)));
        let tabled =
            matches!(source, N::U008 | N::I008) && self.validation_konst();
        let position = match (refuted, tabled) {
            (Some(position), _) => position,
            (None, true) => return Ok(false),
            (None, false) => verdicts
                .iter()
                .position(|it| *it != Verdict::Proven)
                .expect("a verdict that is not proven"),
        };
        let (Verdict::Refuted(text) | Verdict::Unproven(text)) =
            &verdicts[position]
        else {
            unreachable!("a failing verdict");
        };
        let message = match verdicts.iter().all(|it| *it == verdicts[position])
        {
            true => text.clone(),
            false => {
                format!("{text} at {}-bit pointer width", Width::ALL[position])
            }
        };
        return friend.domain_source().fail(message);
    }

    /// Whether every value of primitive `source` lies in the target at
    /// `width`; `label` names the friend in messages.
    fn primitive_verdict(
        &self,
        source: N,
        label: &str,
        width: Width,
    ) -> Verdict {
        let ty = self.target.ident.unraw();
        let refuted = |value: Int, head: String| {
            return Verdict::Refuted(message(&head, value));
        };
        let texts = ProofTexts::of(self, label);
        let target = match self.validation_form(width) {
            Ok(it) => it,
            Err(reason) => {
                let reason = reason.describe(&ty.to_string());
                return Verdict::Unproven(format!("{}{reason}", texts.cannot));
            }
        };
        let value = Int::from_sign_magnitude;
        let full = Form::full(source, width);
        return match subset(&full, &target, self.target_bounds(width)) {
            within::Verdict::Proven => Verdict::Proven,
            within::Verdict::Range(negative, magnitude) => {
                refuted(value(negative, magnitude), texts.range)
            }
            within::Verdict::Domain(negative, magnitude) => {
                refuted(value(negative, magnitude), texts.domain)
            }
            within::Verdict::Budget(steps) => {
                Verdict::Unproven(format!("{}{steps}", texts.budget))
            }
        };
    }

    /// The proof of `friend`, a `Within` friend.
    pub(crate) fn within_proof(
        &self,
        friend: &Friend,
    ) -> WithinProof {
        return self
            .within
            .iter()
            .find(|(it, _)| it == friend)
            .map(|(_, proof)| *proof)
            .expect("`Within` friends are planned");
    }

    /// Whether a generic target's proof of `friend` does not mention the
    /// target's parameters (or `Self`): neither its domain source nor, for
    /// the table tier, the target's validation. Such a proof is a free
    /// constant that `cargo check` evaluates, not an associated one forced
    /// where the target is instantiated.
    fn within_free(
        &self,
        friend: &Friend,
    ) -> bool {
        let target = &self.target;
        if !target.has_generics() {
            return false;
        }
        let path = friend.domain_source().to_token_stream();
        let validation = self.validation_konst()
            && target.uses_generic_names(self.validation());
        return !target.uses_generic_names(path) && !validation;
    }

    // -------------------------------------------------------------------------
    // Target side: emission

    /// The constructor of proven sources (`within`): no validation, which a
    /// `debug_assert!` still checks. Only a `Within` friend's `make` calls
    /// it: `Make`'s, or where `Make` reports failure, the `Within` trait's,
    /// which `of` calls.
    pub(crate) fn make_within(&self) -> TokenStream {
        if self.within.is_empty() {
            return TokenStream::new();
        }

        return self.debug_checked_constructor(
            &self.ctx.names.get(IntegralName::WithinFn),
            "typekin within proof violated",
            self.ctx.cfg.konst_for(&[Konsts::Friendship]),
        );
    }

    /// The seal conversion of a `Within` friend: the raw value of its
    /// domain source, cast losslessly once proven. A generic target's proof
    /// that mentions its parameters runs where the conversion is
    /// instantiated. A wrapper source that does not vouch for its domain
    /// (`unvouched_check`) is validated first.
    pub(crate) fn within_conversion(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let value = self.domain_source_raw(friend, self.el);
        let force = match self.within_proof(friend) {
            WithinProof::Compiled { index, .. }
                if self.target.has_generics() && !self.within_free(friend) =>
            {
                let items = &self.ctx.items;
                let proof =
                    self.ctx.names.get(IntegralName::WithinProof(index));
                Some(quote! { let () = #items::#proof; })
            }
            _ => None,
        };
        return match self.unvouched_check(friend) {
            Some(check) => quote! {
                #force
                let __raw = #value;
                #check
                return __raw;
            },
            None => quote! {
                #force
                return #value;
            },
        };
    }

    /// Whether `friend`'s domain source is a type whose published domain
    /// a proof reads (`typekin::proof`): any but a primitive.
    pub(crate) fn reads_published(
        &self,
        friend: &Friend,
    ) -> bool {
        return friend.domain_primitive().is_none();
    }

    /// The trust bit belongs to the very type the seal reads, including
    /// the target's generic arguments even in another type's impl.
    pub(crate) fn source_vouched(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return self.float_source_vouched(friend);
        }
        let path = friend.domain_source_path();
        let source = self.target.external_type(&parse_quote! { #path });
        let domain = self.int_domain(source);
        return quote! { #domain.is_vouched() };
    }

    /// Where a `Within` friend's wrapper source may not vouch for its
    /// domain, the check of `__raw`, its raw value, against the target's
    /// validation: a source that does not vouch is validated, and one whose
    /// value is invalid fails as `of` fails on an invalid value. rustc folds
    /// it away for a vouched source. Under `checked`, which may not panic,
    /// a constant rejects an unvouched source instead (`vouch_assertion`).
    fn unvouched_check(
        &self,
        friend: &Friend,
    ) -> Option<TokenStream> {
        if !self.reads_published(friend)
            || self.fixed_form().is_none()
            || !self.ctx.cfg.validation.has_validation()
        {
            return None;
        }
        let vouched = self.source_vouched(friend);
        // The seal is the friend's impl: `Self` is the source there.
        let items = &self.ctx.items;
        let is_valid = self.ctx.names.get(IntegralName::IsValidFn);
        let valid = self
            .ctx
            .cfg
            .validation
            .emit_call(&quote! { #items::#is_valid }, &quote! { __raw });
        let panic = panic_with(&self.ctx.messages.panic(Failure::Value));
        return Some(quote! {
            if !#vouched && !(#valid) {
                #panic
            }
        });
    }

    /// Whether `friend`'s conversion validates an unvouched source and can
    /// panic on its value (`unvouched_check`).
    pub(crate) fn within_checks_unvouched(
        &self,
        friend: &Friend,
    ) -> bool {
        return friend.has(Capability::Within)
            && self.unvouched_check(friend).is_some();
    }

    /// Under `checked`, where a `Within` friend's conversion may not
    /// validate, the statement of a proof constant that rejects a wrapper
    /// source that does not vouch for its domain.
    fn vouch_assertion(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if !self.reads_published(friend) || self.fixed_form().is_some() {
            return TokenStream::new();
        }
        let vouched = self.source_vouched(friend);
        let source = spelled(friend.domain_source());
        let target = self.target.ident.unraw();
        let panic = panic_with(&format!(
            "{source} not within {target}: published domain not vouched for"
        ));
        return quote! {
            if !#vouched {
                #panic
            }
        };
    }

    /// The raw value of `friend`'s domain source (a `Within`, `Rescale`, or
    /// `typekin` friend's), `as cast`.
    pub(crate) fn domain_source_raw(
        &self,
        friend: &Friend,
        cast: impl ToTokens,
    ) -> TokenStream {
        let value = self.domain_source_value(friend);
        return quote! { #value as #cast };
    }

    /// The raw value of `friend`'s domain source in its own type: a
    /// primitive's own value, else what its `raw` reads; a `via` friend
    /// converts into its `via` type with `Into` first.
    pub(crate) fn domain_source_value(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let path = &friend.domain_source_path();
        let source = self.target.external_type(&parse_quote! { #path });
        let friend_value = match &friend.via {
            Some(_) => {
                quote! { <Self as ::core::convert::Into<#source>>::into(self) }
            }
            None => quote! { self },
        };
        return match friend.domain_primitive() {
            Some(_) => friend_value,
            None => {
                let raw = self.ctx.names.get(IntegralName::RawFn);
                quote! { <#source>::#raw(#friend_value) }
            }
        };
    }

    /// The doc line on a `Within` friend's `make`.
    pub(crate) fn within_doc(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let values = match &friend.via {
            Some(via) => format!(
                "the source converts into `{}`, and every value of it",
                spelled(via)
            ),
            None => "every value of the source".to_string(),
        };
        let doc = format!(
            " Cannot fail validation: {values} lies in the target's domain."
        );
        return quote! { #[doc = #doc] };
    }

    /// The proof constants, one per friend rustc proves, except a generic
    /// target's free ones (`ekran_within`).
    pub(crate) fn make_within_proofs(&self) -> TokenStream {
        return self
            .within
            .iter()
            .filter_map(|(friend, proof)| {
                let WithinProof::Compiled { index, primitive } = proof
                else {
                    return None;
                };
                if self.within_free(friend) {
                    return None;
                }
                let name =
                    self.ctx.names.get(IntegralName::WithinProof(*index));
                let body = self.within_proof_body(friend, *primitive);
                let vouch = self.vouch_assertion(friend);
                return Some(quote! {
                    #[doc(hidden)]
                    const #name: () = {
                        #vouch
                        #body
                    };
                });
            })
            .collect();
    }

    /// Force a non-generic target's proofs, implied checks, `refine` proof,
    /// and closure enumerations during `cargo check`. For a generic target
    /// only the free proofs (`within_free`) can be forced here.
    pub(crate) fn ekran_within(&self) -> TokenStream {
        if self.target.has_generics() {
            return self
                .within
                .iter()
                .filter_map(|(friend, proof)| {
                    let WithinProof::Compiled { primitive, .. } = proof
                    else {
                        return None;
                    };
                    if !self.within_free(friend) {
                        return None;
                    }
                    let body = self.within_proof_body(friend, *primitive);
                    let vouch = self.vouch_assertion(friend);
                    return Some(quote! {
                        const _: () = {
                            #vouch
                            #body
                        };
                    });
                })
                .collect();
        }
        let names = &self.ctx.names;
        let items = &self.ctx.items;
        let proofs = self.within.iter().filter_map(|(_, proof)| match proof {
            WithinProof::Compiled { index, .. } => {
                Some(names.get(IntegralName::WithinProof(*index)))
            }
            WithinProof::Expanded => None,
        });
        let implied = self
            .typekin_friends()
            .map(|(index, _)| names.get(IntegralName::TypekinImplied(index)));
        let refine = self.ctx.cfg.validation.escapes().map(|_| {
            let name = names.get(IntegralName::RefineProof);
            return quote! { const _: () = #items::#name; };
        });
        let closure = (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)));
        return quote! {
            #(const _: () = #items::#proofs;)*
            #(const _: &[::core::primitive::bool] = #items::#implied;)*
            #refine
            #(const _: () = #items::#closure;)*
        };
    }

    /// The proof that the accepted validation's callbacks reject every
    /// value the `refine` set admits outside `domain` (ADR 0006), where it
    /// admits some: an associated constant rustc evaluates, calling the
    /// root's callbacks (where validation is const), then `refine`'s, on
    /// each of those values (`ValidationCfg::escapes`) at the pointer width
    /// compiled for, and failing with the first they all accept. A
    /// non-generic type forces it during `cargo check` (`ekran_within`), a
    /// generic one where a constructor is instantiated (`refine_force`).
    pub(crate) fn make_refine_proof(&self) -> TokenStream {
        let validation = &self.ctx.cfg.validation;
        let Some(escapes) = validation.escapes()
        else {
            return TokenStream::new();
        };
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::RefineProof);
        // The root's callbacks run first, as the accepted validation runs
        // them, where validation is const: they are then `const fn`.
        let callbacks = match self.validation_konst() {
            true => &validation.callbacks,
            false => validation.refine_callbacks(),
        };
        let accepts = validation.calls(callbacks, &quote! { __value });
        let head = format!(
            "{}: refine not within domain: value not in {} accepted by {}: ",
            self.target.ident.unraw(),
            validation.api_domain_text(),
            callback_names(callbacks),
        );
        let counterexample = match self.repr().is_signed() {
            true => {
                quote! { (__value < 0, __value.unsigned_abs() as ::core::primitive::u128) }
            }
            false => quote! { (false, __value as ::core::primitive::u128) },
        };
        let within = Facet::proof(self.ctx.cfg.facet.as_ref(), "within");
        let checks = escapes.each_ref().map(|form| {
            if form.pieces.is_empty() {
                return TokenStream::new();
            }
            let step = Literal::u128_suffixed(form.modulus);
            let pieces = form.pieces.iter().map(|piece| {
                let negative = piece.lo.is_negative();
                let magnitude = Literal::u128_suffixed(piece.lo.magnitude());
                let members = Literal::u128_suffixed(form.members(piece));
                return quote! { (#negative, #magnitude, #members) };
            });
            return quote! {
                let __pieces: &[(::core::primitive::bool, ::core::primitive::u128, ::core::primitive::u128)] = &[#(#pieces),*];
                let __step = #step as #el;
                let mut __piece = 0usize;
                while __piece < __pieces.len() {
                    let (__negative, __magnitude, __members) = __pieces[__piece];
                    let mut __value = if __negative {
                        (0 as #el).wrapping_sub(__magnitude as #el)
                    }
                    else {
                        __magnitude as #el
                    };
                    let mut __member = 0u128;
                    while __member < __members {
                        if #accepts {
                            #within::refute(#head, #counterexample);
                        }
                        __value = __value.wrapping_add(__step);
                        __member += 1;
                    }
                    __piece += 1;
                }
            };
        });
        let check = per_width_statement(checks);
        return quote! {
            #[doc(hidden)]
            const #name: () = { #check };
        };
    }

    /// The statements that force a generic type's `refine` proof
    /// (`make_refine_proof`) and closure enumerations
    /// (`make_closure_proofs`) in a constructor, where it is instantiated.
    pub(crate) fn forced_proofs(&self) -> TokenStream {
        if !self.target.has_generics() {
            return TokenStream::new();
        }
        let items = &self.ctx.items;
        let names = &self.ctx.names;
        let refine = self.ctx.cfg.validation.escapes().map(|_| {
            return names.get(IntegralName::RefineProof);
        });
        let closure = (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)));
        return refine
            .into_iter()
            .chain(closure)
            .map(|name| quote! { let () = #items::#name; })
            .collect();
    }

    /// The integer domain of a wrapper, or the full table of an 8-bit
    /// primitive whose proof must run the target's callbacks.
    pub(crate) fn int_within_source(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        let Some(source) = primitive
        else {
            return self.int_domain(friend.domain_source_path());
        };
        let domain = Facet::proof(self.ctx.cfg.facet.as_ref(), "IntDomain");
        let signed = source.is_signed();
        return quote! {
            #domain::<()>::new(#signed, #source::BITS).with_table(&[true; 256])
        };
    }

    /// The proof constant's body, associated or free. Only the validation
    /// needs the expansion: the engines walk the table and check the forms.
    fn within_proof_body(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return self.float_within_proof(friend);
        }
        let source = self.int_within_source(friend, primitive);
        let raw = self.int_raw();
        let within = Facet::proof(self.ctx.cfg.facet.as_ref(), "within");
        let ProofTexts {
            range,
            domain,
            cannot,
            budget,
        } = ProofTexts::new(self, friend);
        let form = primitive.is_none().then(|| {
            let checks = Width::ALL.map(|width| {
                let target = match self.validation_form(width) {
                    Ok(it) => {
                        let data = it.tokens();
                        quote! { ::core::result::Result::Ok(#data) }
                    }
                    Err(it) => {
                        let ty = self.target.ident.unraw().to_string();
                        let reason = it.describe(&ty);
                        quote! { ::core::result::Result::Err(#reason) }
                    }
                };
                return quote! {
                    #within::int_from_int(
                        __source, #raw, #target,
                        (#range, #domain, #cannot, #budget),
                    );
                };
            });
            return per_width_statement(checks);
        });
        if !self.validation_konst() {
            let form =
                form.expect("primitive table proofs need const validation");
            return quote! { let __source = &#source; #form };
        }
        let walk = self.within_table_walk(friend, &domain);
        let otherwise = form.map(|it| quote! { else { #it } });
        return quote! {
            let __source = &#source;
            if let ::core::option::Option::Some(__table @ _) =
                #within::table(__source, #raw, ::core::option::Option::Some(#range))
            {
                #walk
            }
            #otherwise
        };
    }

    /// Run an integer or floating target's validation on the admitted
    /// values of an 8-bit source. A generic target's free proof cannot
    /// name the carrier, so it spells out validation instead.
    pub(crate) fn within_table_walk(
        &self,
        friend: &Friend,
        domain: &str,
    ) -> TokenStream {
        let validation = if self.within_free(friend) {
            self.validation()
        }
        else {
            self.validate_call(&quote! { __value }).into_token_stream()
        };
        let within = Facet::proof(self.ctx.cfg.facet.as_ref(), "within");
        let el = &self.el;
        return quote! {
            let mut __values = __table;
            while let ::core::option::Option::Some(__raw @ _) = __values.next_value() {
                let __value = __raw as #el;
                #within::table_check(__raw, #validation, #domain);
            }
        };
    }
}

impl Maker {
    // -------------------------------------------------------------------------
    // `typekin` friends

    /// The `typekin` friends, numbered in friend order.
    pub(crate) fn typekin_friends(
        &self
    ) -> impl Iterator<Item = (usize, &Friend)> {
        return self
            .ctx
            .cfg
            .friends
            .iter()
            .filter(|it| it.typekin.is_some())
            .enumerate();
    }

    /// `friend`'s number among the `typekin` friends, if it is one.
    pub(crate) fn typekin_index(
        &self,
        friend: &Friend,
    ) -> Option<usize> {
        return self
            .typekin_friends()
            .find(|(_, it)| *it == friend)
            .map(|(index, _)| index);
    }

    /// A type always admits its own values: the target as its own
    /// `typekin` friend fails at the marker.
    pub(crate) fn check_typekin_targets(&self) -> syn::Result<()> {
        for (_, friend) in self.typekin_friends() {
            let marker = friend.typekin.as_ref().expect("a typekin friend");
            if self.target.is_target(friend.ty.path()) {
                return marker.fail(
                    "a type always admits its own values; remove `typekin`",
                );
            }
            if let Some(via) = &friend.via
                && self.target.is_target(via)
            {
                return via.fail(
                    "a type always admits its own values; `via` must name \
                    another type",
                );
            }
        }
        return Ok(());
    }

    /// Per `typekin` friend: which checks its domain implies, and the
    /// constructor its `make` calls.
    pub(crate) fn make_typekin_friends(&self) -> TokenStream {
        return self
            .typekin_friends()
            .map(|(index, friend)| {
                let implied = self.typekin_implied(index, friend);
                let constructor = self.typekin_constructor(index, friend);
                return quote! {
                    #implied
                    #constructor
                };
            })
            .collect();
    }

    /// The doc line on a `typekin` friend's `make`.
    pub(crate) fn typekin_doc(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let doc = match &friend.via {
            Some(via) => format!(
                " Converts into `{}`, then skips each check of the target \
                implied by its domain.",
                spelled(via)
            ),
            None => " Skips each check of the target implied by the source's \
                     domain."
                .to_string(),
        };
        return quote! { #[doc = #doc] };
    }

    /// The constructors a `typekin` friend's `make` and `try_make` call in
    /// place of `or_panic` and `try_make_friend` (or `or_err`, where
    /// construction reports failure instead): the type's validation, each
    /// check the friend's domain implies skipped where the source vouches
    /// for that domain (`typekin::proof`).
    fn typekin_constructor(
        &self,
        index: usize,
        friend: &Friend,
    ) -> TokenStream {
        let names = &self.ctx.names;
        let name = names.get(IntegralName::TypekinFn(index));
        let implied = names.get(IntegralName::TypekinImplied(index));
        let vouched = self.source_vouched(friend);
        let items = &self.ctx.items;
        let validation = || {
            return self.ctx.cfg.validation.emit_skipping(
                &quote! { __it },
                |i| quote! { (#vouched && #items::#implied[#i]) },
            );
        };
        if self.ctx.failure.is_some() {
            return self.or_err_fn(&name, validation, true);
        }
        let try_name = names.get(IntegralName::TypekinTryFn(index));
        let or_panic = self.or_panic_fn(&name, validation, true);
        let try_make = self.try_make_friend_fn(&try_name, validation, true);
        return quote! {
            #or_panic
            #try_make
        };
    }

    /// `IMPLIED_{index}`: per check of the type's validation
    /// (callbacks first, then the domain's conjuncts), whether every value
    /// `friend` holds passes it, so that its `make` skips it. Where the
    /// friend also compares or computes (`typekin_exact`), evaluating it
    /// fails unless every value it holds fits the raw type.
    fn typekin_implied(
        &self,
        index: usize,
        friend: &Friend,
    ) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return self.float_typekin_implied(index, friend);
        }
        let name = self.ctx.names.get(IntegralName::TypekinImplied(index));
        let values = Width::ALL.map(|width| {
            let tiers = self.typekin_tiers(friend, width);
            return quote! { &{ #tiers } };
        });
        return per_width_const(
            &TokenStream::new(),
            &name,
            &quote! { &'static [::core::primitive::bool] },
            values,
        );
    }

    /// Integer `Make` tests the range before casting. Comparisons and
    /// arithmetic, and all float conversions, require an exact cast.
    pub(crate) fn typekin_exact(
        &self,
        friend: &Friend,
    ) -> bool {
        if matches!(self.num, Num::Float(_)) {
            return true;
        }
        return [
            Capability::Rel,
            Capability::Math,
            Capability::Bit,
        ]
        .into_iter()
        .any(|it| friend.has(it));
    }

    /// The seal conversion of a `typekin` friend: its domain source's raw
    /// value, cast, never `Into` (ADR 0025). Where the friend compares or
    /// computes, its implied checks prove the cast exact, so a generic
    /// target evaluates them here; `make` tests the range itself
    /// (`Maker::friend_narrow`).
    pub(crate) fn typekin_conversion(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let value = self.domain_source_raw(friend, self.el);
        let force = (self.typekin_exact(friend) && self.target.has_generics())
            .then(|| {
                let items = &self.ctx.items;
                let index =
                    self.typekin_index(friend).expect("a typekin friend");
                let implied =
                    self.ctx.names.get(IntegralName::TypekinImplied(index));
                quote! { let _: ::core::primitive::usize = #items::#implied.len(); }
            });
        return quote! {
            #force
            return #value;
        };
    }

    /// The implied checks at `width`, as an array: exact from an 8-bit
    /// source's table where the checks are const-callable, else from the
    /// source's form against each domain conjunct's. Values outside the raw
    /// type never reach the checks, `make` rejects them first; where the
    /// friend must convert exactly they fail evaluation instead.
    fn typekin_tiers(
        &self,
        friend: &Friend,
        width: Width,
    ) -> TokenStream {
        let source = self.int_domain(friend.domain_source_path());
        let raw = self.int_raw();
        let within = Facet::proof(self.ctx.cfg.facet.as_ref(), "within");
        let validation = &self.ctx.cfg.validation;
        let callbacks = validation.callbacks.len();
        let conjuncts = validation
            .resolved()
            .map(|it| it.emit_conjuncts(width, &quote! { __value }))
            .unwrap_or_default();
        let count = callbacks + conjuncts.len();
        let callback_checks = validation
            .callbacks
            .iter()
            .enumerate()
            .filter(|_| self.validation_konst())
            .map(|(i, it)| (i, validation.call(it, &quote! { __value })))
            .collect::<Vec<_>>();
        let conjunct_checks = conjuncts
            .into_iter()
            .enumerate()
            .map(|(i, it)| (callbacks + i, it))
            .collect::<Vec<_>>();
        let (loss, exact) = if self.typekin_exact(friend) {
            let ExactTexts {
                lossy,
                cannot,
                budget,
            } = ExactTexts::new(self, friend);
            (
                quote! { ::core::option::Option::Some(#lossy) },
                quote! { ::core::option::Option::Some((#lossy, #cannot, #budget)) },
            )
        }
        else {
            (
                quote! { ::core::option::Option::None },
                quote! { ::core::option::Option::None },
            )
        };
        let table = self.typekin_table_tier(&callback_checks, &conjunct_checks);
        let forms = validation
            .resolved()
            .map(|it| it.conjunct_values(width))
            .unwrap_or_default();
        let checks = forms.into_iter().enumerate().filter_map(|(i, form)| {
            let target = form.ok()?.tokens();
            let index = callbacks + i;
            return Some(quote! { (#index, #target) });
        });
        return quote! {
            let __source = &#source;
            let mut __implied = [false; #count];
            if let ::core::option::Option::Some(__table @ _) =
                #within::table(__source, #raw, #loss)
            {
                #table
            }
            else {
                #within::int_implied(
                    __source, #raw, #exact, &[#(#checks),*], &mut __implied,
                );
            }
            __implied
        };
    }

    /// Each check is implied when every value the table admits within the
    /// raw type passes it, tested as validation runs it: each domain
    /// conjunct (its index, its condition on `value`) on every such value,
    /// each callback only on values every conjunct and every earlier
    /// callback passed. The shared table walk handles out-of-range values.
    fn typekin_table_tier(
        &self,
        callbacks: &[(usize, TokenStream)],
        conjuncts: &[(usize, TokenStream)],
    ) -> TokenStream {
        let el = &self.el;
        let start = callbacks.iter().chain(conjuncts).map(|(index, _)| {
            return quote! { __implied[#index] = true; };
        });
        let conjunct_tests = conjuncts.iter().map(|(index, check)| {
            return quote! {
                if !(#check) {
                    __implied[#index] = false;
                }
            };
        });
        let callback_tests = (!callbacks.is_empty()).then(|| {
            let chain = callbacks.iter().map(|(index, check)| {
                return quote! {
                    if !(#check) {
                        __implied[#index] = false;
                    }
                };
            });
            let chain = quote! { #(#chain)else* };
            if conjuncts.is_empty() {
                return chain;
            }
            let admitted = conjuncts.iter().map(|(_, check)| check);
            return quote! {
                if #((#admitted))&&* {
                    #chain
                }
            };
        });
        return quote! {
            #(#start)*
            let mut __values = __table;
            while let ::core::option::Option::Some(__raw @ _) = __values.next_value() {
                let __value = __raw as #el;
                #(#conjunct_tests)*
                #callback_tests
            }
        };
    }
}

/// The message heads of a `typekin` friend's proof that it converts
/// exactly, each followed by its context (ADR 0007).
struct ExactTexts {
    /// "S -> T is lossy: value outside u8: ", before a value outside the
    /// raw type.
    lossy: String,
    /// "cannot prove S -> T lossless: ", before a reason.
    cannot: String,
    /// "cannot prove S -> T lossless: steps above the subdomain proof
    /// budget of 65536: ", before the steps the check needs.
    budget: String,
}

impl ExactTexts {
    fn new(
        maker: &Maker,
        friend: &Friend,
    ) -> Self {
        let label = friend.spelled();
        let ty = maker.target.ident.unraw();
        let cannot = format!("cannot prove {label} -> {ty} lossless: ");
        return Self {
            lossy: format!(
                "{label} -> {ty} is lossy: value outside {}: ",
                maker.el.name()
            ),
            budget: format!(
                "{cannot}steps above the subdomain proof budget of \
                {WITHIN_BUDGET}: "
            ),
            cannot,
        };
    }
}

/// The message parts of one friend's proof: static heads, each followed by
/// its context (ADR 0007).
struct ProofTexts {
    /// "S not within T: value outside u8: ", before a counterexample
    /// outside the raw range.
    range: String,
    /// "S not within T: value not in 1..=9: ", before one validation
    /// rejects.
    domain: String,
    /// "cannot prove S within T: ", before a reason.
    cannot: String,
    /// "cannot prove S within T: steps above the subdomain proof budget of
    /// 65536: ", before the steps the check needs.
    budget: String,
}

impl ProofTexts {
    fn new(
        maker: &Maker,
        friend: &Friend,
    ) -> Self {
        return Self::of(maker, &friend.spelled());
    }

    /// The texts of a proof that `source`, as messages name it, lies in
    /// `maker`'s target.
    fn of(
        maker: &Maker,
        source: &str,
    ) -> Self {
        let ty = maker.target.ident.unraw();
        let refuted = format!("{source} not within {ty}: value");
        let cannot = format!("cannot prove {source} within {ty}: ");
        return Self {
            range: format!("{refuted} outside {}: ", maker.el.name()),
            domain: format!(
                "{refuted} {}: ",
                maker
                    .ctx
                    .cfg
                    .validation
                    .verdict()
                    .unwrap_or_else(|| "rejected".to_string())
            ),
            budget: format!(
                "{cannot}steps above the subdomain proof budget of \
                {WITHIN_BUDGET}: "
            ),
            cannot,
        };
    }
}

/// `head`, then `value` in decimal, as the generated proofs write them.
fn message(
    head: &str,
    value: Int,
) -> String {
    let mut text = within::Text::new();
    text.push(head);
    text.push_value((value.is_negative(), value.magnitude()));
    return text.as_str().to_string();
}

/// `#vis const #name: #ty = #value;`, once, or once per pointer width
/// when the values differ.
pub(crate) fn per_width_const(
    vis: &TokenStream,
    name: &proc_macro2::Ident,
    ty: &TokenStream,
    values: [TokenStream; Width::COUNT],
) -> TokenStream {
    let items = by_width(values).into_iter().map(|(cfg, value)| {
        return quote! {
            #cfg
            #vis const #name: #ty = #value;
        };
    });
    return quote! { #(#items)* };
}

/// One statement, or one per pointer width when they differ.
fn per_width_statement(statements: [TokenStream; Width::COUNT]) -> TokenStream {
    let statements = by_width(statements);
    if let [(_, statement)] = &statements[..] {
        return statement.clone();
    }
    let items = statements.into_iter().map(|(cfg, statement)| {
        return quote! {
            #cfg
            let () = { #statement };
        };
    });
    return quote! { #(#items)* };
}
