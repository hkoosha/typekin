//! The friends of an integral type: which ones there are, and what its
//! operators and protocol traits do for each. `friend_proofs` decides what is
//! proven about their values, `zmachinery::friend` writes the protocol.

use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use syn::{
    Path,
    Visibility,
    parse_quote,
};

use crate::typ::integral::cfg::{
    Cfg,
    Kind,
    Translation,
};
use crate::typ::integral::compute::{
    Body,
    OpRef,
    Placement,
};
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::forward::{
    CheckedItems,
    OptionHelpers,
};
use crate::typ::integral::friend_proofs::{
    fits_raw,
    published_fits,
};
use crate::typ::integral::impls::{
    RhsForms,
    SlotForm,
};
use crate::typ::integral::maker::{
    Constructor,
    Maker,
};
use crate::typ::integral::overlay::{
    Arithmetic,
    FacetArith,
    RhsKind,
    Slot,
};
use crate::typ::integral::produce::Produce;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::facet::rows::MathOps;
use crate::zmachinery::friend::{
    Capability,
    Construction,
    FacetProtocol,
    Friend,
    Grant,
    Implied,
    Narrow,
    Protocol,
    ProtocolCapability,
    ProtocolFriend,
    Reporting,
    TryMakeWith,
    any_friend_has,
    emit_protocol,
    upsert_friend,
};
use crate::zmachinery::hide::anchor_path;
use crate::zmachinery::lib::{
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    Named as _,
    Output,
    panic_with,
};
use crate::zmachinery::quote::{
    ToTokens as _,
    generated,
    quote,
    quote_into,
};
use crate::zmachinery::runner::{
    MkErr,
    ToCollection,
};
use crate::zmachinery::values::{
    N,
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
    Width,
    pointer_width_cfg,
};

/// The friend protocol's capability traits that integral declares where
/// something uses them, in declaration order; then `Within` and `Rescale`.
const PROTOCOL_TRAITS: &[Capability] = &[
    Capability::Make,
    Capability::Math,
    Capability::Bit,
    Capability::Rel,
    Capability::Within,
    Capability::Rescale,
];

/// How the impls of one slot take its right-hand side.
struct RhsSide {
    /// The impl's generic parameters.
    parameters: TokenStream,
    /// The impl's where clause.
    where_clause: TokenStream,
    /// The right-hand type.
    ty: TokenStream,
    /// The raw operand of the right-hand side `rhs`.
    raw: TokenStream,
}

/// A `Make` source whose value must be checked before its primitive cast.
enum NarrowSource {
    /// A type whose domain says whether its raw type is signed.
    Published,
    Primitive(N),
}

/// The friend a built-in friendship is granted to.
#[derive(Clone, Copy)]
struct Builtin {
    is_target: bool,
    is_generic: bool,
    is_validated: bool,
    /// The target's same-type `==` is a derived `PartialEq`
    /// (`Cfg::structural_eq`): it is not its own `Rel` friend.
    structural_eq: bool,
}

/// A capability every built-in friend gets when `applies` holds.
struct BuiltinRule {
    capability: Capability,
    applies: fn(&Cfg, Builtin) -> bool,
}

/// Generic Self operations share the RHS protocol: separate Self impls would
/// overlap when downstream parameters satisfy it.
const BUILTIN_RULES: &[BuiltinRule] = &[
    // The primitive constructs an unvalidated type (`make`); the type
    // is its own `Make` friend for `of`.
    BuiltinRule {
        capability: Capability::Make,
        applies: |cfg, it| {
            return !it.is_validated && (!it.is_target || !cfg.without_of);
        },
    },
    BuiltinRule {
        capability: Capability::Math,
        applies: |cfg, it| {
            return !it.is_target && cfg.primitive.contains(&Capability::Math);
        },
    },
    BuiltinRule {
        capability: Capability::Rel,
        applies: |cfg, it| {
            return match it.is_target {
                true => !it.structural_eq,
                false => cfg.primitive.contains(&Capability::Rel),
            };
        },
    },
    BuiltinRule {
        capability: Capability::Bit,
        applies: |cfg, it| {
            return !it.is_target && cfg.primitive.contains(&Capability::Bit);
        },
    },
    BuiltinRule {
        capability: Capability::Math,
        applies: |cfg, it| {
            return it.is_generic
                && it.is_target
                && cfg.flags.has(IntegralFlag::SelfMath);
        },
    },
    BuiltinRule {
        capability: Capability::Bit,
        applies: |cfg, it| {
            return it.is_generic
                && it.is_target
                && cfg.flags.has(IntegralFlag::SelfBit);
        },
    },
];

