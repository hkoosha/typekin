//! `Within` friends of integral targets, and the constants every integral
//! source publishes for them (`domain::within`).
//!
//! A source publishes its raw type, its form per pointer width (or why it
//! has none), and for 8-bit raw types the table of its validation, all from
//! its API domain (`domain`, not `refine`; ADR 0006). A target proves each
//! wrapper friend in a constant that rustc evaluates: the table
//! against the target's own (accepted) validation when both are
//! const-callable, else the source's form against the target's with the
//! shared check. Primitive sources are decided here, at expansion. The
//! same machinery proves that `refine`'s callbacks reject every value its
//! set admits outside `domain`.

use proc_macro2::{
    Literal,
    TokenStream,
};
use quote::ToTokens;
use syn::ext::IdentExt as _;
use syn::parse_quote;

use crate::domain::within::{
    Form,
    Opaque,
    emit_messages,
    subset,
};
use crate::domain::within_const::{
    __TYPEKIN_WITHIN_BUDGET,
    __TypekinWithin,
    __TypekinWithinText,
};
use crate::integral::flags::IntegralName;
use crate::integral::maker::Maker;
use crate::zmachinery::rt::base::Rt;
use crate::zmachinery::rt::engines::{
    Part,
    WITHIN,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
};
use crate::zmachinery::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
    callback_names,
    panic_with,
    unsafe_impl,
};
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

    /// What the type publishes for typekin's proofs over its values
    /// (`Within`, `typekin`, and `Rescale` friends, packed fields): its
    /// raw type, its form or why it has none, its 8-bit table, and
    /// `within_read`. Other types read them, from any crate, together with
    /// `raw`.
    pub(crate) fn make_within_source(&self) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return TokenStream::new();
        }

        let el = &self.el;
        let names = &self.ctx.names;
        let raw = names.get(IntegralName::WithinRaw);
        let form = names.get(IntegralName::WithinForm);
        let no_form = names.get(IntegralName::WithinNoForm);
        let table = names.get(IntegralName::WithinTable);
        let signed = self.repr().is_signed();
        let ty = self.target.ident.unraw().to_string();
        let forms = Width::ALL.map(|width| self.source_form(width));
        let form_values = forms.clone().map(|it| {
            return match it {
                Ok(form) => {
                    let form = form.tokens();
                    quote! { ::core::option::Option::Some(#form) }
                }
                Err(_) => quote! { ::core::option::Option::None },
            };
        });
        let no_form_values = forms.map(|it| {
            let why = it.err().map(|it| it.describe(&ty)).unwrap_or_default();
            return why.into_token_stream();
        });
        let public = quote! { pub };
        let form = per_width_const(
            &public,
            &form,
            &quote! {
                ::core::option::Option<(
                    ::core::primitive::u128,
                    &'static [(::core::primitive::u128, ::core::primitive::bool, ::core::primitive::u128, ::core::primitive::bool, ::core::primitive::u128)],
                )>
            },
            form_values,
        );
        let no_form = per_width_const(
            &public,
            &no_form,
            &quote! { &'static ::core::primitive::str },
            no_form_values,
        );
        let table_value = self.within_table();
        let read_fn = self.within_read_fn();

        return quote! {
            pub const #raw: (::core::primitive::bool, ::core::primitive::u32) = (#signed, #el::BITS);
            #form
            #no_form
            pub const #table: ::core::option::Option<[::core::primitive::bool; 256]> =
                #table_value;
            #read_fn
        };
    }

    /// `typekin::proof::Published`: under `unsafe_code = allow` the type
    /// vouches for its published items (`VouchedBy<Self>`, and an
    /// `unsafe impl` of `Vouched` at its name, which they and its readers
    /// make true by construction); under `deny` it cannot, so it is
    /// `Unvouched` and proofs over its values validate them.
    pub(crate) fn make_published(&self) -> TokenStream {
        if matches!(self.num, Num::Float(_)) {
            return TokenStream::new();
        }
        let cfg = &self.ctx.cfg;
        let rt = cfg.rt.as_ref();
        let vouches = cfg.generates_unsafe(self.num);
        let trust = match vouches {
            true => {
                let vouched_by = Rt::proof(rt, "VouchedBy");
                quote! { #vouched_by<Self> }
            }
            false => Rt::proof(rt, "Unvouched"),
        };
        let mut out = TokenStream::new();
        self.append_trait(
            false,
            Rt::proof(rt, "Published"),
            quote! { type Trust = #trust; },
            &mut out,
        );
        if vouches {
            out.extend(unsafe_impl(
                self.target.ident.span(),
                &self.ctx.impl_generics,
                Rt::proof(rt, "Vouched"),
                &self.ctx.ty,
                &self.ctx.where_clause,
            ));
        }
        return out;
    }

    /// `within_read`: the wrapper built from a raw value another typekin
    /// type stored (a packed record's field), `None` where validation
    /// rejects it. `const` like `try_make`.
    fn within_read_fn(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::WithinReadFn);
        let body = self.construction(
            quote! { __value },
            Check::Validate,
            OnInvalid::None,
        );
        let konst = Konst::konst(
            !cfg.validation.has_validation()
                || cfg.konst_validating(&[Konsts::TryMake]),
        );
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        return quote! {
            #must_use
            #[inline(always)]
            #track_caller
            pub #konst fn #name(
                __value: #el,
            ) -> ::core::option::Option<Self> {
                #body
            }
        };
    }

    /// The values the wrapper can hold at `width`, as dependents see them:
    /// every raw value where it does not own its value field
    /// (`Cfg::owns_value`), a generated validation's own form (packed's),
    /// else what the API domain admits (ADR 0006: `refine` narrows what is
    /// held, never what is published).
    fn source_form(
        &self,
        width: Width,
    ) -> Result<Form, Opaque> {
        let repr = self.repr();
        let cfg = &self.ctx.cfg;
        if !cfg.owns_value() {
            return Ok(Form::full(repr, width));
        }
        if let Some(form) = &cfg.source_form {
            return Ok(form.clone());
        }
        let form = cfg.validation.api_form(repr, width);
        return form.map_err(|it| cfg.opaque.clone().unwrap_or(it));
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
            _ => return quote! { ::core::option::Option::None },
        };
        if !cfg.owns_value() || !cfg.validation.has_validation() {
            return quote! { ::core::option::Option::Some([true; 256]) };
        }
        let api_callbacks = cfg.validation.api_view().callbacks.is_empty();
        if !(api_callbacks || self.validation_konst()) {
            return quote! { ::core::option::Option::None };
        }
        let el = &self.el;
        let validation = match cfg.validation.refined() {
            true => cfg.validation.api_emit(&quote! { __value }),
            false => self.validate_call(&quote! { __value }),
        };
        return quote! {
            {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: #el = #decode;
                    __table[__index] = #validation;
                    __index += 1;
                }
                ::core::option::Option::Some(__table)
            }
        };
    }

    /// Whether validation runs in const items: a domain alone always does,
    /// and callbacks do when a generated `const fn` (`try_make`,
    /// `_or_panic`) already runs them, so rustc already requires them to be
    /// const.
    pub(crate) fn validation_konst(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return cfg.validation.callbacks.is_empty()
            || cfg.konst_validating(&[Konsts::TryMake])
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
            let proof = match friend.domain_primitive() {
                Some(Num::Float(_)) => {
                    return path.fail("`Within` supports integer sources only");
                }
                Some(Num::Int(source)) => {
                    match self.decide_primitive(friend, source)? {
                        true => WithinProof::Expanded,
                        false => WithinProof::Compiled {
                            index: compiled,
                            primitive: Some(source),
                        },
                    }
                }
                None => WithinProof::Compiled {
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

    /// The target's validated values at `width`.
    fn target_form(
        &self,
        width: Width,
    ) -> Result<Form, Opaque> {
        return self.validation_form(width);
    }

    /// The target's raw range at `width`.
    fn target_bounds(
        &self,
        width: Width,
    ) -> (Int, Int) {
        return self.repr().bounds_for_pointer_width(width);
    }

    /// The target's raw range as the 8-bit table tiers test it: `i16`
    /// bounds clamped to the table's `-128..=255`, compared before
    /// narrowing so that a 128-bit bound saturates.
    fn table_bounds(&self) -> (Literal, Literal) {
        let (min, max) = self.target_bounds(Width::W16);
        let clamp = |it: Int| {
            let clamped = it.clamp(Int::from_i128(-128), Int::from_i128(255));
            return clamped.to_i128() as i16;
        };
        return (
            Literal::i16_unsuffixed(clamp(min)),
            Literal::i16_unsuffixed(clamp(max)),
        );
    }

    /// The raw type's `MIN` and `MAX` as the shared check takes them:
    /// `(negative, magnitude)`.
    fn raw_extremes(&self) -> (TokenStream, TokenStream) {
        let el = &self.el;
        let min = match self.repr().is_signed() {
            true => {
                quote! { (true, (#el::MIN as ::core::primitive::i128).unsigned_abs()) }
            }
            false => quote! { (false, 0u128) },
        };
        return (min, quote! { (false, #el::MAX as ::core::primitive::u128) });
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
        let target = match self.target_form(width) {
            Ok(it) => it,
            Err(reason) => {
                let reason = reason.describe(&ty.to_string());
                return Verdict::Unproven(format!("{}{reason}", texts.cannot));
            }
        };
        let value = Int::from_sign_magnitude;
        let full = Form::full(source, width);
        return match subset(&full, &target, self.target_bounds(width)) {
            __TypekinWithin::Proven => Verdict::Proven,
            __TypekinWithin::Range(negative, magnitude) => {
                refuted(value(negative, magnitude), texts.range)
            }
            __TypekinWithin::Domain(negative, magnitude) => {
                refuted(value(negative, magnitude), texts.domain)
            }
            __TypekinWithin::Budget(steps) => {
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

    /// The constructor of proven sources (`_within`): no validation, which a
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
            self.ctx.cfg.helper_konst(),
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
                let target = self.target.ty();
                let proof =
                    self.ctx.names.get(IntegralName::WithinProof(index));
                Some(quote! { let () = <#target>::#proof; })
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

    /// `vouched::<Source>()` for `friend`'s domain source: whether an
    /// `unsafe impl` of `typekin::proof::Vouched` stands behind its
    /// published domain.
    pub(crate) fn source_vouched(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let path = friend.domain_source();
        return Rt::vouched(self.ctx.cfg.rt.as_ref(), quote! { #path });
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
        let target = self.target.ty();
        let is_valid = self.ctx.names.get(IntegralName::IsValidFn);
        let valid = self
            .ctx
            .cfg
            .validation
            .emit_call(&quote! { <#target>::#is_valid }, &quote! { __raw });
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
        let path = friend.domain_source();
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
                let body = self.within_proof_call(friend, *primitive);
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

    /// The message helpers, and the shared check where a wrapper source's
    /// proof or a `typekin` friend's implied checks run it, and the
    /// enumeration where `prove` entries are enumerated (under `rt`, the
    /// runtime's, imported), then the constants that force a non-generic
    /// target's proofs, its `typekin` friends' implied checks, its `refine`
    /// proof, and its closure enumerations during `cargo check`, and a
    /// generic target's free proofs (`within_free`). `Rescale` friends that
    /// rustc proves explain a missing form with the message helpers too.
    pub(crate) fn ekran_within(&self) -> TokenStream {
        let names = &self.ctx.names;
        let proofs = self
            .within
            .iter()
            .filter_map(|(_, proof)| match proof {
                WithinProof::Compiled { index, .. } => {
                    Some(names.get(IntegralName::WithinProof(*index)))
                }
                WithinProof::Expanded => None,
            })
            .collect::<Vec<_>>();
        let implied = self
            .typekin_friends()
            .map(|(index, _)| names.get(IntegralName::TypekinImplied(index)))
            .collect::<Vec<_>>();
        let refine = self.ctx.cfg.validation.escapes().map(|_| {
            return names.get(IntegralName::RefineProof);
        });
        let closure = (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)))
            .collect::<Vec<_>>();
        if proofs.is_empty()
            && implied.is_empty()
            && refine.is_none()
            && closure.is_empty()
            && !self.rescale_compiled()
        {
            return TokenStream::new();
        }

        // Primitive sources and `refine` read tables and run the target's
        // validation, wrapper sources and `typekin` friends compare forms.
        let forms = !implied.is_empty()
            || self.within.iter().any(|(_, proof)| {
                return matches!(
                    proof,
                    WithinProof::Compiled {
                        primitive: None,
                        ..
                    }
                );
            });
        let mut parts = vec![Part::Messages];
        if forms {
            parts.push(Part::Subset);
        }
        if !closure.is_empty() {
            parts.push(Part::Closure);
        }
        let engine = match self.ctx.cfg.rt.as_ref() {
            Some(rt) => WITHIN.imports(rt, &parts),
            None => {
                let check = WITHIN.inline(&parts);
                let messages = emit_messages();
                quote! {
                    #check

                    #messages
                }
            }
        };
        let forced = (!self.target.has_generics()).then(|| {
            let target = self.target.ty();
            let refine = refine.map(|it| {
                return quote! { const _: () = <#target>::#it; };
            });
            quote! {
                #(const _: () = <#target>::#proofs;)*
                #(const _: &[::core::primitive::bool] = <#target>::#implied;)*
                #refine
                #(const _: () = <#target>::#closure;)*
            }
        });
        let free = self
            .within
            .iter()
            .filter_map(|(friend, proof)| match proof {
                WithinProof::Compiled { primitive, .. }
                    if self.within_free(friend) =>
                {
                    let body = self.within_proof_body(friend, *primitive);
                    let vouch = self.vouch_assertion(friend);
                    Some(quote! {
                        const _: () = {
                            #vouch
                            #body
                        };
                    })
                }
                _ => None,
            })
            .collect::<TokenStream>();
        return quote! {
            #engine

            #forced

            #free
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
                            __typekin_within_refute(#head, #counterexample);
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
        let target = self.target.ty();
        let names = &self.ctx.names;
        let refine = self.ctx.cfg.validation.escapes().map(|_| {
            return names.get(IntegralName::RefineProof);
        });
        let closure = (0..self.enumerations.len())
            .map(|index| names.get(IntegralName::ClosureProof(index)));
        return refine
            .into_iter()
            .chain(closure)
            .map(|name| quote! { let () = <#target>::#name; })
            .collect();
    }

    /// The shared proof of the `Within` friends whose proof constants are
    /// associated (`within_free` keeps a generic target's free ones
    /// inline): one associated `const fn` taking the source's published
    /// table, signedness, form, and why it has none, with the messages'
    /// heads, so that each proof constant is one call
    /// (`within_proof_call`). Its body is `within_proof_body`'s, checking
    /// the table with `__is_valid`.
    pub(crate) fn make_within_check(&self) -> TokenStream {
        let associated = self.within.iter().any(|(friend, proof)| {
            return matches!(proof, WithinProof::Compiled { .. })
                && !self.within_free(friend);
        });
        if !associated {
            return TokenStream::new();
        }
        let name = self.ctx.names.get(IntegralName::WithinCheckFn);
        let heads = ProofHeads::parameters();
        let form = self.within_form_tier(
            &quote! { __source },
            &quote! { __why },
            &heads,
        );
        let body = match self.validation_konst() {
            true => {
                let validation =
                    self.validate_call(&quote! { __value }).into_token_stream();
                let table_tier = self.within_table_tier(
                    &quote! { __signed },
                    &validation,
                    &heads,
                );
                quote! {
                    if let ::core::option::Option::Some(__table @ _) = __table {
                        #table_tier
                    }
                    else {
                        #form
                    }
                }
            }
            false => form,
        };
        let ProofHeads {
            range,
            domain,
            cannot,
            budget,
        } = heads;
        return quote! {
            const fn #name(
                __table: ::core::option::Option<[::core::primitive::bool; 256]>,
                __signed: ::core::primitive::bool,
                __source: ::core::option::Option<(
                    ::core::primitive::u128,
                    &[(::core::primitive::u128, ::core::primitive::bool, ::core::primitive::u128, ::core::primitive::bool, ::core::primitive::u128)],
                )>,
                __why: &::core::primitive::str,
                __heads: (
                    &::core::primitive::str,
                    &::core::primitive::str,
                    &::core::primitive::str,
                    &::core::primitive::str,
                ),
            ) {
                let (#range, #domain, #cannot, #budget) = __heads;
                #body
            }
        };
    }

    /// An associated proof constant's body: the shared check
    /// (`make_within_check`) on the source's published items, an 8-bit
    /// primitive source as its full table.
    fn within_proof_call(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        let names = &self.ctx.names;
        let check = names.get(IntegralName::WithinCheckFn);
        let (table, signed, form, why) = match primitive {
            Some(source) => (
                quote! { ::core::option::Option::Some([true; 256]) },
                source.is_signed().into_token_stream(),
                quote! { ::core::option::Option::None },
                quote! { "" },
            ),
            None => {
                let path = friend.domain_source();
                let table = names.get(IntegralName::WithinTable);
                let raw = names.get(IntegralName::WithinRaw);
                let form = names.get(IntegralName::WithinForm);
                let why = names.get(IntegralName::WithinNoForm);
                (
                    quote! { <#path>::#table },
                    quote! { <#path>::#raw.0 },
                    quote! { <#path>::#form },
                    quote! { <#path>::#why },
                )
            }
        };
        let ProofTexts {
            range,
            domain,
            cannot,
            budget,
        } = ProofTexts::new(self, friend);
        return quote! {
            Self::#check(#table, #signed, #form, #why, (#range, #domain, #cannot, #budget))
        };
    }

    /// A free proof constant's body (`within_free`): the table tier when
    /// the source has a table and the target's validation is
    /// const-callable, else the form tier.
    fn within_proof_body(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        let heads = ProofHeads::literals(&ProofTexts::new(self, friend));
        let (table, form) = match primitive {
            Some(_) => {
                (quote! { ::core::option::Option::Some([true; 256]) }, None)
            }
            None => {
                let path = friend.domain_source();
                let names = &self.ctx.names;
                let table = names.get(IntegralName::WithinTable);
                let form = names.get(IntegralName::WithinForm);
                let why = names.get(IntegralName::WithinNoForm);
                (
                    quote! { <#path>::#table },
                    Some(self.within_form_tier(
                        &quote! { <#path>::#form },
                        &quote! { <#path>::#why },
                        &heads,
                    )),
                )
            }
        };
        let signed = match primitive {
            Some(source) => source.is_signed().into_token_stream(),
            None => {
                let path = friend.domain_source();
                let raw = self.ctx.names.get(IntegralName::WithinRaw);
                quote! { <#path>::#raw.0 }
            }
        };
        if !self.validation_konst() {
            let form =
                form.expect("primitive table proofs need const validation");
            return quote! { { #form } };
        }
        let table_tier =
            self.within_table_tier(&signed, &self.validation(), &heads);
        let otherwise = form.map(|form| quote! { else { #form } });
        return quote! {
            {
                if let ::core::option::Option::Some(__table @ _) = #table {
                    #table_tier
                }
                #otherwise
            }
        };
    }

    /// Each value the source's table admits must fit the raw type and pass
    /// the target's own `validation`.
    fn within_table_tier(
        &self,
        signed: &TokenStream,
        validation: &TokenStream,
        heads: &ProofHeads,
    ) -> TokenStream {
        let el = &self.el;
        let (lo, hi) = self.table_bounds();
        let ProofHeads { range, domain, .. } = heads;
        return quote! {
            let __signed: ::core::primitive::bool = #signed;
            let mut __index = 0usize;
            while __index < 256 {
                if __table[__index] {
                    let __raw: ::core::primitive::i16 = if __signed {
                        __index as ::core::primitive::i16 - 128
                    }
                    else {
                        __index as ::core::primitive::i16
                    };
                    let __counterexample = (__raw < 0, __raw.unsigned_abs() as ::core::primitive::u128);
                    if __raw < #lo || __raw > #hi {
                        __typekin_within_refute(#range, __counterexample);
                    }
                    let __value = __raw as #el;
                    if !(#validation) {
                        __typekin_within_refute(#domain, __counterexample);
                    }
                }
                __index += 1;
            }
        };
    }

    /// The source's form against the target's, per pointer width, or the
    /// reason one of them has none.
    fn within_form_tier(
        &self,
        source_form: &TokenStream,
        source_why: &TokenStream,
        heads: &ProofHeads,
    ) -> TokenStream {
        let ProofHeads {
            range,
            domain,
            cannot,
            budget,
        } = heads;
        let (min, max) = self.raw_extremes();
        let checks = Width::ALL.map(|width| {
            return match self.target_form(width) {
                Ok(target) => {
                    let target = target.tokens();
                    quote! {
                        match __typekin_within_subset(__source, #target, #min, #max) {
                            __TypekinWithin::Proven => {}
                            __TypekinWithin::Range(__negative @ _, __magnitude @ _) => {
                                __typekin_within_refute(#range, (__negative, __magnitude))
                            }
                            __TypekinWithin::Domain(__negative @ _, __magnitude @ _) => {
                                __typekin_within_refute(#domain, (__negative, __magnitude))
                            }
                            __TypekinWithin::Budget(__needed @ _) => {
                                __typekin_within_refute(#budget, (false, __needed))
                            }
                        }
                    }
                }
                Err(reason) => {
                    let ty = self.target.ident.unraw().to_string();
                    let reason = reason.describe(&ty);
                    quote! { __typekin_within_explain(#cannot, #reason) }
                }
            };
        });
        let check = per_width_statement(checks);
        return quote! {
            match #source_form {
                ::core::option::Option::Some(__source @ _) => { #check }
                ::core::option::Option::None => {
                    __typekin_within_explain(#cannot, #source_why)
                }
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
    /// place of `_or_panic` and `_try_make` (or `_or_err`, where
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
        let validation = || {
            return self.ctx.cfg.validation.emit_skipping(
                &quote! { __it },
                |i| quote! { (#vouched && Self::#implied[#i]) },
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

    /// `__TYPEKIN_IMPLIED_{index}`: per check of the type's validation
    /// (callbacks first, then the domain's conjuncts), whether every value
    /// `friend` holds passes it, so that its `make` skips it. Where the
    /// friend also compares or computes (`typekin_exact`), evaluating it
    /// fails unless every value it holds fits the raw type.
    fn typekin_implied(
        &self,
        index: usize,
        friend: &Friend,
    ) -> TokenStream {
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

    /// Whether `friend`, a `typekin` friend, compares or computes with its
    /// source's raw value (`Rel`, `Math`, `Bit`): the seal conversion's
    /// `as` must then be exact, where `make` tests the range instead.
    fn typekin_exact(
        &self,
        friend: &Friend,
    ) -> bool {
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
                let target = self.target.ty();
                let index =
                    self.typekin_index(friend).expect("a typekin friend");
                let implied =
                    self.ctx.names.get(IntegralName::TypekinImplied(index));
                quote! { let _: ::core::primitive::usize = <#target>::#implied.len(); }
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
        let path = friend.domain_source();
        let names = &self.ctx.names;
        let table = names.get(IntegralName::WithinTable);
        let form = names.get(IntegralName::WithinForm);
        let why = names.get(IntegralName::WithinNoForm);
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
        let exact = self.typekin_exact(friend).then(|| {
            return ExactTexts::new(self, friend);
        });
        let table_tier = self.typekin_table_tier(
            &callback_checks,
            &conjunct_checks,
            path,
            exact.as_ref(),
        );
        let form_tier = self.typekin_form_tier(callbacks, width);
        let (exact_form, exact_none) = match &exact {
            Some(texts) => {
                let (min, max) = self.raw_extremes();
                let full = Form::full(self.repr(), width).tokens();
                let ExactTexts {
                    lossy,
                    cannot,
                    budget,
                } = texts;
                (
                    quote! {
                        match __typekin_within_subset(__source, #full, #min, #max) {
                            __TypekinWithin::Range(__negative @ _, __magnitude @ _) => {
                                __typekin_within_refute(#lossy, (__negative, __magnitude))
                            }
                            __TypekinWithin::Budget(__needed @ _) => {
                                __typekin_within_refute(#budget, (false, __needed))
                            }
                            __TypekinWithin::Proven
                            | __TypekinWithin::Domain(..) => {}
                        }
                    },
                    self.typekin_exact_unknown(path, cannot, &why),
                )
            }
            None => (TokenStream::new(), TokenStream::new()),
        };
        return quote! {
            let mut __implied = [false; #count];
            match <#path>::#table {
                ::core::option::Option::Some(__table @ _) => { #table_tier }
                ::core::option::Option::None => {
                    match <#path>::#form {
                        ::core::option::Option::Some(__source @ _) => {
                            #exact_form
                            #form_tier
                        }
                        ::core::option::Option::None => { #exact_none }
                    }
                }
            }
            __implied
        };
    }

    /// An exact friend's source that publishes neither a table nor a form:
    /// its raw type alone (`WITHIN_RAW`) must fit the target's, else the
    /// friend cannot be proven exact and the reason (`WITHIN_NO_FORM`)
    /// follows `cannot`.
    fn typekin_exact_unknown(
        &self,
        path: &syn::Path,
        cannot: &str,
        why: &proc_macro2::Ident,
    ) -> TokenStream {
        let el = &self.el;
        let raw = self.ctx.names.get(IntegralName::WithinRaw);
        let fits = match self.repr().is_signed() {
            true => quote! {
                if __signed {
                    __bits <= #el::BITS
                }
                else {
                    __bits < #el::BITS
                }
            },
            false => quote! { !__signed && __bits <= #el::BITS },
        };
        return quote! {
            let (__signed, __bits): (::core::primitive::bool, ::core::primitive::u32) = <#path>::#raw;
            if !(#fits) {
                __typekin_within_explain(#cannot, <#path>::#why)
            }
        };
    }

    /// Each check is implied when every value the table admits within the
    /// raw type passes it, tested as validation runs it: each domain
    /// conjunct (its index, its condition on `value`) on every such value,
    /// each callback only on values every conjunct and every earlier
    /// callback passed. A value outside the raw type refutes an `exact`
    /// friend and is skipped otherwise.
    fn typekin_table_tier(
        &self,
        callbacks: &[(usize, TokenStream)],
        conjuncts: &[(usize, TokenStream)],
        path: &syn::Path,
        exact: Option<&ExactTexts>,
    ) -> TokenStream {
        let el = &self.el;
        let raw = self.ctx.names.get(IntegralName::WithinRaw);
        let (lo, hi) = self.table_bounds();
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
        let tests = quote! {
            let __value = __raw as #el;
            #(#conjunct_tests)*
            #callback_tests
        };
        let checked = match exact {
            Some(ExactTexts { lossy, .. }) => quote! {
                if __raw < #lo || __raw > #hi {
                    let __counterexample =
                        (__raw < 0, __raw.unsigned_abs() as ::core::primitive::u128);
                    __typekin_within_refute(#lossy, __counterexample);
                }
                #tests
            },
            None => quote! {
                if __raw >= #lo && __raw <= #hi {
                    #tests
                }
            },
        };
        return quote! {
            #(#start)*
            let __signed: ::core::primitive::bool = <#path>::#raw.0;
            let mut __index = 0usize;
            while __index < 256 {
                if __table[__index] {
                    let __raw: ::core::primitive::i16 = if __signed {
                        __index as ::core::primitive::i16 - 128
                    }
                    else {
                        __index as ::core::primitive::i16
                    };
                    #checked
                }
                __index += 1;
            }
        };
    }

    /// Each domain conjunct at `width` (after `callbacks` callbacks) is
    /// implied when the source's form lies in the conjunct's; callbacks have
    /// no form and stay checked.
    fn typekin_form_tier(
        &self,
        callbacks: usize,
        width: Width,
    ) -> TokenStream {
        let (min, max) = self.raw_extremes();
        let forms = self
            .ctx
            .cfg
            .validation
            .resolved()
            .map(|it| it.conjunct_values(width))
            .unwrap_or_default();
        let checks = forms.into_iter().enumerate().filter_map(|(i, form)| {
            let target = form.ok()?.tokens();
            let index = callbacks + i;
            return Some(quote! {
                __implied[#index] = ::core::matches!(
                    __typekin_within_subset(__source, #target, #min, #max),
                    __TypekinWithin::Proven
                );
            });
        });
        return quote! { #(#checks)* };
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
                {__TYPEKIN_WITHIN_BUDGET}: "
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
                {__TYPEKIN_WITHIN_BUDGET}: "
            ),
            cannot,
        };
    }
}

/// A proof's message heads (`ProofTexts`) as its body names them: literals,
/// or the shared check's parameters (`make_within_check`).
struct ProofHeads {
    range: TokenStream,
    domain: TokenStream,
    cannot: TokenStream,
    budget: TokenStream,
}

impl ProofHeads {
    fn literals(texts: &ProofTexts) -> Self {
        let ProofTexts {
            range,
            domain,
            cannot,
            budget,
        } = texts;
        return Self {
            range: quote! { #range },
            domain: quote! { #domain },
            cannot: quote! { #cannot },
            budget: quote! { #budget },
        };
    }

    fn parameters() -> Self {
        return Self {
            range: quote! { __range },
            domain: quote! { __domain },
            cannot: quote! { __cannot },
            budget: quote! { __budget },
        };
    }
}

/// `head`, then `value` in decimal, as the generated proofs write them.
fn message(
    head: &str,
    value: Int,
) -> String {
    let mut text = __TypekinWithinText::new();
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
