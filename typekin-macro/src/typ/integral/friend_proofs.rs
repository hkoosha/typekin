//! Decides which friends need no check, and writes the proofs for that (ADR
//! 0026).
//!
//! With `friend = Within for Byte`, every `Byte` must be valid for this type.
//! For a primitive, that is decided here. For another typekin type, the
//! compiler decides it: it reads what the type published (`publish`) in a
//! constant, and stops the build if a value is not valid.
//!
//! A type can also publish its values without promising that they are right.
//! Then its values are checked when the program runs.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    ToTokens,
    format_ident,
};
use syn::ext::IdentExt as _;
use syn::parse_quote;
use typekin_proof::internal::int_within::{
    self,
    WITHIN_BUDGET,
};
use typekin_proof::internal::message::Message;

use crate::domain::within::{
    Form,
    subset,
};
use crate::typ::integral::flags::IntegralName;
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::friend::{
    Capability,
    Friend,
};
use crate::zmachinery::lib::{
    Failure,
    Konsts,
    panic_with,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::MkErr;
use crate::zmachinery::values::{
    Int,
    N,
    Num,
    Width,
    by_width,
};

/// Who proves that a `Within` friend is always valid.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WithinProof {
    /// Typekin already did, because the friend is a primitive.
    Expanded,
    /// The compiler does, in the constant with this number. `primitive` is an
    /// 8-bit primitive whose values it tries one by one, because typekin can't
    /// look into your own functions.
    Compiled { index: usize, primitive: Option<N> },
}

/// Whether every value of a primitive is valid, with the reason if not.
#[derive(Clone, Eq, PartialEq)]
enum Verdict {
    Proven,
    Refuted(String),
    Unproven(String),
}

impl Maker {
    /// All `Within` friends, and who proves them. This stops the build if a
    /// primitive has a value that is not valid.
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
            let proof = match (self.el, friend.source_primitive()) {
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

    /// The primitive of this type, as an argument for the proofs.
    fn int_raw(&self) -> TokenStream {
        return raw_int(self.el, self.ctx.cfg.facet.as_ref());
    }

    /// Whether every value of the primitive `source` is valid. `false` if only
    /// the compiler can find out. Anything else stops the build.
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

    /// The same for one pointer width. `label` is the name of the friend in
    /// error messages.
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
        let texts = ProofTexts::new(self, label);
        let target = match self.validation_form(width) {
            Ok(it) => it,
            Err(reason) => {
                let reason = reason.describe(&ty.to_string());
                return Verdict::Unproven(format!("{}{reason}", texts.cannot));
            }
        };
        let full = Form::full(source, width);
        let bounds = self.repr().bounds_for_pointer_width(width);
        return match subset(&full, &target, bounds) {
            int_within::Verdict::Proven => Verdict::Proven,
            int_within::Verdict::Range(it) => refuted(it.into(), texts.range),
            int_within::Verdict::Domain(it) => refuted(it.into(), texts.domain),
            int_within::Verdict::Budget(steps) => {
                Verdict::Unproven(format!("{}{steps}", texts.budget))
            }
        };
    }

    /// Who proves this `Within` friend.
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

    /// Whether the proof of `friend` works without the generic parameters of
    /// this type. Then `cargo check` can look at it right away. Otherwise that
    /// is only possible once the parameters are known.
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

    /// `within`: makes the type from a friend whose values are always valid.
    /// Only debug builds check it.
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