impl Maker {
    /// The conversion of a friend's seal: the target's raw value, a `mapped`
    /// type's function, else the friend's own raw value
    /// (`published_conversion`).
    fn friend_conversion(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        if self.target.is_target(friend.ty.path()) {
            let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
            return quote! { return #raw_fn(self); };
        }
        if let Some(conversion) = &friend.conv {
            let conversion = self.target.qualify_path(&anchor_path(conversion));
            return quote! { return #conversion(self); };
        }
        return self.published_conversion(friend);
    }

    /// Rejects the declared friends that cannot work, then adds the ones every
    /// type has: itself, its primitive (`BUILTIN_RULES`) and, without
    /// validation, each primitive that fits.
    pub(crate) fn fix_friendship(&mut self) -> syn::Result<()> {
        let target: Path = syn::parse2(self.target.ty())
            .expect("integral targets emit valid type paths");

        self.reject_mapped_self()?;
        self.reject_lossy_relations()?;
        self.reject_unreported_narrowing()?;

        let target_friend = self
            .ctx
            .cfg
            .friends
            .iter()
            .find(|friend| self.target.is_target(friend.ty.path()))
            .cloned()
            .unwrap_or_else(|| Friend::from(&target));
        self.reject_self_operator_friend(&target_friend)?;

        let is_generic = self.target.has_generics();
        let structural_eq = self.ctx.cfg.structural_eq(is_generic);
        for (f_def, is_validated) in [
            (target_friend, false),
            (
                Friend::from(self.el),
                self.ctx.cfg.validation.has_validation(),
            ),
        ] {
            let builtin = Builtin {
                is_target: self.target.is_target(f_def.ty.path()),
                is_generic,
                is_validated,
                structural_eq,
            };
            let granted = BUILTIN_RULES
                .iter()
                .filter(|rule| (rule.applies)(&self.ctx.cfg, builtin))
                .map(|rule| rule.capability)
                .vec();
            upsert_friend(&mut self.ctx.cfg.friends, f_def, |it| {
                for capability in granted {
                    it.capabilities.insert(capability.ident());
                }
                // A declared `Rel for Self` says what the derive does;
                // its impls would overlap the derived ones.
                if builtin.is_target && builtin.structural_eq {
                    it.capabilities.retain(|capability| {
                        return Capability::of(capability)
                            != Some(Capability::Rel);
                    });
                }
            });
        }

        self.add_safe_cast_make_friends();

        return self.reject_primitive_left();
    }

    /// `primitive_left` puts the primitive on the left of the comparisons
    /// its `Rel` friendship gives the type; without it there are none.
    fn reject_primitive_left(&self) -> syn::Result<()> {
        let cfg = &self.ctx.cfg;
        if !cfg.flags.has(IntegralFlag::PrimitiveLeft) {
            return Ok(());
        }
        let el = self.el.name();
        let compares = cfg
            .friends
            .get(&Friend::from(self.el))
            .is_some_and(|it| it.has(Capability::Rel));
        if compares {
            return Ok(());
        }
        return cfg.explicit_span(IntegralFlag::PrimitiveLeft).fail(format!(
            "primitive_left needs `{el}` to compare with the type; \
            declare `friend = Rel for {el}`",
        ));
    }

    /// The type converts to its raw value by itself.
    fn reject_mapped_self(&self) -> syn::Result<()> {
        for friend in &self.ctx.cfg.friends {
            let path = friend.ty.path();
            if friend.conv.is_some() && self.target.is_target(path) {
                return path.fail(
                    "a type reads its own raw value; declare it in `friend`",
                );
            }
        }
        return Ok(());
    }

    /// Self operators come from `self_math`/`self_bit`, not from a friend.
    fn reject_self_operator_friend(
        &self,
        target_friend: &Friend,
    ) -> syn::Result<()> {
        let Some(it) = self.ctx.cfg.friends.get(target_friend)
        else {
            return Ok(());
        };
        if it.has(Capability::Math) {
            return it
                .ty
                .path()
                .fail("self math operations use `self_math`, not `friend`");
        }
        if it.has(Capability::Bit) {
            return it
                .ty
                .path()
                .fail("self bit operations use `self_bit`, not `friend`");
        }
        return Ok(());
    }

    /// Every primitive that casts safely into the target becomes a `Make`
    /// friend, gated by `cfg` when only some pointer widths allow it.
    fn add_safe_cast_make_friends(&mut self) {
        if self.ctx.cfg.validation.has_validation() {
            return;
        }

        for source in Num::items() {
            if source == self.el {
                continue;
            }
            let Some(cfg) = pointer_width_cfg(|width| {
                source.can_safe_cast_to(self.el, width)
            })
            else {
                continue;
            };
            let mut newly_added = false;
            upsert_friend(
                &mut self.ctx.cfg.friends,
                Friend::from(source),
                |friend| {
                    newly_added =
                        friend.capabilities.insert(Capability::Make.ident());
                },
            );
            if newly_added && !cfg.is_empty() {
                self.conditional_make.insert(source, cfg);
            }
        }
    }

    /// A primitive `friend` converts with `as`, which may round into a float
    /// or truncate into an integer. `Make` allows that: a float rounds, and an
    /// integer is range-checked first (`friend_narrow`). Comparisons,
    /// arithmetic, and bit operations must not silently change a value, so
    /// `Rel`, `Math`, and `Bit` need a source that the raw type holds exactly
    /// at every pointer width.
    fn reject_lossy_relations(&self) -> syn::Result<()> {
        for friend in &self.ctx.cfg.friends {
            let Some(source) = friend.source_primitive()
            else {
                continue;
            };
            if friend.conv.is_some() {
                continue;
            }
            if self.ctx.cfg.kind == Kind::TotalFloat
                && matches!(source, Num::Float(_))
                && let Some(rel) = friend.capability(Capability::Rel)
            {
                return rel.fail(
                    "total_float cannot compare with a primitive float: \
                    primitive equality identifies the two signed zeros",
                );
            }
            let exact = Width::ALL.map(|width| {
                return source.can_safe_cast_to(self.el, width);
            });
            let Some(lossy) = exact.iter().position(|it| !it)
            else {
                continue;
            };
            let relation = [
                Capability::Rel,
                Capability::Math,
                Capability::Bit,
            ]
            .into_iter()
            .find_map(|it| friend.capability(it));
            let Some(capability) = relation
            else {
                if let (Num::Float(_), Num::Int(_)) = (source, self.el)
                    && !friend.has(Capability::Within)
                    && !friend.has(Capability::Rescale)
                {
                    let float = source.name();
                    return friend.ty.path().fail(format!(
                        "`{float}` is no integer; say how to round it: \
                        `mapped = Make for function({float})`"
                    ));
                }
                continue;
            };
            let at = match exact.iter().any(|it| *it) {
                true => format!(" at {}-bit pointer width", Width::ALL[lossy]),
                false => String::new(),
            };
            return capability.fail(format!(
                "{} -> {} is lossy{at}; primitive `{capability}` friends must \
                convert exactly",
                source.name(),
                self.el.name(),
            ));
        }
        return Ok(());
    }

    /// A `Make` friend whose value may not fit the raw type
    /// (`friend_narrow`) reports it as an invalid value, which a type
    /// without validation has no `error = Name` variant for.
    fn reject_unreported_narrowing(&self) -> syn::Result<()> {
        if self.ctx.cfg.validation.has_validation() || self.ctx.error.is_none()
        {
            return Ok(());
        }
        let narrowing = self
            .ctx
            .cfg
            .friends
            .iter()
            .find(|it| self.narrow_source(it).is_some());
        return match narrowing {
            Some(friend) => friend.ty.path().fail(format!(
                "`{}` may not fit `{}`, and without validation `error = {}` \
                has no `Invalid` variant to report it",
                friend.spelled(),
                self.el.name(),
                self.ctx.error.as_ref().expect("an error type"),
            )),
            None => Ok(()),
        };
    }

    /// What can overflow the raw type on a width where this `Make` exists.
    /// An automatic, width-gated `Make` exists only on lossless widths; an
    /// unconditional friendship has to fit on every width.
    fn narrow_source(
        &self,
        friend: &Friend,
    ) -> Option<NarrowSource> {
        if !matches!(self.el, Num::Int(_))
            || !friend.has(Capability::Make)
            || friend.has(Capability::Within)
            || friend.conv.is_some()
            || self.target.is_target(friend.ty.path())
        {
            return None;
        }
        if self.reads_published(friend) {
            return self
                .narrows_published(friend)
                .then_some(NarrowSource::Published);
        }
        let source @ Num::Int(integer) = friend.source_primitive()?
        else {
            return None;
        };
        if self.conditional_make.contains_key(&source)
            || Width::ALL.into_iter().all(|width| {
                return source.can_safe_cast_to(self.el, width);
            })
        {
            return None;
        }
        return Some(NarrowSource::Primitive(integer));
    }

    /// The range test shared by the panicking and reporting construction
    /// methods, on the source's value before a lossy cast can truncate it.
    fn friend_narrow(
        &self,
        friend: &Friend,
    ) -> Option<Narrow> {
        let fits = match self.narrow_source(friend)? {
            NarrowSource::Published => {
                published_fits(self.el, &self.friend_domain(friend))
            }
            NarrowSource::Primitive(source) => {
                let negative = source.is_signed().then(
                    || quote! { (__wide as ::core::primitive::i128) < 0 },
                );
                fits_raw(self.el, negative)
            }
        };
        return Some(Narrow {
            wide: self.source_value(friend),
            fits,
            panic: panic_with(&self.message(Failure::Value)),
            rejected: self.rejected(quote! { __raw }),
        });
    }

    /// The `{Op}Rhs` traits of the binary operators that have slots, in
    /// `OPS` order: every right-hand side of such an operator dispatches
    /// through one. Each is as visible as the items beside the annotated
    /// one (`visibility`): the operator impls name its `Output`, and a
    /// friend's blanket impl of a more visible trait would make that
    /// `Output` part of a more visible interface than the operator's.
    fn make_rhs_traits(
        &self,
        visibility: &Visibility,
    ) -> TokenStream {
        let slots = &self.ctx.cfg.slots;
        let mut stream = TokenStream::new();
        for operator in OPS {
            if operator.kind.has_operand() && !slots.of(operator.op).is_empty()
            {
                self.rhs_trait_decl(operator, visibility, &mut stream);
            }
        }
        return stream;
    }

    /// The `{Op}Rhs` trait a binary operator dispatches through.
    fn rhs_trait(
        &self,
        operator: Op,
    ) -> Ident {
        return self.ctx.names.get(IntegralName::RhsTrait(operator));
    }

    /// Whether `operator` is const: its `{Op}Rhs` trait and impls, its
    /// checked forms, and its assignments, which forward to them.
    pub(crate) fn rhs_konst(
        &self,
        operator: &OpSpec,
    ) -> bool {
        return self.ctx.cfg.konst_for(&operator.konsts());
    }

    /// The `{Op}Rhs` trait of `operator`, declared with `visibility`.
    fn rhs_trait_decl(
        &self,
        operator: &OpSpec,
        visibility: &Visibility,
        out: &mut TokenStream,
    ) {
        let target = self.target.ty();
        let generics = self.target.external_generics();
        let (parameters, _, where_clause) = generics.split_for_impl();
        let trait_name = self.rhs_trait(operator.op);
        let method = format_ident!("{}", operator.method);
        let konst = Konst::konst(self.rhs_konst(operator));

        let checked = self.has_checked_form(operator).then(|| {
            let checked = format_ident!("{}", operator.checked.name());
            return quote! {
                type Value;

                fn #checked(
                    __lhs: #target,
                    __rhs: Self,
                ) -> ::core::option::Option<Self::Value>;
            };
        });

        quote_into! { out =>
            #[doc(hidden)]
            #[allow(private_interfaces)]
            #visibility #konst trait #trait_name #parameters #where_clause {
                type Output;

                fn #method(
                    __lhs: #target,
                    __rhs: Self,
                ) -> Self::Output;

                #checked
            }
        };
    }

    /// How the impls of `slot` take its right-hand side: their generics
    /// (the target's, outside an impl of it, and a friend's `T`), the
    /// right-hand type, and its raw operand. A facet capability already
    /// requires the seal; a const conversion still needs its `[const]` bound.
    fn rhs_side(
        &self,
        slot: &Slot,
        is_konst: bool,
    ) -> RhsSide {
        let target = self.target.ty();
        let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
        let (parameters, where_clause) = self.target.external_header(&[], &[]);
        let same = RhsSide {
            parameters,
            where_clause,
            ty: target.clone(),
            raw: quote! { #raw_fn(__rhs) },
        };
        return match &slot.rhs {
            RhsKind::Same => same,
            RhsKind::Friend(capability) => {
                let rhs_ty = &self.ctx.rhs_ty;
                let friend = self.ctx.friends.bound(*capability);
                let seal = (is_konst || self.ctx.friends.facet().is_none())
                    .then(|| {
                        let bound = Konst::bound(
                            is_konst,
                            self.ctx.friends.seal_with_arguments(),
                        );
                        quote! { + #bound }
                    });
                let (parameters, where_clause) = self.target.external_header(
                    &[parse_quote! { #rhs_ty }],
                    &[parse_quote! { #rhs_ty: #friend #seal }],
                );
                let conversion = self.ctx.friends.conversion_path();
                RhsSide {
                    parameters,
                    where_clause,
                    ty: quote! { #rhs_ty },
                    raw: quote! { #conversion(__rhs) },
                }
            }
            RhsKind::ShiftAmount | RhsKind::Unary => {
                unreachable!("only binary operators with operands dispatch")
            }
        };
    }

    /// Whether `slot`'s `{Op}Rhs` impl can panic: its `form` can, or it
    /// validates where nothing can fail, but it has no `proven` to skip
    /// validation through. Only `Self` can be built directly, and the impl
    /// is not one of the target.
    pub(crate) fn rhs_panics(
        &self,
        slot: &Slot,
        body: &Body,
        form: &SlotForm,
    ) -> bool {
        let unproven = slot.produce.is_self()
            && matches!(
                self.constructor(body.fails, form.translation),
                Constructor::Direct
            );
        return form.panics || (unproven && self.validation_panics());
    }

    /// `slot`'s `{Op}Rhs` impl, its operator's regular form: the raw
    /// operands, `body`, then the construction `form` asks for and the
    /// slot's `Self` output, or the slot's `produce` callback on the raw
    /// result.
    pub(crate) fn rhs_impl(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        body: &Body,
        form: &SlotForm,
        out: &mut CheckedItems<'_>,
    ) {
        // A default body is selected with its siblings in `facet_slot_group`.
        match self.slot_plan(operator, slot).placement {
            Placement::FacetDefault => return,
            Placement::Inline | Placement::FacetOverride => {}
        }
        let translation = form.translation;
        let is_konst = self.rhs_konst(operator);
        let target = self.target.ty();
        let generics = self.target.external_generics();
        let (_, arguments, _) = generics.split_for_impl();
        let konst = Konst::konst(is_konst);
        let trait_name = self.rhs_trait(operator.op);
        let method = format_ident!("{}", operator.method);
        let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
        let doc = self.slot_proof_doc(operator, slot);
        let output = self.output_of(slot, true, body.fails, translation);
        let output_ty = output.ty();
        let operation = &body.tokens;
        let result = match slot.produce.is_self() {
            true => {
                // The impl is not one of the target, which alone can build
                // `Self` directly: a direct build validates instead.
                let constructor =
                    match self.constructor(body.fails, translation) {
                        Constructor::Panicking(path)
                        | Constructor::Reporting(path)
                        | Constructor::Unvalidated(path)
                        | Constructor::Proven(path) => path,
                        Constructor::Direct => self.ctx.fp_or_panic.clone(),
                    };
                let constructor = self.target.qualify_path(&constructor);
                quote! {
                    let __value = #constructor(__value);
                    return __value;
                }
            }
            false => {
                let produced =
                    output.produce(quote! { __value }, &self.no_result());
                quote! { return #produced; }
            }
        };
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.rhs_panics(slot, body, form), Output::Unmarked);
        let mut emit = |side: RhsSide| {
            let facet = self.facet_dispatch(operator, &side.ty);
            let facet_checked = facet.is_some();
            let checked = (facet_checked || self.has_checked_form(operator))
                .then(|| {
                    return self.rhs_checked_method(
                        operator,
                        slot,
                        &side,
                        facet_checked,
                        out.helpers,
                    );
                });
            let RhsSide {
                parameters,
                where_clause,
                ty: rhs_ty,
                raw: rhs,
            } = side;
            let (signature, lhs) = match &facet {
                Some(rhs_path) => {
                    quote_into! { &mut out.tokens =>
                        #konst impl #parameters #rhs_path for #target
                    };
                    (quote! { (self, __rhs: #rhs_ty) }, quote! { self })
                }
                None => {
                    quote_into! { &mut out.tokens =>
                        #konst impl #parameters #trait_name #arguments
                            for #rhs_ty
                    };
                    (
                        quote! { (__lhs: #target, __rhs: #rhs_ty) },
                        quote! { __lhs },
                    )
                }
            };
            quote_into! { &mut out.tokens =>
                #where_clause {
                    type Output = #output_ty;

                    #doc
                    #[inline(always)]
                    #track_caller
                    fn #method #signature -> Self::Output {
                        let __lhs = #raw_fn(#lhs);
                        let __rhs = #rhs;
                        let __value = #operation;
                        #result
                    }

                    #checked
                }
            };
        };
        // The facet crate's dispatch takes the right-hand type as a parameter:
        // an override over every friend `T` would overlap the facet crate's
        // impl for a type a downstream crate could add, so it names each.
        if self.facet_operators() && matches!(slot.rhs, RhsKind::Friend(_)) {
            let seal = self.ctx.friends.seal_with_arguments();
            for ty in self.rhs_types(slot) {
                let (parameters, where_clause) =
                    self.rhs_operator_header(slot, &ty, is_konst);
                emit(RhsSide {
                    parameters,
                    where_clause,
                    raw: quote! { <#ty as #seal>::conversion(__rhs) },
                    ty,
                });
            }
        }
        else {
            emit(self.rhs_side(slot, is_konst));
        }
    }

    /// The dispatch path of a facet operand, default or overridden.
    fn facet_dispatch(
        &self,
        operator: &OpSpec,
        rhs_ty: &TokenStream,
    ) -> Option<TokenStream> {
        if !self.facet_operators() {
            return None;
        }
        let facet = self.ctx.friends.facet()?;
        let name = operator.trait_name;
        return Some(facet.path(&format!("{name}Rhs"), rhs_ty));
    }

    /// Whether the operators go through the facet crate (ADR 0038): in both
    /// facet modes except on a `saturating` type under `checked`, whose
    /// operators other than a division cannot fail and so return no
    /// `Result`, which the facet crate's level would.
    pub(crate) fn facet_operators(&self) -> bool {
        let cfg = &self.ctx.cfg;
        let saturating_reports = cfg.overlay.arithmetic()
            == Arithmetic::Saturating
            && cfg.wide.panic_at.fallible();
        return self.ctx.friends.facet().is_some() && !saturating_reports;
    }

    /// `slot`'s `{Op}Rhs` method of the operator's checked form: the raw
    /// operands, `operator` checked first, then the result validated into
    /// an `Option` of the operator's value, or handed to the slot's
    /// `produce` callback.
    fn rhs_checked_method(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        side: &RhsSide,
        facet: bool,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        let body = self.compute(OpRef::Checked {
            spec: operator,
            slot,
        });
        let target = self.target.ty();
        let checked = format_ident!("{}", operator.checked.name());
        let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
        let value_ty =
            self.output_of(slot, true, false, Translation::Pass).ty();
        let doc = self
            .proof_doc(self.ctx.cfg.validation.has_validation() && !body.fails);
        let result = self.checked_result(operator, slot, &body, true, helpers);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.storage.write_panics(), Output::Unmarked);
        let RhsSide {
            ty: rhs_ty,
            raw: rhs,
            ..
        } = side;
        let (signature, lhs) = match facet {
            true => (quote! { (self, __rhs: #rhs_ty) }, quote! { self }),
            false => (
                quote! { (__lhs: #target, __rhs: #rhs_ty) },
                quote! { __lhs },
            ),
        };
        return quote! {
            type Value = #value_ty;

            #doc
            #[inline(always)]
            #track_caller
            fn #checked #signature -> ::core::option::Option<Self::Value> {
                let __lhs = #raw_fn(#lhs);
                let __rhs = #rhs;
                #result
            }
        };
    }

    /// An inherent checked form for each right-hand side admitted by the
    /// inline `{Op}Rhs` trait, `const` exactly when the operator is.
    pub(crate) fn rhs_checked_form(
        &self,
        operator: &OpSpec,
        name: &Ident,
        out: &mut TokenStream,
    ) {
        let generics = self.target.external_generics();
        let (_, arguments, _) = generics.split_for_impl();
        let checked = format_ident!("{}", operator.checked.name());
        let rhs = generated("__T");
        let is_konst = self.rhs_konst(operator);
        let konst = Konst::konst(is_konst);
        let trait_name = self.rhs_trait(operator.op);
        let path = quote! { #trait_name #arguments };
        let bound = Konst::bound(is_konst, path.clone());
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        quote_into! { out =>
            #must_use
            #[inline(always)]
            #track_caller
            pub #konst fn #name<#rhs>(
                self,
                __rhs: #rhs,
            ) -> ::core::option::Option<<#rhs as #path>::Value>
            where
                #rhs: #bound,
            {
                return <#rhs as #path>::#checked(self, __rhs);
            }
        };
    }

    /// The right-hand types of `slot`: the target, or every friend holding
    /// its capability, in the friends' order.
    fn rhs_types(
        &self,
        slot: &Slot,
    ) -> Vec<TokenStream> {
        return match &slot.rhs {
            RhsKind::Same => vec![self.target.ty()],
            RhsKind::Friend(capability) => self
                .ctx
                .cfg
                .friends
                .iter()
                .filter(|friend| friend.has(*capability))
                .map(|friend| {
                    let ty = friend.ty_tokens();
                    return self.target.external_type(&parse_quote! { #ty });
                })
                .vec(),
            RhsKind::ShiftAmount | RhsKind::Unary => {
                unreachable!("only binary operators with operands dispatch")
            }
        };
    }

    /// The header of the `core::ops` impls for the target with the
    /// right-hand type `rhs_ty` of `slot`. A friend's `{Op}Rhs` impl is
    /// `const` where its seal impl is, so under `is_konst` a friend's impls
    /// are `[const]` on the seal, as that impl is. A bound on the `{Op}Rhs`
    /// trait itself would shadow the `Output` of its impl.
    fn rhs_operator_header(
        &self,
        slot: &Slot,
        rhs_ty: &TokenStream,
        is_konst: bool,
    ) -> (TokenStream, TokenStream) {
        let bounds: Vec<syn::WherePredicate> = match (&slot.rhs, is_konst) {
            (RhsKind::Friend(_), true) => {
                let seal = Konst::bound(
                    is_konst,
                    self.ctx.friends.seal_with_arguments(),
                );
                vec![parse_quote! { #rhs_ty: #seal }]
            }
            _ => Vec::new(),
        };
        return self.target.external_header(&[], &bounds);
    }

    fn eligibility(
        &self,
        kind: OpKind,
    ) -> Ident {
        return self.ctx.names.get(match kind {
            OpKind::Arith => IntegralName::MathRhs,
            OpKind::Bitwise => IntegralName::BitRhs,
            _ => unreachable!("only operand operators have an eligibility set"),
        });
    }

    /// Only the expansion names these traits. Cover the marker parameters
    /// with the complete type, so `Other<D>` is not a potential operand
    /// just because a downstream crate owns `D` (ADR 0020).
    fn facet_operand_sets(&self) -> TokenStream {
        let mut out = TokenStream::new();
        let protocol = self.ctx.friends.facet().expect("facet operator");
        let aspects = protocol.facet.item("Aspects");
        let target = self.target.ty();
        let (parameters, clause) = self.target.external_header(&[], &[]);
        for (kind, name) in crate::zmachinery::facet::rows::SLOT_GROUPS {
            // `settle_slots` gives all enabled rows of a kind the same
            // operands. Disabled rows still need a selection in the group.
            let rows = OPS.iter().filter(|row| {
                row.kind == kind && !self.ctx.cfg.slots.of(row.op).is_empty()
            });
            let Some(first) = rows.clone().next()
            else {
                continue;
            };
            let marker = self.eligibility(kind);
            // A bound on `__W` in a where clause is not implied by the
            // marker. Supertraits on the operand are, including `[const]`.
            let konst = Konst::konst(self.rhs_konst(first));
            let bounds = rows.map(|row| {
                let path = protocol.path(&row.apply_trait(), &quote! { __W });
                let bonst = Konst::bonst(self.rhs_konst(row));
                return quote! { #bonst #path };
            });
            quote_into! { &mut out =>
                #konst trait #marker<__W: #aspects>: #(#bounds)+* {}
            };
            for slot in self.ctx.cfg.slots.of(first.op) {
                for ty in self.rhs_types(slot) {
                    quote_into! { &mut out =>
                        #konst impl #parameters #marker<#target> for #ty #clause {}
                    };
                }
                self.facet_slot_group(kind, name, slot, &mut out);
            }
        }
        return out;
    }

    /// One selector impl per kind and operand group. No impl is needed
    /// when every row is disabled or supplies its own concrete body.
    fn facet_slot_group(
        &self,
        kind: OpKind,
        name: &str,
        group: &Slot,
        out: &mut TokenStream,
    ) {
        let protocol = self.ctx.friends.facet().expect("facet operator");
        let mut choices = TokenStream::new();
        let mut enabled = false;
        let mut is_konst = false;
        for row in OPS.iter().filter(|it| it.kind == kind) {
            let slot = self
                .ctx
                .cfg
                .slots
                .of(row.op)
                .iter()
                .find(|it| it.rhs == group.rhs);
            let choice = match slot.map(|it| self.slot_plan(row, it).placement)
            {
                None => "Disabled",
                Some(Placement::FacetDefault) => {
                    enabled = true;
                    is_konst |= self.rhs_konst(row);
                    "DefaultBody"
                }
                Some(Placement::FacetOverride | Placement::Inline) => {
                    "Override"
                }
            };
            let choice = protocol.facet.item(choice);
            let name = format_ident!("{}", row.trait_name);
            quote_into! { &mut choices => type #name = #choice; };
        }
        if !enabled {
            return;
        }
        let RhsSide {
            parameters,
            where_clause,
            ty,
            ..
        } = self.rhs_side(group, is_konst);
        let path = protocol.path(name, &ty);
        let target = self.target.ty();
        let konst = Konst::konst(is_konst);
        quote_into! { out =>
            #konst impl #parameters #path for #target #where_clause {
                #choices
            }
        };
    }

    /// The same forwarding methods for concrete inline operands and for
    /// the facet crate's eligible operands. Keep all assignments after values.
    pub(crate) fn rhs_forwards(
        &self,
        operator: &OpSpec,
        inline: Option<&Slot>,
        forms: RhsForms,
        out: &mut TokenStream,
    ) {
        let target = self.target.ty();
        let method = format_ident!("{}", operator.method);
        let operation = format_ident!("{}", operator.trait_name);
        let is_konst = self.rhs_konst(operator);
        let konst = Konst::konst(is_konst);
        let output = &forms.output;
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(forms.panics, Output::Unmarked);
        let mut assignments = TokenStream::new();
        let mut emit = |rhs: TokenStream,
                        (parameters, clause): (TokenStream, TokenStream),
                        dispatch: TokenStream| {
            quote_into! { out =>
                #konst impl #parameters ::core::ops::#operation<#rhs>
                    for #target #clause {
                    type Output = #output;

                    #[inline(always)]
                    #track_caller
                    fn #method(
                        self,
                        __rhs: #rhs,
                    ) -> Self::Output {
                        return #dispatch(self, __rhs);
                    }
                }
            };
            if let Some(panics) = forms.assign {
                let assign_trait =
                    format_ident!("{}Assign", operator.trait_name);
                let assign_method = format_ident!("{}_assign", operator.method);
                let doc = &forms.doc;
                let symbol = operator.token();
                let FnAttrs { track_caller, .. } =
                    FnAttrs::of(panics, Output::Unmarked);
                quote_into! { &mut assignments =>
                    #konst impl #parameters ::core::ops::#assign_trait<#rhs>
                        for #target #clause {
                        #doc
                        #[inline(always)]
                        #track_caller
                        fn #assign_method(
                            &mut self,
                            __rhs: #rhs,
                        ) {
                            *self = *self #symbol __rhs;
                        }
                    }
                };
            }
        };
        if let Some(slot) = inline {
            let generics = self.target.external_generics();
            let (_, arguments, _) = generics.split_for_impl();
            let name = self.rhs_trait(operator.op);
            for ty in self.rhs_types(slot) {
                let header = self.rhs_operator_header(slot, &ty, is_konst);
                let dispatch = quote! { <#ty as #name #arguments>::#method };
                emit(ty, header, dispatch);
            }
        }
        else {
            let rhs = &self.ctx.rhs_ty;
            let marker = self.eligibility(operator.kind);
            let bonst = Konst::bonst(is_konst);
            let header = self.target.impl_header(
                &[parse_quote! { #rhs: #bonst #marker<Self> }],
                &[],
            );
            let apply = operator.apply_method();
            emit(quote! { #rhs }, header, quote! { #rhs::#apply });
        }
        out.extend(assignments);
    }

    /// The protocol and the inherent reporting helper its bodies call, if any.
    pub(crate) fn ekran_friendship(
        &self,
        visibility: &Visibility,
    ) -> (TokenStream, TokenStream) {
        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let capabilities = self.protocol_capabilities();
        let facet = self.ctx.friends.facet().cloned();
        // Under the facet crate's operators the type's own seal is the
        // same-type right-hand side's conversion.
        let same_slot = facet.is_some()
            && self.facet_operators()
            && OPS.iter().any(|operator| {
                return self.ctx.cfg.slots.of(operator.op).iter().any(|slot| {
                    return matches!(slot.rhs, RhsKind::Same);
                });
            });
        let mut own_seal = self.own_friendship() || same_slot;
        let mut grants = TokenStream::new();
        let friends = self
            .ctx
            .cfg
            .friends
            .iter()
            .filter_map(|friend| {
                if let Some(facet) = &facet
                    && self.facet_grant(
                        facet,
                        friend,
                        &mut own_seal,
                        &mut grants,
                    )
                {
                    return None;
                }
                return self.protocol_friend(friend);
            })
            .vec();
        let target_conversion =
            own_seal.then(|| quote! { return #raw_fn(self); });
        let emit_seal = !capabilities.is_empty() || target_conversion.is_some();

        let protocol = emit_protocol(Protocol {
            target: self.ctx.ty.clone(),
            generics: self.target.external_generics(),
            relation: parse_quote! { #el },
            seal: self.ctx.friends.seal().clone(),
            conversion: self.ctx.friends.conversion().clone(),
            capabilities,
            friends,
            emit_seal,
            target_conversion,
            construction: Some(self.protocol_construction()),
            konst: self.ctx.cfg.konst_for(&[Konsts::Friendship]),
            facet,
        });

        let rhs_traits = if self.facet_operators() {
            self.facet_operand_sets()
        }
        else {
            self.make_rhs_traits(visibility)
        };

        let helper = self.make_try_make_friend(protocol.try_make_friend);
        let protocol = protocol.tokens;
        return (quote! { #protocol #grants #rhs_traits }, helper);
    }

    /// One grant replaces a built-in source's seal and default capability
    /// impls. A custom source keeps its entire protocol together: in
    /// particular, no runtime cast can bypass a callback or a fit test.
    fn facet_grant(
        &self,
        protocol: &FacetProtocol,
        friend: &Friend,
        own_seal: &mut bool,
        out: &mut TokenStream,
    ) -> bool {
        if friend.has(Capability::Within) || friend.has(Capability::Rescale) {
            return false;
        }
        let mut cfg = None;
        let source = if self.target.is_target(friend.ty.path()) {
            if !*own_seal {
                return true;
            }
            *own_seal = false;
            quote! { Self }
        }
        else {
            let Some(source) = friend.source_primitive()
            else {
                return false;
            };
            if friend.capabilities.is_empty() {
                return true;
            }
            if friend.conv.is_some() {
                return false;
            }
            cfg = self.conditional_make.get(&source);
            if cfg.is_some() {
                // Only `Make` has this width restriction.
                if friend.capabilities.len() != 1 {
                    return false;
                }
            }
            else if !Width::ALL
                .into_iter()
                .all(|width| source.can_safe_cast_to(self.el, width))
            {
                return false;
            }
            quote! { #source }
        };
        let token = &protocol.token;
        let grant = protocol.facet.item("Grant");
        let rights = protocol.facet.item("Rights");
        let slots = Grant::ALL.map(|slot| match slot {
            Grant::TryMake => friend.has(Capability::Make),
            Grant::Direct(Capability::Make) => {
                friend.has(Capability::Make) && self.fixed_form().is_some()
            }
            Grant::Direct(it) => friend.has(it),
        });
        quote_into! { out => #cfg };
        self.append_trait(
            false,
            quote! { #grant<(#token, #source)> },
            quote! { type Rights = #rights<#(#slots),*>; },
            out,
        );
        return true;
    }

    /// The capability traits the protocol declares, in declaration order:
    /// each one something uses (`protocol_trait_used`).
    fn protocol_capabilities(&self) -> Vec<ProtocolCapability> {
        return PROTOCOL_TRAITS
            .iter()
            .filter(|&&capability| {
                return self.protocol_trait_used(capability);
            })
            .filter_map(|&capability| {
                let name = self.emitted_trait(capability)?;
                return Some(ProtocolCapability { capability, name });
            })
            .vec();
    }

    /// Whether the type is its own friend with a protocol trait, and so
    /// implements its own seal.
    fn own_friendship(&self) -> bool {
        return self
            .ctx
            .cfg
            .friends
            .iter()
            .filter(|it| self.target.is_target(it.ty.path()))
            .any(|it| {
                return !self.emitted_capabilities(it).is_empty();
            });
    }

    /// Whether something uses `capability`'s protocol trait: a friend
    /// holding it, or `of` and `try_of` (`Make`).
    fn protocol_trait_used(
        &self,
        capability: Capability,
    ) -> bool {
        let cfg = &self.ctx.cfg;
        return any_friend_has(&cfg.friends, capability)
            || (capability == Capability::Make && !cfg.without_of);
    }

    /// The protocol trait of `capability`. `Within` changes how `Make`
    /// constructs; it has a trait of its own only where `Make` reports
    /// failure, keeping the `make` that cannot fail for the `of` its
    /// friends keep.
    fn emitted_trait(
        &self,
        capability: Capability,
    ) -> Option<Ident> {
        if capability == Capability::Within && self.fixed_form().is_some() {
            return None;
        }
        return Some(self.ctx.friends.of(capability).clone());
    }

    /// The capabilities of `friend` that get a protocol impl, with their
    /// traits, in the order of the capabilities' names.
    fn emitted_capabilities(
        &self,
        friend: &Friend,
    ) -> Vec<(Ident, Capability)> {
        return friend
            .capabilities
            .iter()
            .filter_map(|written| {
                let capability = Capability::of(written)
                    .expect("integral friend capabilities are validated");
                let name = self.emitted_trait(capability)?;
                return Some((name, capability));
            })
            .vec();
    }

    /// What the protocol emits for `friend`: its conversion and its
    /// constructors. `None`: it has no capability with a trait.
    fn protocol_friend(
        &self,
        friend: &Friend,
    ) -> Option<ProtocolFriend> {
        let capabilities = self.emitted_capabilities(friend);
        if capabilities.is_empty() {
            return None;
        }

        let make_cfg = friend
            .source_primitive()
            .and_then(|source| self.conditional_make.get(&source));
        let seal_cfg = if capabilities.len() == 1 {
            make_cfg.cloned().unwrap_or_default()
        }
        else {
            TokenStream::new()
        };
        let mut capability_cfgs = BTreeMap::new();
        if let Some(cfg) = make_cfg {
            capability_cfgs.insert(Capability::Make, cfg.clone());
        }

        let rescale = friend
            .has(Capability::Rescale)
            .then(|| self.rescale_make(friend));
        let rescale_only = capabilities
            .iter()
            .all(|(_, it)| *it == Capability::Rescale);
        let conversion = if self.target.is_target(friend.ty.path()) {
            None
        }
        else if let Some(rescale) = rescale.as_ref().filter(|_| rescale_only)
        {
            // The seal of a friend that only rescales converts as `make`
            // does: no other conversion is declared.
            let raw = &rescale.raw;
            Some(quote! { return #raw; })
        }
        else {
            Some(self.friend_conversion(friend))
        };
        let implied = self.implies(friend).then(|| {
            let items = &self.ctx.items;
            let within = self.ctx.names.get(IntegralName::WithinFn);
            return Implied {
                holds: self.implied_const(friend),
                constructor: quote! { #items::#within },
            };
        });

        let friend_ty = friend.ty_tokens();
        let (doc, make_with, try_make_with) = self.friend_constructors(friend);
        return Some(ProtocolFriend {
            ty: syn::parse2(
                self.target.external_type(&parse_quote! { #friend_ty }),
            )
            .expect("friend types remain valid after target lowering"),
            capabilities,
            conversion,
            conversion_panics: self.conversion_panics(friend)
                || (rescale_only && self.reads_published(friend)),
            seal_cfg,
            capability_cfgs,
            doc,
            make_with,
            try_make_with,
            make_panics: self.make_panics(friend),
            try_make_panics: self.try_make_panics(friend),
            rescale,
            narrow: self.friend_narrow(friend),
            implied,
        });
    }

    /// The `make` doc and the constructors `make` and `try_make` call in
    /// place of `or_panic` and the target's reporting one: a `Within`
    /// friend's `make` calls `within`, which its `try_make` wraps in `Ok`
    /// where `make` exists beside it.
    fn friend_constructors(
        &self,
        friend: &Friend,
    ) -> (Option<TokenStream>, Option<TokenStream>, TryMakeWith) {
        if !friend.has(Capability::Within) {
            return (None, None, TryMakeWith::Target);
        }
        let items = &self.ctx.items;
        let within = self.ctx.names.get(IntegralName::WithinFn);
        let try_make_with = match self.fixed_form() {
            Some(_) => TryMakeWith::Make,
            None => TryMakeWith::Target,
        };
        return (
            Some(Self::within_doc()),
            Some(quote! { #items::#within }),
            try_make_with,
        );
    }

    /// Whether `friend`'s `make` can panic: in its conversion
    /// (`conversion_panics`), else by the constructor it calls.
    /// `or_err`, where construction reports failure, can panic only in the
    /// storage's write test, and the constructor of a `Within` friend only
    /// writes the storage; every other friend goes through `or_panic`,
    /// after its range test where it has one (`friend_narrow`).
    fn make_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        if self.conversion_panics(friend) {
            return true;
        }
        if friend.has(Capability::Within) {
            return self.storage.write_panics();
        }
        if self.implies(friend) && self.storage.write_panics() {
            return true;
        }
        return match self.fixed_form() {
            None => self.rejecting_write_panics(),
            Some(_) => {
                self.validation_panics() || self.narrow_source(friend).is_some()
            }
        };
    }

    /// Whether `friend`'s `Make::try_make` can panic: as `make` where it
    /// reports failure instead; beside `make`, only in the storage's write
    /// test (`try_make_friend` rejects what the storage refuses, a `Within`
    /// friend's builds through `within`).
    fn try_make_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        if self.fixed_form().is_none() || friend.has(Capability::Within) {
            return self.make_panics(friend);
        }
        if self.conversion_panics(friend) {
            return true;
        }
        if self.implies(friend) && self.storage.write_panics() {
            return true;
        }
        return self.rejecting_write_panics();
    }

    /// Whether `of` over the friends holding `capability` can panic: some
    /// such friend's `make` can.
    pub(crate) fn of_panics(
        &self,
        capability: Capability,
    ) -> bool {
        return self.ctx.cfg.friends.iter().any(|it| {
            return it.has(capability) && self.make_panics(it);
        });
    }

    /// Whether `try_of` can panic: some `Make` friend's `try_make` can.
    pub(crate) fn try_of_panics(&self) -> bool {
        return self.ctx.cfg.friends.iter().any(|it| {
            return it.has(Capability::Make) && self.try_make_panics(it);
        });
    }

    /// The target's constructors the `Make` and `Within` impls call:
    /// `or_panic` for `make`, and for `try_make` `try_make_friend` beside it or,
    /// where an invalid value may not panic, `or_err` instead of it.
    fn protocol_construction(&self) -> Construction {
        let or_panic = self.ctx.fp_or_panic.to_token_stream();
        let items = &self.ctx.items;
        let constructor = |name: Ident| quote! { #items::#name };
        let reporting = match self.fixed_form() {
            None => Reporting::Instead(constructor(
                self.ctx.names.get(IntegralName::OrErr),
            )),
            Some(_) => Reporting::Beside(constructor(
                self.ctx.names.get(IntegralName::TryMakeFriendFn),
            )),
        };
        let error = self.ctx.error.as_ref().map(|it| quote! { #it });
        // The provided `make` and `try_make` (`Construction`): as those of
        // a friend without a constructor or a range test of its own.
        let make_panics = match self.fixed_form() {
            None => self.rejecting_write_panics(),
            Some(_) => self.validation_panics(),
        };
        return Construction {
            or_panic,
            reporting,
            error,
            make_panics,
            try_make_panics: self.rejecting_write_panics(),
        };
    }

    /// The type's facet aspects and what they need (ADR 0038):
    /// `Aspects`, `Reported` under `checked`, `Saturation` for saturating
    /// arithmetic, the `produce` callback's `Producer`, and the type's
    /// single `TypekinMath` selection.
    pub(crate) fn make_facet_operators(
        &self,
        protocol: &FacetProtocol,
        operations: MathOps,
    ) -> TokenStream {
        let facet = &protocol.facet;
        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Facet]);
        let arithmetic = match self.el {
            Num::Float(_) => None,
            Num::Int(_) => Some(self.ctx.cfg.overlay.arithmetic()),
        };
        let arith = facet.item(FacetArith::of(arithmetic).name);
        let reports = self.ctx.cfg.wide.panic_at.fallible();
        let level = match reports {
            true => facet.item("Reports"),
            false => facet.item("Panics"),
        };
        let (produce, producer) = self.facet_produce(facet, is_konst);
        let aspects = self.impl_trait(
            is_konst,
            facet.item("Aspects"),
            quote! {
                type Arith = #arith;
                type Level = #level;
                type Produce = #produce;
            },
        );
        let reported = reports.then(|| self.facet_reported(facet, is_konst));
        let saturation =
            (arithmetic == Some(Arithmetic::Saturating)).then(|| {
                return self.impl_trait(
                    false,
                    facet.item("Saturation"),
                    self.saturation_consts(),
                );
            });
        let math = (operations != MathOps::default()).then(|| {
            let selection = match MathOps::ALIASES
                .iter()
                .find(|(_, ops)| *ops == operations)
            {
                Some((name, _)) => facet.item(name),
                None => {
                    let ops = facet.item("MathOps");
                    let flags = operations.flags();
                    quote! { #ops<#(#flags),*> }
                }
            };
            return self.impl_trait(
                false,
                protocol.tokened("TypekinMath"),
                quote! { type Operations = #selection; },
            );
        });
        return quote! {
            #producer
            #aspects
            #reported
            #saturation
            #math
        };
    }

    /// The facet crate's `Produce` of the root's `produce`: `Validated`,
    /// `RawResult`, or the declared `Producer`, whose impl calls the
    /// callback on the raw result.
    fn facet_produce(
        &self,
        facet: &Facet,
        is_konst: bool,
    ) -> (TokenStream, TokenStream) {
        let slot = OPS
            .iter()
            .flat_map(|operator| self.ctx.cfg.slots.of(operator.op))
            .next()
            .expect("the facet crate's operators have a slot");
        return match &slot.produce {
            Produce::Type(_) => (facet.item("Validated"), TokenStream::new()),
            Produce::Raw { .. } => {
                (facet.item("RawResult"), TokenStream::new())
            }
            Produce::Callback { .. } => {
                let name = self.ctx.names.get(IntegralName::Producer);
                let output =
                    self.output_of(slot, true, false, Translation::Unwrap);
                let ty = output.ty();
                let produced =
                    output.produce(quote! { __raw }, &self.no_result());
                let el = &self.el;
                let target = &self.ctx.ty;
                let produce = facet.item("Produce");
                let (parameters, where_clause) =
                    self.target.external_header(&[], &[]);
                let konst = Konst::konst(is_konst);
                let producer = quote! {
                    pub struct #name;

                    #konst impl #parameters #produce<#target> for #name
                    #where_clause {
                        type Out = #ty;

                        #[inline(always)]
                        fn produce(
                            __raw: #el,
                        ) -> ::core::result::Result<#ty, #el> {
                            return ::core::result::Result::Ok(#produced);
                        }
                    }
                };
                (quote! { #name }, producer)
            }
        };
    }

    /// The facet crate's `Reported`: the error a failing operator returns
    /// under `checked`, as `or_err` builds it.
    fn facet_reported(
        &self,
        facet: &Facet,
        is_konst: bool,
    ) -> TokenStream {
        let el = &self.el;
        let failure = self
            .ctx
            .failure
            .as_ref()
            .expect("a reporting type passes failures on");
        let none = self.no_result();
        let body = match (
            self.ctx.cfg.validation.has_validation(),
            &self.ctx.error,
        ) {
            (true, Some(error)) => quote! {
                return match __raw {
                    ::core::option::Option::Some(__it @ _) => #error::Invalid(__it),
                    ::core::option::Option::None => #none,
                };
            },
            (true, None) => quote! { return __raw; },
            // Without validation every raw result is the type: only a
            // missing one fails.
            (false, _) => quote! {
                let _ = __raw;
                return #none;
            },
        };
        return self.impl_trait(
            is_konst,
            facet.item("Reported"),
            quote! {
                type OpError = #failure;

                #[inline(always)]
                fn op_error(__raw: ::core::option::Option<#el>) -> #failure {
                    #body
                }
            },
        );
    }
}
