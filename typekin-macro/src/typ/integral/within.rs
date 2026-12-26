//! `Within` friends of integral targets, and what every integral source
//! publishes through `IntKin` (`domain::within`, ADR 0026).
//!
//! A source publishes its raw type, its form per pointer width (or why it
//! has none), and for 8-bit raw types the table of its validation, all from
//! its domain, and whether it vouches for them. A target proves each typekin
//! friend in a constant that rustc evaluates: the table against the target's
//! own validation when both are const-callable, else the source's form
//! against the target's with the shared check. Primitive sources are decided
//! here, at expansion.

use proc_macro2::TokenStream;
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::parse_quote;
use typekin_proof::internal::int_within::{
    self,
    WITHIN_BUDGET,
};
use typekin_proof::internal::message::Message;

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
use crate::zmachinery::friend::{
    Capability,
    Friend,
};
use crate::zmachinery::lib::{
    Failure,
    Konsts,
    panic_with,
    unsafe_block,
};
use crate::zmachinery::lit::declaration;
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::MkErr;
use crate::zmachinery::values::{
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
    /// 8-bit primitive's table or from a type's published constants.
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

    /// A type's domain, with its extremes: a visible field widens the form
    /// and the table to every raw value, not the extremes.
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
        return self.impl_trait(
            false,
            Facet::proof(facet, "IntKin"),
            quote! { #(#constants)* },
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
    fn validation_form(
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

    // -------------------------------------------------------------------------
    // Target side: planning

    /// Every `Within` friend and its proof: primitive sources are decided
    /// now, and a refuted or unprovable one fails at its span.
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
            let proof = match (self.num, friend.source_primitive()) {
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
        return raw_int(self.el, self.ctx.cfg.facet.as_ref());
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
        return friend.ty.path().fail(message);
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
        let full = Form::full(source, width);
        return match subset(&full, &target, self.target_bounds(width)) {
            int_within::Verdict::Proven => Verdict::Proven,
            int_within::Verdict::Range(it) => refuted(it.into(), texts.range),
            int_within::Verdict::Domain(it) => refuted(it.into(), texts.domain),
            int_within::Verdict::Budget(steps) => {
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
        let path = friend.ty.path().to_token_stream();
        let validation = self.validation_konst()
            && target.uses_generic_names(self.validation());
        return !target.uses_generic_names(path) && !validation;
    }

    // -------------------------------------------------------------------------
    // Target side: emission

    /// The constructor of proven sources (`within`): no validation, which a
    /// `debug_assert!` still checks. A `Within` friend's `make` calls it
    /// (`Make`'s, or where `Make` reports failure, the `Within` trait's,
    /// which `of` calls), and a `Make` friend's where its domain proves
    /// validation (`implies`).
    pub(crate) fn make_within(&self) -> TokenStream {
        let implies = self.published_friends().any(|(_, it)| self.implies(it));
        if self.within.is_empty() && !implies {
            return TokenStream::new();
        }

        return self.debug_checked_constructor(
            &self.ctx.names.get(IntegralName::WithinFn),
            "typekin within proof violated",
            self.ctx.cfg.konst_for(&[Konsts::Friendship]),
        );
    }

    /// The seal conversion of a `friend` or a primitive: its raw value, cast.
    /// Where the type does not vouch for its values, they are checked first,
    /// as a `mapped` value is: a `Within` friend against this type's
    /// validation, any other for whether it fits the raw type. A generic
    /// target's proof that mentions its parameters runs where the conversion
    /// is instantiated.
    pub(crate) fn published_conversion(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let force = self.forced_friend_proof(friend);
        if !self.conversion_panics(friend) {
            let value = self.source_raw(friend, self.el);
            return quote! {
                #force
                return #value;
            };
        }
        let el = &self.el;
        let value = self.source_value(friend);
        let fits = matches!(self.num, Num::Int(_)).then(|| {
            let fits = published_fits(self.el, &self.friend_domain(friend));
            let panic = self.outside_published(friend);
            return quote! {
                let __fits = #fits;
                if !__fits {
                    #panic
                }
            };
        });
        let validated = (friend.has(Capability::Within)
            && self.ctx.cfg.validation.has_validation())
        .then(|| {
            let valid = self.validate_call(&quote! { __raw });
            let panic = panic_with(&self.ctx.messages.panic(Failure::Value));
            return quote! {
                if !(#valid) {
                    #panic
                }
            };
        });
        let unvouched = self.unvouched(friend);
        return quote! {
            #force
            let __wide = #value;
            let __raw = __wide as #el;
            if #unvouched {
                #fits
                #validated
            }
            return __raw;
        };
    }

    /// Whether the seal conversion of `friend` can panic: it checks a value
    /// that its type does not vouch for, and has no other way to report it.
    /// `Make` alone reports it through its own range test and validation.
    pub(crate) fn conversion_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        if !self.reads_published(friend) {
            return false;
        }
        let within = friend.has(Capability::Within);
        return match self.num {
            Num::Int(_) => within || self.converts_exactly(friend),
            Num::Float(_) => within && self.ctx.cfg.validation.has_validation(),
        };
    }

    /// The published domain of `friend`, named as another type's impl names
    /// it.
    pub(crate) fn friend_domain(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return self.float_friend_domain(friend);
        }
        let path = friend.source_path();
        return self
            .int_domain(self.target.external_type(&parse_quote! { #path }));
    }

    /// Whether `friend`'s type does not vouch for its values, a constant.
    pub(crate) fn unvouched(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let domain = self.friend_domain(friend);
        return quote! { const { !#domain.is_vouched() } };
    }

    /// The panic on a value that `friend`'s type published wrongly.
    pub(crate) fn outside_published(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let target = self.target.ident.unraw().to_string();
        return outside_published(friend, &target);
    }

    /// The statement that evaluates `friend`'s proof where the conversion is
    /// instantiated: for a generic target, a proof that mentions its
    /// parameters. Every other proof is a constant `cargo check` evaluates
    /// (`ekran_within`).
    pub(crate) fn forced_friend_proof(
        &self,
        friend: &Friend,
    ) -> Option<TokenStream> {
        if !self.target.has_generics() {
            return None;
        }
        let name = if friend.has(Capability::Within) {
            match self.within_proof(friend) {
                WithinProof::Compiled { index, .. }
                    if !self.within_free(friend) =>
                {
                    IntegralName::WithinProof(index)
                }
                _ => return None,
            }
        }
        else if self.has_exact_proof(friend) && !self.friend_free(friend) {
            IntegralName::FriendProof(self.published_index(friend))
        }
        else {
            return None;
        };
        let items = &self.ctx.items;
        let proof = self.ctx.names.get(name);
        return Some(quote! { let () = #items::#proof; });
    }

    /// Whether `friend` is a type whose published domain a proof reads
    /// (`typekin::proof`): neither a primitive, nor the target, nor a
    /// `mapped` type.
    pub(crate) fn reads_published(
        &self,
        friend: &Friend,
    ) -> bool {
        return friend.conv.is_none()
            && friend.source_primitive().is_none()
            && !self.target.is_target(friend.ty.path());
    }

    /// The friends that read a published domain and are no `Within` ones,
    /// numbered in friend order: friend `n` has `IMPLIED_{n}`, and
    /// `FRIEND_PROOF_{n}` where its values must fit (`converts_exactly`).
    fn published_friends(&self) -> impl Iterator<Item = (usize, &Friend)> {
        return self
            .ctx
            .cfg
            .friends
            .iter()
            .filter(|it| {
                return self.reads_published(it) && !it.has(Capability::Within);
            })
            .enumerate();
    }

    /// The number of `friend` among `published_friends`.
    fn published_index(
        &self,
        friend: &Friend,
    ) -> usize {
        return self
            .published_friends()
            .find(|(_, it)| *it == friend)
            .map(|(index, _)| index)
            .expect("a friend with a published domain");
    }

    /// Whether `friend`'s type does not mention the parameters of a generic
    /// target (or `Self`).
    fn friend_free(
        &self,
        friend: &Friend,
    ) -> bool {
        let path = friend.ty.path().to_token_stream();
        return !self.target.uses_generic_names(path);
    }

    /// Whether every value of `friend` must fit the raw type exactly, which
    /// a constant proves: for comparisons, arithmetic, and bit operations,
    /// which have no way to fail; for a float target, where a rounded value
    /// would be validated; and where an unvalidated type with an
    /// `error = Name` has no variant to report a misfit.
    fn converts_exactly(
        &self,
        friend: &Friend,
    ) -> bool {
        let computes = [
            Capability::Rel,
            Capability::Math,
            Capability::Bit,
        ]
        .into_iter()
        .any(|it| friend.has(it));
        let unreported = self.ctx.error.is_some()
            && !self.ctx.cfg.validation.has_validation();
        return computes
            || (friend.has(Capability::Make)
                && (matches!(self.num, Num::Float(_)) || unreported));
    }

    /// Whether a constant proves that every value `friend` publishes fits.
    fn has_exact_proof(
        &self,
        friend: &Friend,
    ) -> bool {
        return self.reads_published(friend) && self.converts_exactly(friend);
    }

    /// Whether the range test of `Make` reads `friend` in its own type.
    pub(crate) fn narrows_published(
        &self,
        friend: &Friend,
    ) -> bool {
        return self.reads_published(friend) && !self.converts_exactly(friend);
    }

    /// Whether `friend`'s domain can prove this type's validation, which
    /// `IMPLIED_{n}` then decides for a vouched one: a `Make` friend, and a validation
    /// without functions whose values are known at every width.
    pub(crate) fn implies(
        &self,
        friend: &Friend,
    ) -> bool {
        if !self.reads_published(friend)
            || !friend.has(Capability::Make)
            || friend.has(Capability::Within)
            || !self.ctx.cfg.validation.has_validation()
        {
            return false;
        }
        return match self.num {
            Num::Float(_) => self.float_form().is_ok(),
            Num::Int(_) => Width::ALL
                .into_iter()
                .all(|width| self.validation_form(width).is_ok()),
        };
    }

    /// `IMPLIED_{n}`, as generated code names it.
    pub(crate) fn implied_const(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let items = &self.ctx.items;
        let index = self.published_index(friend);
        let name = self.ctx.names.get(IntegralName::Implied(index));
        return quote! { #items::#name };
    }

    /// The constants of `published_friends`: `FRIEND_PROOF_{n}`, except a
    /// generic target's free ones (`ekran_within`), and `IMPLIED_{n}`.
    pub(crate) fn make_friend_proofs(&self) -> TokenStream {
        let mut stream = TokenStream::new();
        for (index, friend) in self.published_friends() {
            if self.converts_exactly(friend)
                && (!self.target.has_generics() || !self.friend_free(friend))
            {
                let name = self.ctx.names.get(IntegralName::FriendProof(index));
                let body = self.friend_proof_body(friend);
                stream.extend(quote! {
                    #[doc(hidden)]
                    const #name: () = { #body };
                });
            }
            if self.implies(friend) {
                let name = self.ctx.names.get(IntegralName::Implied(index));
                stream.extend(per_width_const(
                    &quote! { #[doc(hidden)] },
                    &name,
                    &quote! { ::core::primitive::bool },
                    Width::ALL.map(|width| self.implied_value(friend, width)),
                ));
            }
        }
        return stream;
    }

    /// Whether `friend` vouches for its values, and every one of them passes
    /// this type's validation.
    fn implied_value(
        &self,
        friend: &Friend,
        width: Width,
    ) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return self.float_float_within(friend);
        }
        let source = self.int_domain(friend.source_path());
        let raw = self.int_raw();
        let facet = self.ctx.cfg.facet.as_ref();
        let within = Facet::internal(facet, "int_within");
        let form = self
            .validation_form(width)
            .expect("`implies` found the form")
            .borrowed(facet);
        return quote! {
            #source.is_vouched()
                && #within::int_implies(&#source, #raw, #form)
        };
    }

    /// Every value `friend` publishes fits the raw type.
    fn friend_proof_body(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        return match self.num {
            Num::Float(_) => self.float_exact(friend),
            Num::Int(_) => exact_int(
                &self.int_domain(friend.source_path()),
                self.el,
                &friend.spelled(),
                &self.target.ident.unraw().to_string(),
                self.ctx.cfg.facet.as_ref(),
            ),
        };
    }

    /// The raw value of `friend`, a primitive or a published one, `as cast`:
    /// a primitive's own value, else what its `raw` reads.
    pub(crate) fn source_raw(
        &self,
        friend: &Friend,
        cast: impl ToTokens,
    ) -> TokenStream {
        let value = self.source_value(friend);
        return quote! { #value as #cast };
    }

    /// The raw value of `friend` in its own type.
    pub(crate) fn source_value(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if friend.source_primitive().is_some() {
            return quote! { self };
        }
        let path = friend.source_path();
        let source = self.target.external_type(&parse_quote! { #path });
        let raw = friend.reader(self.ctx.names.get(IntegralName::RawFn));
        return quote! { <#source>::#raw(self) };
    }

    /// The doc line on a `Within` friend's `make`.
    pub(crate) fn within_doc() -> TokenStream {
        let doc = " Cannot fail validation: every value of the source lies in \
            the target's domain.";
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
                return Some(quote! {
                    #[doc(hidden)]
                    const #name: () = { #body };
                });
            })
            .collect();
    }

    /// Force a non-generic target's proofs and closure enumerations during
    /// `cargo check`. For a generic target only the free proofs
    /// (`within_free`) can be forced here.
    pub(crate) fn ekran_within(&self) -> TokenStream {
        if self.target.has_generics() {
            let friends = self
                .published_friends()
                .filter(|(_, friend)| {
                    return self.converts_exactly(friend)
                        && self.friend_free(friend);
                })
                .map(|(_, friend)| {
                    let body = self.friend_proof_body(friend);
                    return quote! { const _: () = { #body }; };
                });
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
                    return Some(quote! { const _: () = { #body }; });
                })
                .chain(friends)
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
        let friends = self
            .published_friends()
            .filter(|(_, friend)| self.converts_exactly(friend))
            .map(|(index, _)| names.get(IntegralName::FriendProof(index)));
        let closure = (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)));
        return quote! {
            #(const _: () = #items::#proofs;)*
            #(const _: () = #items::#friends;)*
            #(const _: () = #items::#closure;)*
        };
    }

    /// The statements that force a generic type's closure enumerations
    /// (`make_closure_proofs`) in a constructor, where it is instantiated.
    pub(crate) fn forced_proofs(&self) -> TokenStream {
        if !self.target.has_generics() {
            return TokenStream::new();
        }
        let items = &self.ctx.items;
        let names = &self.ctx.names;
        return (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)))
            .map(|name| quote! { let () = #items::#name; })
            .collect();
    }

    /// The integer domain of a type, or the full table of an 8-bit
    /// primitive whose proof must run the target's callbacks.
    pub(crate) fn int_within_source(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        let Some(source) = primitive
        else {
            return self.int_domain(friend.source_path());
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
        let within = Facet::internal(self.ctx.cfg.facet.as_ref(), "int_within");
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
                        let form = it.borrowed(self.ctx.cfg.facet.as_ref());
                        quote! { ::core::result::Result::Ok(#form) }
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
        let within = Facet::internal(self.ctx.cfg.facet.as_ref(), "int_within");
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

/// Whether `__wide`, a value of another integer type, lies in the range of
/// `el`, compared in sign and magnitude so that no cast truncates it first;
/// `negative` tests whether it is negative, `None` where it never is.
pub(crate) fn fits_raw(
    el: Num,
    negative: Option<TokenStream>,
) -> TokenStream {
    let above = quote! { (__wide as ::core::primitive::u128) <= (#el::MAX as ::core::primitive::u128) };
    let Some(negative) = negative
    else {
        return above;
    };
    let below = match el.int().is_some_and(|it| it.is_signed()) {
        true => quote! {
            (__wide as ::core::primitive::i128).unsigned_abs()
                <= (#el::MIN as ::core::primitive::i128).unsigned_abs()
        },
        false => quote! { false },
    };
    return quote! {
        if #negative {
            #below
        }
        else {
            #above
        }
    };
}

/// `fits_raw` for a type that publishes `domain`, whose raw type rustc knows.
pub(crate) fn published_fits(
    el: Num,
    domain: &TokenStream,
) -> TokenStream {
    let negative = quote! {
        const { #domain.signed() } && (__wide as ::core::primitive::i128) < 0
    };
    return fits_raw(el, Some(negative));
}

/// The panic on a value outside what `friend`'s type publishes; `target` as
/// messages name it.
pub(crate) fn outside_published(
    friend: &Friend,
    target: &str,
) -> TokenStream {
    let source = friend.spelled();
    return panic_with(&format!(
        "{target}: value outside the published domain of {source}"
    ));
}

/// The primitive integer `el`, as the shared engines take it.
fn raw_int(
    el: Num,
    facet: Option<&Facet>,
) -> TokenStream {
    let within = Facet::internal(facet, "int_within");
    let signed = el.int().is_some_and(|it| it.is_signed());
    return quote! { #within::RawInt { signed: #signed, bits: #el::BITS } };
}

/// The statement of a constant that fails unless every value of `domain`,
/// an integer source's, fits `el`; `source` and `target` as messages name
/// them.
pub(crate) fn exact_int(
    domain: &TokenStream,
    el: Num,
    source: &str,
    target: &str,
    facet: Option<&Facet>,
) -> TokenStream {
    let within = Facet::internal(facet, "int_within");
    let name = el.name();
    let raw = raw_int(el, facet);
    let outside =
        format!("{source} -> {target} is lossy: value outside {name}: ");
    let cannot = format!("cannot prove {source} -> {target} lossless: ");
    return quote! {
        #within::int_fits(
            &#domain, #raw, (#outside, #cannot),
        );
    };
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
    let mut text = Message::new();
    text.push(head);
    text.push_value(value.into());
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