    /// The code that reads the raw value of a friend, and converts it to the
    /// primitive of this type. If the friend's type doesn't promise that its
    /// published values are right, the value is checked first.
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
        let fits = matches!(self.el, Num::Int(_)).then(|| {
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

    /// Whether that code can panic, because the value may have to be checked.
    /// Not for a friend that is only used by `of` and `try_of`: those do the
    /// check themselves.
    pub(crate) fn conversion_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        if !self.reads_published(friend) {
            return false;
        }
        let within = friend.has(Capability::Within);
        return match self.el {
            Num::Int(_) => within || self.converts_exactly(friend),
            Num::Float(_) => within && self.ctx.cfg.validation.has_validation(),
        };
    }

    /// What a friend published.
    pub(crate) fn friend_domain(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if matches!(self.el, Num::Float(_)) {
            return self.float_friend_domain(friend);
        }
        let path = friend.source_path();
        return self
            .int_domain(self.target.external_type(&parse_quote! { #path }));
    }

    /// What an integer type published. It names the trait, because the type may
    /// have its own constant with the name `DOMAIN`.
    pub(crate) fn int_domain(
        &self,
        source: impl ToTokens,
    ) -> TokenStream {
        let kin = Facet::proof(self.ctx.cfg.facet.as_ref(), "IntKin");
        return quote! { <#source as #kin>::DOMAIN };
    }

    /// The code that asks whether a friend's type doesn't promise that its
    /// published values are right.
    pub(crate) fn unvouched(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let domain = self.friend_domain(friend);
        return quote! { const { !#domain.is_vouched() } };
    }

    /// The panic for a value that a friend's type can have, although it didn't
    /// publish it.
    pub(crate) fn outside_published(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let target = self.target.ident.unraw().to_string();
        return outside_published(friend, &target);
    }

    /// The line that makes the compiler look at the proof of a friend here.
    /// Only needed if the proof uses the generic parameters of this type.
    /// `cargo check` looks at all others anyway.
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
        else if self.reads_published(friend)
            && self.converts_exactly(friend)
            && !self.friend_free(friend)
        {
            IntegralName::FriendProof(self.published_index(friend))
        }
        else {
            return None;
        };
        let items = &self.ctx.items;
        let proof = self.ctx.names.get(name);
        return Some(quote! { let () = #items::#proof; });
    }

    /// Whether `friend` is a typekin type that publishes its values. `mapped`
    /// types and primitives don't.
    pub(crate) fn reads_published(
        &self,
        friend: &Friend,
    ) -> bool {
        return friend.conv.is_none()
            && friend.source_primitive().is_none()
            && !self.target.is_target(friend.ty.path());
    }

    /// All friends that publish their values, except `Within` friends. Their
    /// position is the number in `FRIEND_PROOF_0` and `IMPLIED_0`.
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

    /// The number of `friend` in that list.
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

    /// Whether the friend's type works without the generic parameters of this
    /// type.
    fn friend_free(
        &self,
        friend: &Friend,
    ) -> bool {
        let path = friend.ty.path().to_token_stream();
        return !self.target.uses_generic_names(path);
    }

    /// Whether every value of `friend` must fit into the primitive of this
    /// type, so that nothing is lost. This is so
    ///
    /// - for operators and comparisons, because they can't report an error,
    /// - for floats, because the value would be rounded before it is checked,
    /// - and if this type has an error enum that has no variant for it.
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
                && (matches!(self.el, Num::Float(_)) || unreported));
    }

    /// Whether a value of `friend` may be too large for the primitive of this
    /// type. `of` and `try_of` check that.
    pub(crate) fn narrows_published(
        &self,
        friend: &Friend,
    ) -> bool {
        return self.reads_published(friend) && !self.converts_exactly(friend);
    }

    /// Whether the published values of a `Make` friend can show that they are
    /// all valid, so that `of` needs no check. The compiler decides it in
    /// `IMPLIED_0` and so on.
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
        return match self.el {
            Num::Float(_) => self.float_form().is_ok(),
            Num::Int(_) => Width::ALL
                .into_iter()
                .all(|width| self.validation_form(width).is_ok()),
        };
    }

    /// The name of that constant.
    pub(crate) fn implied_const(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let items = &self.ctx.items;
        let index = self.published_index(friend);
        let name = self.ctx.names.get(IntegralName::Implied(index));
        return quote! { #items::#name };
    }

    /// The constants `FRIEND_PROOF_0` and `IMPLIED_0` and so on. The first one
    /// stops the build if a value doesn't fit. The second one only says whether
    /// a check can be skipped.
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

    /// The value of `IMPLIED_0`: whether every value of the friend is valid,
    /// and its type promises that they are right.
    fn implied_value(
        &self,
        friend: &Friend,
        width: Width,
    ) -> TokenStream {
        if matches!(self.el, Num::Float(_)) {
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
            {
                let __target = #raw;
                #source.is_vouched()
                    && #within::int_implies(&#source, __target, #form)
            }
        };
    }

    /// The proof in `FRIEND_PROOF_0`: every value of the friend fits into the
    /// primitive.
    fn friend_proof_body(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        return match self.el {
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

    /// The raw value of a friend, converted with `as`.
    pub(crate) fn source_raw(
        &self,
        friend: &Friend,
        cast: impl ToTokens,
    ) -> TokenStream {
        let value = self.source_value(friend);
        return quote! { #value as #cast };
    }

    /// The raw value of a friend.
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

    /// The doc line that says that a `Within` friend is always valid.
    pub(crate) fn within_doc() -> TokenStream {
        let doc = " Cannot fail validation: every value of the source lies in \
            the target's domain.";
        return quote! { #[doc = #doc] };
    }

    /// The `Within` friends that the compiler proves, each with its number, and
    /// with its type if it is an 8-bit primitive.
    fn compiled_within(
        &self
    ) -> impl Iterator<Item = (usize, &Friend, Option<N>)> {
        return self
            .within
            .iter()
            .filter_map(|(friend, proof)| match proof {
                WithinProof::Compiled { index, primitive } => {
                    Some((*index, friend, *primitive))
                }
                WithinProof::Expanded => None,
            });
    }

    /// The constants `WITHIN_PROOF_0` and so on, except those that
    /// `ekran_within` writes.
    pub(crate) fn make_within_proofs(&self) -> TokenStream {
        return self
            .compiled_within()
            .filter(|(_, friend, _)| !self.within_free(friend))
            .map(|(index, friend, primitive)| {
                let name = self.ctx.names.get(IntegralName::WithinProof(index));
                let body = self.within_proof_body(friend, primitive);
                return quote! {
                    #[doc(hidden)]
                    const #name: () = { #body };
                };
            })
            .collect();
    }

    /// Makes `cargo check` look at all proofs, so that a mistake is found even
    /// if a friend is never used. For a generic type, that works only for
    /// proofs without its parameters.
    pub(crate) fn ekran_within(&self) -> TokenStream {
        let exact = self
            .published_friends()
            .filter(|(_, friend)| self.converts_exactly(friend));
        if self.target.has_generics() {
            let within = self
                .compiled_within()
                .filter(|(_, friend, _)| self.within_free(friend))
                .map(|(_, friend, primitive)| {
                    return self.within_proof_body(friend, primitive);
                });
            let exact = exact
                .filter(|(_, friend)| self.friend_free(friend))
                .map(|(_, friend)| self.friend_proof_body(friend));
            return quote! {
                #(const _: () = { #within };)*
                #(const _: () = { #exact };)*
            };
        }
        let names = &self.ctx.names;
        let items = &self.ctx.items;
        let within = self
            .compiled_within()
            .map(|(index, ..)| names.get(IntegralName::WithinProof(index)));
        let exact =
            exact.map(|(index, _)| names.get(IntegralName::FriendProof(index)));
        let closure = (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)));
        return quote! {
            #(const _: () = #items::#within;)*
            #(const _: () = #items::#exact;)*
            #(const _: () = #items::#closure;)*
        };
    }

    /// The lines that make the compiler look at the `prove` constants of a
    /// generic type, wherever a value of it is made.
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

    /// What a friend published. For an 8-bit primitive, that is a table in
    /// which all 256 numbers are valid.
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
        let of_sign = of_sign(source.is_signed());
        return quote! {
            #domain::<()>::#of_sign(#source::BITS).with_table(&[true; 256])
        };
    }

    /// The proof in `WITHIN_PROOF_0`. If the friend has a table and the check
    /// of this type is `const`, it tries every value. Otherwise it compares the
    /// ranges of both types.
    fn within_proof_body(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        if matches!(self.el, Num::Float(_)) {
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
        } = ProofTexts::new(self, &friend.spelled());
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
                        __source, __target, #target,
                        (#range, #domain, #cannot, #budget),
                    );
                };
            });
            return per_width_statement(checks);
        });
        if !self.validation_konst() {
            let form =
                form.expect("primitive table proofs need const validation");
            return quote! {
                let __source = &#source;
                let __target = #raw;
                #form
            };
        }
        let walk = self.within_table_walk(friend, &domain);
        let otherwise = form.map(|it| quote! { else { #it } });
        return quote! {
            let __source = &#source;
            let __target = #raw;
            if let ::core::option::Option::Some(__table @ _) = #within::table(
                __source, __target, ::core::option::Option::Some(#range),
            ) {
                #walk
            }
            #otherwise
        };
    }

    /// The loop that tries every value in the table of a friend.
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

/// Whether the number `wide` fits into the primitive `el`. It compares the
/// distance from zero, because a cast would change a number that is too large.
/// `negative` tests whether it is below zero, and is `None` if it can't be.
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

/// The same for a friend. Its primitive is not known here, so the code asks
/// whether it is signed.
pub(crate) fn published_fits(
    el: Num,
    domain: &TokenStream,
) -> TokenStream {
    let negative = quote! {
        const { #domain.signed() } && (__wide as ::core::primitive::i128) < 0
    };
    return fits_raw(el, Some(negative));
}

/// The panic for a value that a friend's type can have, although it didn't
/// publish it. `target` is the name of this type in the message.
pub(crate) fn outside_published(
    friend: &Friend,
    target: &str,
) -> TokenStream {
    let source = friend.spelled();
    return panic_with(&format!(
        "{target}: value outside the published domain of {source}"
    ));
}

/// The constructor of `IntDomain` and `RawInt` for a signed or an unsigned type.
pub(crate) fn of_sign(signed: bool) -> Ident {
    return match signed {
        true => format_ident!("of_signed"),
        false => format_ident!("of_unsigned"),
    };
}

/// The primitive `el`, as an argument for the proofs.
fn raw_int(
    el: Num,
    facet: Option<&Facet>,
) -> TokenStream {
    let within = Facet::internal(facet, "int_within");
    let of_sign = of_sign(el.int().is_some_and(|it| it.is_signed()));
    return quote! { #within::RawInt::#of_sign(#el::BITS) };
}

/// The proof that every value that a type published fits into `el`. `source`
/// and `target` are the names in the error message.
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

/// The beginnings of the error messages. The number or the reason comes after
/// them (ADR 0007).
struct ProofTexts {
    /// A value doesn't fit into the primitive: `Byte not within Percent: value
    /// outside u8: `
    range: String,
    /// A value is not valid: `Byte not within Percent: value not in 1..=9: `
    domain: String,
    /// There is no proof: `cannot prove Byte within Percent: `
    cannot: String,
    /// The proof would take too long: `cannot prove Byte within Percent: steps
    /// above the subdomain proof budget of 65536: `
    budget: String,
}

impl ProofTexts {
    /// `source` is the name of the friend.
    fn new(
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

/// `head`, followed by the number.
fn message(
    head: &str,
    value: Int,
) -> String {
    let mut text = Message::new();
    text.push(head);
    text.push_value(value.into());
    return text.as_str().to_string();
}

/// A constant. If its value depends on the pointer width, there is one for
/// each, with a `cfg`.
pub(crate) fn per_width_const(
    attributes: &TokenStream,
    name: &Ident,
    ty: &TokenStream,
    values: [TokenStream; Width::COUNT],
) -> TokenStream {
    let items = by_width(values).into_iter().map(|(cfg, value)| {
        return quote! {
            #cfg
            #attributes
            const #name: #ty = #value;
        };
    });
    return quote! { #(#items)* };
}

/// The same for a statement.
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
