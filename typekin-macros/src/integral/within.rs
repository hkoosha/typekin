//! `Within` friends of integral targets, and the constants every integral
//! source publishes for them (`domain::within`).
//!
//! A source publishes its raw type, its form per pointer width (or why it
//! has none), and for 8-bit raw types the table of its validation, all from
//! its API domain (`domain`, not `refine`; ADR 0041). A target proves each
//! wrapper friend in an associated constant that rustc evaluates: the table
//! against the target's own (accepted) validation when both are
//! const-callable, else the source's form against the target's with the
//! shared check. Primitive sources are decided here, at expansion. The
//! same machinery proves that `refine`'s callbacks reject every value its
//! set admits outside `domain`.

use proc_macro2::{
    Literal,
    TokenStream,
};
use quote::{
    ToTokens,
    quote,
};
use syn::ext::IdentExt as _;
use syn::parse_quote;

use crate::domain::within::{
    Form,
    Opaque,
    emit_check,
    emit_messages,
    subset,
};
use crate::domain::within_const::{
    __TYPEKIN_WITHIN_BUDGET,
    __TypekinWithin,
    __TypekinWithinText,
};
use crate::integral::cfg::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::maker::Maker;
use crate::rt::engines::WITHIN;
use crate::zz_friend::{
    Capability,
    Friend,
};
use crate::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
    Validation,
    callback_names,
};
use crate::zz_runner::MkErr;
use crate::zz_values::{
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

    /// The constants a `Within` target reads, and the raw accessor its
    /// conversion calls.
    pub(crate) fn make_within_source(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::WithinSource) {
            return TokenStream::new();
        }

        let el = &self.el;
        let names = &self.ctx.names;
        let raw = names.get(IntegralName::WithinRaw);
        let form = names.get(IntegralName::WithinForm);
        let why = names.get(IntegralName::WithinWhy);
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
        let why_values = forms.map(|it| {
            let why = it.err().map(|it| it.describe(&ty)).unwrap_or_default();
            return why.into_token_stream();
        });
        let form = per_width_const(
            &form,
            &quote! {
                ::core::option::Option<(
                    u128,
                    &'static [(u128, bool, u128, bool, u128)],
                )>
            },
            form_values,
        );
        let why = per_width_const(&why, &quote! { &'static str }, why_values);
        let table_value = self.within_table();
        let raw_fn = self.within_raw_fn();
        let read_fn = self.within_read_fn();
        let lax = names.get(IntegralName::WithinLax);
        let is_lax = self.lax() && self.ctx.cfg.validation.has_validation();

        return quote! {
            #[doc(hidden)]
            pub const #raw: (bool, u32) = (#signed, #el::BITS);
            #form
            #why
            #[doc(hidden)]
            pub const #table: ::core::option::Option<[bool; 256]> =
                #table_value;
            #[doc(hidden)]
            pub const #lax: bool = #is_lax;
            #raw_fn
            #read_fn
        };
    }

    /// The raw value a target's conversion reads, when the wrapper has a
    /// raw getter.
    fn within_raw_fn(&self) -> Option<TokenStream> {
        let cfg = &self.ctx.cfg;
        if !cfg.flags.has(IntegralFlag::FnConvRaw) && cfg.get_raw.is_none() {
            return None;
        }
        let el = &self.el;
        let raw = &self.ctx.self_raw;
        let name = self.ctx.names.get(IntegralName::WithinRawFn);
        return Some(quote! {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn #name(self) -> #el {
                return #raw;
            }
        });
    }

    /// The wrapper built from a raw value a packed record stored, `None`
    /// where validation rejects it. Under `enforcement = lax` it validates
    /// only with debug assertions, as the record's reads promise: release
    /// builds return what was stored. `const` like `try_make`.
    fn within_read_fn(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::WithinReadFn);
        let check = match self.lax() {
            true => self.lax_check(&quote! { value }),
            false => Check::Validate,
        };
        let body = self.construction(quote! { value }, check, OnInvalid::None);
        let konst = Konst::konst(
            !cfg.validation.has_validation()
                || cfg.konst_for(&[Konsts::TryMake]),
        );
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        return quote! {
            #[doc(hidden)]
            #must_use
            #[inline(always)]
            #track_caller
            pub #konst fn #name(
                value: #el,
            ) -> ::core::option::Option<Self> {
                #body
            }
        };
    }

    /// The values the wrapper can hold at `width`, as dependents see them:
    /// every raw value when its value field is visible, else what the API
    /// domain admits (ADR 0041: `refine` narrows what is held, never what
    /// is published); none under `enforcement = lax`, whose release builds
    /// hold values outside it.
    fn source_form(
        &self,
        width: Width,
    ) -> Result<Form, Opaque> {
        let repr = self.repr();
        let cfg = &self.ctx.cfg;
        if cfg.visible_value {
            return Ok(Form::full(repr, width));
        }
        if self.lax() && cfg.validation.has_validation() {
            return Err(Opaque::Lax);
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
    /// holds raw `i` (`u8`) or `i - 128` (`i8`). None under
    /// `enforcement = lax`, as for `source_form`.
    fn within_table(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let decode = match self.repr() {
            N::U008 => quote! { index as u8 },
            N::I008 => quote! { (index as i16 - 128) as i8 },
            _ => return quote! { ::core::option::Option::None },
        };
        if cfg.visible_value || !cfg.validation.has_validation() {
            return quote! { ::core::option::Option::Some([true; 256]) };
        }
        let api_callbacks = cfg.validation.api_view().callbacks.is_empty();
        if self.lax() || !(api_callbacks || self.validation_konst()) {
            return quote! { ::core::option::Option::None };
        }
        let el = &self.el;
        let validation = cfg.validation.api_emit(&quote! { value });
        return quote! {
            {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: #el = #decode;
                    table[index] = #validation;
                    index += 1;
                }
                ::core::option::Option::Some(table)
            }
        };
    }

    /// Whether validation runs in const items: a domain alone always does,
    /// and callbacks do when a generated `const fn` (`try_make`,
    /// `_or_panic`) already runs them, so rustc already requires them to be
    /// const.
    pub(crate) fn validation_konst(&self) -> bool {
        let cfg = &self.ctx.cfg;
        let try_make = cfg.flags.has(IntegralFlag::FnTryMake)
            && cfg.konst_for(&[Konsts::TryMake]);
        let or_panic =
            cfg.flags.has(IntegralFlag::FnOrPanic) && cfg.helper_konst();
        return cfg.validation.callbacks.is_empty() || try_make || or_panic;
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
            let primitive =
                path.get_ident().and_then(|it| Num::of(it.to_string()));
            let proof = match primitive {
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

    /// A primitive domain source at every width: `true` when proven,
    /// `false` when rustc proves it from the table (an 8-bit source, a
    /// target opaque at some width), an error when refuted at some width or
    /// unprovable.
    fn decide_primitive(
        &self,
        friend: &Friend,
        source: N,
    ) -> syn::Result<bool> {
        let label = spelled(friend);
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

        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::WithinFn);
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let violated = "typekin within proof violated";
        let body = self.construction(
            quote! { raw },
            Check::DebugOnly(violated),
            OnInvalid::Panic(violated.to_string()),
        );
        let track_caller = self.track_write();
        return quote! {
            /// Builds a value from a `Within` friend, whose every value
            /// lies in the domain (proven at compile time); debug builds
            /// still check it.
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(raw: #el) -> Self {
                #body
            }
        };
    }

    /// The seal conversion of a `Within` friend: the raw value of its
    /// domain source, cast losslessly once proven; a `via` friend converts
    /// into its `via` type with `Into` first. A generic target's proof runs
    /// where the conversion is instantiated.
    pub(crate) fn within_conversion(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let el = &self.el;
        let path = friend.domain_source();
        let source = self.target.external_type(&parse_quote! { #path });
        let friend_value = match &friend.via {
            Some(_) => {
                quote! { <Self as ::core::convert::Into<#source>>::into(self) }
            }
            None => quote! { self },
        };
        let value =
            match path.get_ident().and_then(|it| Num::of(it.to_string())) {
                Some(_) => quote! { #friend_value as #el },
                None => {
                    let raw = self.ctx.names.get(IntegralName::WithinRawFn);
                    quote! { <#source>::#raw(#friend_value) as #el }
                }
            };
        let force = match self.within_proof(friend) {
            WithinProof::Compiled { index, .. }
                if self.target.has_generics() =>
            {
                let target = self.target.ty();
                let proof =
                    self.ctx.names.get(IntegralName::WithinProof(index));
                Some(quote! { let () = <#target>::#proof; })
            }
            _ => None,
        };
        return quote! {
            #force
            return #value;
        };
    }

    /// The doc line on a `Within` friend's `make`.
    pub(crate) fn within_doc(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let source = spelled_path(friend.ty.path());
        let ty = self.target.ident.unraw();
        let by = match self.within_proof(friend) {
            WithinProof::Expanded => "typekin at expansion",
            WithinProof::Compiled { .. } => "rustc at compile time",
        };
        let values = match &friend.via {
            Some(via) => format!(
                "`{source}` converts into `{}`, and every value of it",
                spelled_path(via)
            ),
            None => format!("every value of `{source}`"),
        };
        let doc = format!(
            " Cannot fail validation: {values} lies in the domain of `{ty}` \
            (proven by {by})."
        );
        return quote! { #[doc = #doc] };
    }

    /// The proof constants, one per friend rustc proves.
    pub(crate) fn make_within_proofs(&self) -> TokenStream {
        return self
            .within
            .iter()
            .filter_map(|(friend, proof)| {
                let WithinProof::Compiled { index, primitive } = proof
                else {
                    return None;
                };
                let name =
                    self.ctx.names.get(IntegralName::WithinProof(*index));
                let body = self.within_proof_body(friend, *primitive);
                return Some(quote! {
                    #[doc(hidden)]
                    const #name: () = #body;
                });
            })
            .collect();
    }

    /// The shared check and message helpers (under `rt`, the runtime's,
    /// imported), then the constants that force a non-generic target's
    /// proofs, its `typekin` friends' implied checks, and its `refine`
    /// proof, during `cargo check`. `Rescale` friends that rustc proves
    /// explain a missing form with the message helpers too.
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
        if proofs.is_empty()
            && implied.is_empty()
            && refine.is_none()
            && !self.rescale_compiled()
        {
            return TokenStream::new();
        }

        let engine = match self.ctx.cfg.rt() {
            Some(rt) => WITHIN.imports(&rt),
            None => {
                let check = emit_check();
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
                #(const _: &[bool] = <#target>::#implied;)*
                #refine
            }
        });
        return quote! {
            #engine

            #forced
        };
    }

    /// The proof that `refine`'s callbacks reject every value its set
    /// admits outside `domain` (ADR 0041), where it admits some: an
    /// associated constant rustc evaluates, calling the callbacks on each
    /// of those values (`ValidationCfg::escapes`) at the pointer width
    /// compiled for, and failing with the first they accept. A non-generic
    /// type forces it during `cargo check` (`ekran_within`), a generic one
    /// where a constructor is instantiated (`refine_force`).
    pub(crate) fn make_refine_proof(&self) -> TokenStream {
        let validation = &self.ctx.cfg.validation;
        let Some(escapes) = validation.escapes()
        else {
            return TokenStream::new();
        };
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::RefineProof);
        let callbacks = validation.refine_callbacks();
        let accepts = Validation::new(None, callbacks, &quote! { value });
        let head = format!(
            "{}: refine not within domain: value not in {} accepted by {}: ",
            self.target.ident.unraw(),
            validation.api_domain_text(),
            callback_names(callbacks),
        );
        let counterexample = match self.repr().is_signed() {
            true => quote! { (value < 0, value.unsigned_abs() as u128) },
            false => quote! { (false, value as u128) },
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
                let pieces: &[(bool, u128, u128)] = &[#(#pieces),*];
                let step = #step as #el;
                let mut piece = 0usize;
                while piece < pieces.len() {
                    let (negative, magnitude, members) = pieces[piece];
                    let mut value = if negative {
                        (0 as #el).wrapping_sub(magnitude as #el)
                    }
                    else {
                        magnitude as #el
                    };
                    let mut member = 0u128;
                    while member < members {
                        if #accepts {
                            __typekin_within_refute(#head, #counterexample);
                        }
                        value = value.wrapping_add(step);
                        member += 1;
                    }
                    piece += 1;
                }
            };
        });
        let check = per_width_statement(checks);
        return quote! {
            #[doc(hidden)]
            const #name: () = { #check };
        };
    }

    /// The statement that forces a generic type's `refine` proof
    /// (`make_refine_proof`) in a constructor, where it is instantiated.
    pub(crate) fn refine_force(&self) -> Option<TokenStream> {
        let validation = &self.ctx.cfg.validation;
        if !self.target.has_generics() || validation.escapes().is_none() {
            return None;
        }
        let target = self.target.ty();
        let name = self.ctx.names.get(IntegralName::RefineProof);
        return Some(quote! { let () = <#target>::#name; });
    }

    /// A proof constant's body: the table tier when the source has a table
    /// and the target's validation is const-callable, else the form tier.
    fn within_proof_body(
        &self,
        friend: &Friend,
        primitive: Option<N>,
    ) -> TokenStream {
        let texts = ProofTexts::new(self, friend);
        let (table, form) = match primitive {
            Some(_) => {
                (quote! { ::core::option::Option::Some([true; 256]) }, None)
            }
            None => {
                let path = friend.domain_source();
                let names = &self.ctx.names;
                let table = names.get(IntegralName::WithinTable);
                let form = names.get(IntegralName::WithinForm);
                let why = names.get(IntegralName::WithinWhy);
                (
                    quote! { <#path>::#table },
                    Some(self.within_form_tier(
                        &quote! { <#path>::#form },
                        &quote! { <#path>::#why },
                        &texts,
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
        let table_tier = self.within_table_tier(&signed, &texts);
        let otherwise = form.map(|form| quote! { else { #form } });
        return quote! {
            {
                if let ::core::option::Option::Some(table) = #table {
                    #table_tier
                }
                #otherwise
            }
        };
    }

    /// Each value the source's table admits must fit the raw type and pass
    /// the target's own validation.
    fn within_table_tier(
        &self,
        signed: &TokenStream,
        texts: &ProofTexts,
    ) -> TokenStream {
        let el = &self.el;
        let validation = &self.ctx.validation;
        let (min, max) = self.target_bounds(Width::W16);
        let clamp = |it: Int| it.to_i128().clamp(-128, 255) as i16;
        let lo = Literal::i16_unsuffixed(clamp(min));
        let hi = Literal::i16_unsuffixed(clamp(max));
        let ProofTexts { range, domain, .. } = texts;
        return quote! {
            let signed: bool = #signed;
            let mut index = 0usize;
            while index < 256 {
                if table[index] {
                    let raw: i16 = if signed {
                        index as i16 - 128
                    }
                    else {
                        index as i16
                    };
                    let counterexample = (raw < 0, raw.unsigned_abs() as u128);
                    if raw < #lo || raw > #hi {
                        __typekin_within_refute(#range, counterexample);
                    }
                    let value = raw as #el;
                    if !(#validation) {
                        __typekin_within_refute(#domain, counterexample);
                    }
                }
                index += 1;
            }
        };
    }

    /// The source's form against the target's, per pointer width, or the
    /// reason one of them has none.
    fn within_form_tier(
        &self,
        source_form: &TokenStream,
        source_why: &TokenStream,
        texts: &ProofTexts,
    ) -> TokenStream {
        let ProofTexts {
            range,
            domain,
            cannot,
            budget,
        } = texts;
        let el = &self.el;
        let min = match self.repr().is_signed() {
            true => quote! { (true, (#el::MIN as i128).unsigned_abs()) },
            false => quote! { (false, 0u128) },
        };
        let max = quote! { (false, #el::MAX as u128) };
        let checks = Width::ALL.map(|width| {
            return match self.target_form(width) {
                Ok(target) => {
                    let target = target.tokens();
                    quote! {
                        match __typekin_within_subset(source, #target, #min, #max) {
                            __TypekinWithin::Proven => {}
                            __TypekinWithin::Range(negative, magnitude) => {
                                __typekin_within_refute(#range, (negative, magnitude))
                            }
                            __TypekinWithin::Domain(negative, magnitude) => {
                                __typekin_within_refute(#domain, (negative, magnitude))
                            }
                            __TypekinWithin::Budget(needed) => {
                                __typekin_within_refute(#budget, (false, needed))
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
                ::core::option::Option::Some(source) => { #check }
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
                let constructor = self.typekin_constructor(index);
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
        let ty = self.target.ident.unraw();
        let domain = spelled_path(friend.domain_source());
        let converts = match &friend.via {
            Some(_) => format!("Converts into `{domain}`, then skips"),
            None => "Skips".to_string(),
        };
        let doc = format!(
            " {converts} each check of `{ty}` that the domain of `{domain}` \
            implies (decided by rustc at compile time)."
        );
        return quote! { #[doc = #doc] };
    }

    /// The constructors a `typekin` friend's `make` and `try_make` call in
    /// place of `_or_panic` and `_try_make` (or `_or_err`, where
    /// construction reports failure instead): the type's validation, each
    /// check the friend's domain implies skipped.
    fn typekin_constructor(
        &self,
        index: usize,
    ) -> TokenStream {
        let el = &self.el;
        let names = &self.ctx.names;
        let name = names.get(IntegralName::TypekinFn(index));
        let implied = names.get(IntegralName::TypekinImplied(index));
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let validation = || {
            return self.ctx.cfg.validation.emit_skipping(
                &quote! { it },
                |i| quote! { Self::#implied[#i] },
            );
        };
        let Some(failure) = &self.ctx.failure
        else {
            let body = self.construction_by(
                validation(),
                quote! { it },
                Check::Validate,
                OnInvalid::Panic(self.message(Failure::Value)),
            );
            let FnAttrs {
                must_use,
                track_caller,
            } = FnAttrs::of(self.validation_panics(), Output::Value);
            let try_name = names.get(IntegralName::TypekinTryFn(index));
            let rejection = self.rejection();
            let try_body = self.construction_by(
                validation(),
                quote! { it },
                Check::Validate,
                OnInvalid::Err(self.rejected(quote! { it })),
            );
            let try_track_caller = self.track_rejecting_write();
            return quote! {
                #[doc(hidden)]
                #must_use
                #[inline(always)]
                #track_caller
                pub(self) #konst fn #name(it: #el) -> Self {
                    #body
                }

                #[doc(hidden)]
                #[inline(always)]
                #try_track_caller
                pub(self) #konst fn #try_name(
                    it: #el,
                ) -> ::core::result::Result<Self, #rejection> {
                    #try_body
                }
            };
        };
        let none = self.no_result();
        let invalid = match &self.ctx.error {
            Some(error) => quote! { #error::Invalid(it) },
            None => quote! { ::core::option::Option::Some(it) },
        };
        let body = self.construction_by(
            validation(),
            quote! { it },
            Check::Validate,
            OnInvalid::Err(invalid),
        );
        let track_caller = self.track_rejecting_write();
        return quote! {
            #[doc(hidden)]
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(
                it: ::core::option::Option<#el>,
            ) -> ::core::result::Result<Self, #failure> {
                let ::core::option::Option::Some(it) = it
                else {
                    return ::core::result::Result::Err(#none);
                };
                #body
            }
        };
    }

    /// `__TYPEKIN_IMPLIED_{index}`: per check of the type's validation
    /// (callbacks first, then the domain's conjuncts), whether every value
    /// `friend` holds passes it, so that its `make` skips it. A `lax`
    /// source holds unchecked values and fails to compile here.
    fn typekin_implied(
        &self,
        index: usize,
        friend: &Friend,
    ) -> TokenStream {
        let name = self.ctx.names.get(IntegralName::TypekinImplied(index));
        let path = friend.domain_source();
        let lax = self.ctx.names.get(IntegralName::WithinLax);
        let message = format!(
            "{} uses enforcement = lax and publishes no domain; remove \
            typekin",
            spelled_path(path)
        );
        let values = Width::ALL.map(|width| {
            let tiers = self.typekin_tiers(path, width);
            return quote! {
                &{
                    if <#path>::#lax {
                        ::core::panic!(#message);
                    }
                    #tiers
                }
            };
        });
        let items = by_width(values).into_iter().map(|(cfg, value)| {
            return quote! {
                #cfg
                #[doc(hidden)]
                const #name: &'static [bool] = #value;
            };
        });
        return quote! { #(#items)* };
    }

    /// The implied checks at `width`, as an array: exact from an 8-bit
    /// source's table where the checks are const-callable, else from the
    /// source's form against each domain conjunct's.
    fn typekin_tiers(
        &self,
        path: &syn::Path,
        width: Width,
    ) -> TokenStream {
        let names = &self.ctx.names;
        let table = names.get(IntegralName::WithinTable);
        let form = names.get(IntegralName::WithinForm);
        let raw = names.get(IntegralName::WithinRaw);
        let validation = &self.ctx.cfg.validation;
        let callbacks = validation.callbacks.len();
        let conjuncts = validation
            .resolved()
            .map(|it| it.emit_conjuncts(width, &quote! { value }))
            .unwrap_or_default();
        let count = callbacks + conjuncts.len();
        let callback_checks = validation
            .callbacks
            .iter()
            .enumerate()
            .filter(|_| self.validation_konst());
        let table_checks = callback_checks
            .map(|(i, it)| (i, quote! { #it(value) }))
            .chain(
                conjuncts
                    .into_iter()
                    .enumerate()
                    .map(|(i, it)| (callbacks + i, it)),
            )
            .collect::<Vec<_>>();
        let table_tier =
            self.typekin_table_tier(&table_checks, count, path, &raw);
        let form_tier = self.typekin_form_tier(callbacks, width);
        return quote! {
            let mut implied = [false; #count];
            match <#path>::#table {
                ::core::option::Option::Some(table) => { #table_tier }
                ::core::option::Option::None => {
                    match <#path>::#form {
                        ::core::option::Option::Some(source) => {
                            #form_tier
                        }
                        ::core::option::Option::None => {}
                    }
                }
            }
            implied
        };
    }

    /// Each check `checks` lists (its index, its condition on `value`) is
    /// implied when every value the table admits fits the raw type and
    /// passes it.
    fn typekin_table_tier(
        &self,
        checks: &[(usize, TokenStream)],
        count: usize,
        path: &syn::Path,
        raw: &proc_macro2::Ident,
    ) -> TokenStream {
        let el = &self.el;
        let (min, max) = self.target_bounds(Width::W16);
        let clamp = |it: Int| it.to_i128().clamp(-128, 255) as i16;
        let lo = Literal::i16_unsuffixed(clamp(min));
        let hi = Literal::i16_unsuffixed(clamp(max));
        let start = checks.iter().map(|(index, _)| {
            return quote! { implied[#index] = true; };
        });
        let tests = checks.iter().map(|(index, check)| {
            return quote! {
                if !(#check) {
                    implied[#index] = false;
                }
            };
        });
        return quote! {
            #(#start)*
            let signed: bool = <#path>::#raw.0;
            let mut index = 0usize;
            while index < 256 {
                if table[index] {
                    let raw: i16 = if signed {
                        index as i16 - 128
                    }
                    else {
                        index as i16
                    };
                    if raw < #lo || raw > #hi {
                        implied = [false; #count];
                        break;
                    }
                    let value = raw as #el;
                    #(#tests)*
                }
                index += 1;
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
        let el = &self.el;
        let min = match self.repr().is_signed() {
            true => quote! { (true, (#el::MIN as i128).unsigned_abs()) },
            false => quote! { (false, 0u128) },
        };
        let max = quote! { (false, #el::MAX as u128) };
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
                implied[#index] = ::core::matches!(
                    __typekin_within_subset(source, #target, #min, #max),
                    __TypekinWithin::Proven
                );
            });
        });
        return quote! { #(#checks)* };
    }
}

/// The message parts of one friend's proof: static heads, each followed by
/// its context (ADR 0035).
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
        return Self::of(maker, &spelled(friend));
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
            range: format!("{refuted} outside {}: ", maker.el),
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

/// A friend as its proofs name it, without token spacing: its source type,
/// followed by `via` and the `via` type where it has one.
fn spelled(friend: &Friend) -> String {
    let source = spelled_path(friend.ty.path());
    return match &friend.via {
        Some(via) => format!("{source} via {}", spelled_path(via)),
        None => source,
    };
}

/// A path as written, without token spacing.
fn spelled_path(path: &syn::Path) -> String {
    return path.to_token_stream().to_string().replace(' ', "");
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

/// `#[doc(hidden)] pub const #name: #ty = #value;`, once, or once per
/// pointer width when the values differ.
fn per_width_const(
    name: &proc_macro2::Ident,
    ty: &TokenStream,
    values: [TokenStream; Width::COUNT],
) -> TokenStream {
    let items = by_width(values).into_iter().map(|(cfg, value)| {
        return quote! {
            #cfg
            #[doc(hidden)]
            pub const #name: #ty = #value;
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
