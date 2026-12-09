use std::collections::BTreeMap;

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use syn::{
    Path,
    Visibility,
    parse_quote,
};

use crate::integral::cfg::{
    Cfg,
    IntegralFlag,
    IntegralFlags,
    IntegralName,
    Translation,
};
use crate::integral::compute::{
    Body,
    OpRef,
};
use crate::integral::impls::SlotForm;
use crate::integral::maker::Maker;
use crate::integral::profile::{
    RhsKind,
    Slot,
};
use crate::zmachinery::zz_flags::Flag as _;
use crate::zmachinery::zz_friend::{
    Capability,
    Construction,
    Friend,
    Protocol,
    ProtocolCapability,
    ProtocolFriend,
    Reporting,
    TryMakeWith,
    any_friend_has,
    emit_protocol,
    primitive,
    upsert_friend,
};
use crate::zmachinery::zz_lib::{
    FnAttrs,
    Konst,
    Named as _,
    Output,
};
use crate::zmachinery::zz_runner::{
    Merged,
    MkErr,
    ToCollection,
};
use crate::zmachinery::zz_values::{
    Num,
    OPS,
    Op,
    OpSpec,
    Width,
    pointer_width_cfg,
};

/// Integral friend capabilities are validated: each has a protocol trait.
const TRAITS: &str = "integral friend capabilities are validated";

/// The friend protocol's capability traits that integral declares, each
/// with the `friendzone_friend_*` flag that declares it, in declaration
/// order. `Within`'s trait follows `Make`'s flag.
const PROTOCOL_TRAITS: &[(IntegralFlag, Capability)] = &[
    (IntegralFlag::FriendzoneFriendMake, Capability::Make),
    (IntegralFlag::FriendzoneFriendMathOps, Capability::Math),
    (IntegralFlag::FriendzoneFriendMathBit, Capability::Bit),
    (IntegralFlag::FriendzoneFriendRel, Capability::Rel),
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
    applies: fn(&IntegralFlags, Builtin) -> bool,
}

/// Generic Self operations share the RHS protocol: separate Self impls would
/// overlap when downstream parameters satisfy it.
const BUILTIN_RULES: &[BuiltinRule] = &[
    BuiltinRule {
        capability: Capability::Make,
        applies: |flags, it| {
            return !it.is_validated && flags.has(IntegralFlag::SelfFriendMake);
        },
    },
    BuiltinRule {
        capability: Capability::Math,
        applies: |flags, it| {
            return !it.is_target && flags.has(IntegralFlag::SelfFriendMathOps);
        },
    },
    BuiltinRule {
        capability: Capability::Rel,
        applies: |flags, it| {
            return match it.is_target {
                true => !it.structural_eq,
                false => flags.has(IntegralFlag::SelfFriendRel),
            };
        },
    },
    BuiltinRule {
        capability: Capability::Bit,
        applies: |flags, it| {
            return !it.is_target && flags.has(IntegralFlag::SelfFriendMathBit);
        },
    },
    BuiltinRule {
        capability: Capability::Math,
        applies: |flags, it| {
            return it.is_generic
                && it.is_target
                && flags.has(IntegralFlag::SelfMath);
        },
    },
    BuiltinRule {
        capability: Capability::Bit,
        applies: |flags, it| {
            return it.is_generic
                && it.is_target
                && flags.has(IntegralFlag::SelfBit);
        },
    },
];

impl Maker {
    fn friend_conversion_expression(
        &self,
        ty: &Path,
        conversion: Option<&Path>,
        value: TokenStream,
    ) -> TokenStream {
        if self.target.is_target(ty) {
            let path = &self.ctx.raw_fn;
            let raw_fn = self.target.qualify_path(path);
            return quote! { #raw_fn(#value) };
        }

        let relation = &self.el;
        if let Some(primitive) = primitive(ty)
            && (matches!(primitive, Num::Int(_))
                || matches!(self.num, Num::Float(_)))
        {
            return quote! { #value as #relation };
        }

        if conversion.is_some_and(|conversion| conversion.is_ident("self")) {
            return quote! {
                {
                    let relation: #relation = #value;
                    relation
                }
            };
        }

        return match conversion {
            Some(conversion) => {
                let conversion = self.target.qualify_path(conversion);
                quote! { #conversion(#value) }
            }
            None => quote! {
                {
                    let relation: #relation = #value.into();
                    relation
                }
            },
        };
    }

    pub(crate) fn make_empty_friend_checks(&self) -> TokenStream {
        let friends = self.empty_friends();
        if friends.is_empty() {
            return TokenStream::new();
        }

        let has_const_check = friends.iter().any(|(_, konst)| *konst);
        let callback_name = self.target.fresh_ident("__typekin_callback");
        let checks = friends
            .iter()
            .map(|(friend, konst)| {
                return self.empty_friend_check(friend, *konst, &callback_name);
            })
            .merged();

        if !self.target.has_generics() {
            return checks;
        }

        let check_name = self.empty_friend_check_name(&friends);
        let generics = self.target.external_generics();
        let (parameters, _, where_clause) = generics.split_for_impl();
        let konst = Konst::konst(has_const_check);

        return quote! {
            #konst fn #check_name #parameters() #where_clause {
                #checks
            }
        };
    }

    /// Friends declared with a conversion but no capability, each with
    /// whether its check must be const-callable.
    fn empty_friends(&self) -> Vec<(&Friend, bool)> {
        let cfg = &self.ctx.cfg;
        let mut friends = cfg
            .friends
            .iter()
            .filter(|friend| friend.is_check_only())
            .map(|friend| (friend, cfg.konst_friendship()))
            .collect::<Vec<_>>();

        for facet in &cfg.facets {
            let mut facet_friends = facet
                .friends
                .iter()
                .filter(|friend| friend.is_check_only())
                .peekable();
            if facet_friends.peek().is_none() {
                continue;
            }

            let flags = Cfg::resolved_facet_flags(&cfg.flags, facet);
            let konst =
                OPS.iter().filter(|it| it.kind.has_operand()).any(|it| {
                    return flags.has(IntegralFlag::of_op(it.op).math)
                        && cfg.konst_for(&it.konsts());
                });
            friends.extend(facet_friends.map(|friend| (friend, konst)));
        }

        return friends;
    }

    fn empty_friend_check(
        &self,
        friend: &Friend,
        konst: bool,
        callback_name: &Ident,
    ) -> TokenStream {
        let relation = &self.el;
        let conversion = self.target.qualify_path(
            friend.conv.as_ref().expect("explicit callback missing"),
        );
        let source = friend.ty.path();
        let source = self.target.external_type(&parse_quote! { #source });
        if !konst {
            return quote! {
                let _: fn(#source) -> #relation = #conversion;
            };
        }

        // A const FnOnce bound checks const-callability without calling it.
        return quote! {
            {
                let #callback_name = #conversion;
                {
                    const fn __typekin_assert_const_fn<I, O, F>(_: F)
                    where
                        F: [const] ::core::ops::FnOnce(I) -> O
                            + ::core::marker::Copy,
                    {}
                    __typekin_assert_const_fn::<#source, #relation, _>(
                        #callback_name,
                    );
                }
            }
        };
    }

    /// A fresh name that no friend's conversion path starts with.
    fn empty_friend_check_name(
        &self,
        friends: &[(&Friend, bool)],
    ) -> Ident {
        let mut name = "__typekin_check_empty_friends".to_owned();
        loop {
            let candidate = self.target.fresh_ident(&name);
            let conflicts = friends.iter().any(|(friend, _)| {
                friend
                    .conv
                    .as_ref()
                    .and_then(|path| path.segments.first())
                    .is_some_and(|segment| segment.ident == candidate)
            });
            if !conflicts {
                return candidate;
            }
            name.push('_');
        }
    }

    pub(crate) fn fix_friendship(&mut self) -> syn::Result<()> {
        let target: Path = syn::parse2(self.target.ty())
            .expect("integral targets does not emit valid type paths");

        if matches!(self.num, Num::Float(_)) {
            self.reject_lossy_float_relations()?;
        }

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
        for (f_def, conv, is_validated) in [
            (target_friend, Some(parse_quote! { Self::raw }), false),
            (
                Friend::from(&self.el),
                Some(parse_quote! { self }),
                self.ctx.cfg.validation.has_validation(),
            ),
        ] {
            let builtin = Builtin {
                is_target: self.target.is_target(f_def.ty.path()),
                is_generic,
                is_validated,
                structural_eq,
            };
            let flags = self.ctx.cfg.flags;
            upsert_friend(&mut self.ctx.cfg.friends, f_def, |it| {
                if it.conv.is_none() {
                    it.conv = conv;
                }

                for rule in BUILTIN_RULES {
                    if (rule.applies)(&flags, builtin) {
                        it.capabilities.insert(rule.capability.ident());
                    }
                }
                // A declared `_(Self) -> Rel` says what the derive does;
                // its impls would overlap to derive.
                if builtin.is_target && builtin.structural_eq {
                    it.capabilities.retain(|capability| {
                        return Capability::of(capability)
                            != Some(Capability::Rel);
                    });
                }
            });
        }

        self.add_safe_cast_make_friends();
        self.reject_broken_protocol()?;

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
        if self.ctx.cfg.validation.has_validation()
            || !self.ctx.cfg.flags.has(IntegralFlag::SelfFriendMake)
        {
            return;
        }

        for source in Num::items() {
            if source == self.num {
                continue;
            }
            let Some(cfg) = pointer_width_cfg(|width| {
                source.can_safe_cast_to(self.num, width)
            })
            else {
                continue;
            };
            let ty = format_ident!("{}", source.name());
            let mut newly_added = false;
            upsert_friend(
                &mut self.ctx.cfg.friends,
                Friend::from(&ty),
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

    /// `as` may round a primitive into a float. That is the documented
    /// meaning of a `Make` friend; comparisons and arithmetic must not
    /// silently round, so `Rel` and `Math` need an exact source.
    fn reject_lossy_float_relations(&self) -> syn::Result<()> {
        for friend in &self.ctx.cfg.friends {
            let Some(ident) = friend.ty.path().get_ident()
            else {
                continue;
            };
            let Some(source) = Num::of(ident.to_string())
            else {
                continue;
            };
            let exact = Width::ALL
                .into_iter()
                .all(|width| source.can_safe_cast_to(self.num, width));
            let relation = friend.capabilities.iter().find(|it| {
                return matches!(
                    Capability::of(it),
                    Some(Capability::Math | Capability::Rel)
                );
            });
            if let Some(capability) = relation
                && !exact
            {
                return capability.fail(format!(
                    "{} -> {} is lossy; float Rel and Math friends must \
                    convert exactly",
                    source.name(),
                    self.num.name(),
                ));
            }
        }
        return Ok(());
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
        return OPS
            .iter()
            .filter(|operator| {
                return operator.kind.has_operand()
                    && !slots.of(operator.op).is_empty();
            })
            .map(|operator| self.rhs_trait_decl(operator, visibility))
            .merged();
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
    ) -> TokenStream {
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
                    lhs: #target,
                    rhs: Self,
                ) -> ::core::option::Option<Self::Value>;
            };
        });

        return quote! {
            #[doc(hidden)]
            #[allow(private_interfaces)]
            #visibility #konst trait #trait_name #parameters #where_clause {
                type Output;

                fn #method(
                    lhs: #target,
                    rhs: Self,
                ) -> Self::Output;

                #checked
            }
        };
    }

    /// How the impls of `slot` take its right-hand side: their generics
    /// (the target's, outside an impl of it, and a friend's `T`), the
    /// right-hand type, and its raw operand. A friend's bounds are its
    /// capability and the seal, `[const]` under `is_konst`.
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
            raw: quote! { #raw_fn(rhs) },
        };
        return match &slot.rhs {
            RhsKind::Same | RhsKind::Facet { ty: None, .. } => same,
            RhsKind::Facet {
                ty: Some(ty),
                conversion,
            } => RhsSide {
                ty: self.target.external_type(&parse_quote! { #ty }),
                raw: self.friend_conversion_expression(
                    ty,
                    conversion.as_ref(),
                    quote! { rhs },
                ),
                ..same
            },
            RhsKind::Friend(capability) => {
                let rhs_ty = &self.ctx.rhs_ty;
                let friend = self.ctx.friends.bound(*capability);
                let seal = Konst::bound(
                    is_konst,
                    self.ctx.friends.seal_with_arguments(),
                );
                let (parameters, where_clause) = self.target.external_header(
                    &[parse_quote! { #rhs_ty }],
                    &[parse_quote! { #rhs_ty: #friend + #seal }],
                );
                let conversion = self.ctx.friends.conversion_path();
                RhsSide {
                    parameters,
                    where_clause,
                    ty: quote! { #rhs_ty },
                    raw: quote! { #conversion(rhs) },
                }
            }
            RhsKind::Amount | RhsKind::Unary => {
                unreachable!("only binary operators with operands dispatch")
            }
        };
    }

    /// Whether `slot`'s `{Op}Rhs` impl can panic: its `form` can, or it
    /// validates where nothing can fail, but it has no `_proven` to skip
    /// validation through. Only `Self` can be built directly, and the impl
    /// is not one of the target.
    pub(crate) fn rhs_panics(
        &self,
        slot: &Slot,
        body: &Body,
        form: &SlotForm,
    ) -> bool {
        let unproven = slot.produce.is_self()
            && self.constructor(body.fails, form.translation).is_none();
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
    ) -> TokenStream {
        let translation = form.translation;
        let is_konst = self.rhs_konst(operator);
        let side = self.rhs_side(slot, is_konst);
        let target = self.target.ty();
        let generics = self.target.external_generics();
        let (_, arguments, _) = generics.split_for_impl();
        let trait_name = self.rhs_trait(operator.op);
        let method = format_ident!("{}", operator.method);
        let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
        let doc = self.slot_proof_doc(operator, slot);
        let output = self.output_of(slot, true, body.fails, translation);
        let output_ty = output.ty();
        let operation = &body.tokens;
        let konst = Konst::konst(is_konst);
        let result = match slot.produce.is_self() {
            true => {
                let constructor = self
                    .constructor(body.fails, translation)
                    .unwrap_or_else(|| self.ctx.fp_or_panic.clone());
                let constructor = self.target.qualify_path(&constructor);
                quote! {
                    let value = #constructor(value);
                    return value;
                }
            }
            false => {
                let produced =
                    output.produce(quote! { value }, &self.no_result());
                quote! { return #produced; }
            }
        };
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.rhs_panics(slot, body, form), Output::Unmarked);
        let checked = self.has_checked_form(operator).then(|| {
            return self.rhs_checked_method(operator, slot, &side);
        });
        let RhsSide {
            parameters,
            where_clause,
            ty: rhs_ty,
            raw: rhs,
        } = side;

        return quote! {
            #konst impl #parameters #trait_name #arguments for #rhs_ty
            #where_clause {
                type Output = #output_ty;

                #doc
                #[inline(always)]
                #track_caller
                fn #method(
                    lhs: #target,
                    rhs: #rhs_ty,
                ) -> Self::Output {
                    let lhs = #raw_fn(lhs);
                    let rhs = #rhs;
                    let value = #operation;
                    #result
                }

                #checked
            }
        };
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
    ) -> TokenStream {
        let body = self.compute(OpRef::Checked {
            spec: operator,
            slot,
            konst: self.rhs_konst(operator),
        });
        let target = self.target.ty();
        let checked = format_ident!("{}", operator.checked.name());
        let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
        let value_ty =
            self.output_of(slot, true, false, Translation::Pass).ty();
        let doc = self.proof_doc(
            self.ctx.cfg.validation.has_validation() && !body.fails,
            || self.checked_slot_proven(operator, slot),
        );
        let result = self.checked_result(slot, &body, true);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.storage.write_panics(), Output::Unmarked);
        let RhsSide {
            ty: rhs_ty,
            raw: rhs,
            ..
        } = side;
        return quote! {
            type Value = #value_ty;

            #doc
            #[inline(always)]
            #track_caller
            fn #checked(
                lhs: #target,
                rhs: #rhs_ty,
            ) -> ::core::option::Option<Self::Value> {
                let lhs = #raw_fn(lhs);
                let rhs = #rhs;
                #result
            }
        };
    }

    /// An operator's checked form on the target, named `name`, for every
    /// right-hand side its `{Op}Rhs` trait takes: `const` exactly when the
    /// operator is.
    pub(crate) fn rhs_checked_form(
        &self,
        operator: &OpSpec,
        name: &Ident,
    ) -> TokenStream {
        let generics = self.target.external_generics();
        let (_, arguments, _) = generics.split_for_impl();
        let trait_name = self.rhs_trait(operator.op);
        let checked = format_ident!("{}", operator.checked.name());
        let rhs = self.target.fresh_ident("T");
        let is_konst = self.rhs_konst(operator);
        let konst = Konst::konst(is_konst);
        let bound = Konst::bound(is_konst, quote! { #trait_name #arguments });
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        return quote! {
            #must_use
            #[inline(always)]
            #track_caller
            #[allow(private_bounds)]
            pub #konst fn #name<#rhs>(
                self,
                rhs: #rhs,
            ) -> ::core::option::Option<
                <#rhs as #trait_name #arguments>::Value
            >
            where
                #rhs: #bound,
            {
                return <#rhs as #trait_name #arguments>::#checked(self, rhs);
            }
        };
    }

    /// The right-hand types of `slot`, each of which gets its own
    /// `core::ops` impls: the target, a facet slot's type, or every friend
    /// holding the slot's capability, in the friends' order.
    fn rhs_types(
        &self,
        slot: &Slot,
    ) -> Vec<TokenStream> {
        let external = |path: &Path| {
            return self.target.external_type(&parse_quote! { #path });
        };
        return match &slot.rhs {
            RhsKind::Same | RhsKind::Facet { ty: None, .. } => {
                vec![self.target.ty()]
            }
            RhsKind::Facet { ty: Some(ty), .. } => vec![external(ty)],
            RhsKind::Friend(capability) => self
                .ctx
                .cfg
                .friends
                .iter()
                .filter(|friend| friend.has(*capability))
                .map(|friend| external(friend.ty.path()))
                .vec(),
            RhsKind::Amount | RhsKind::Unary => {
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

    /// `core::ops::{Op}<R> for Target` for each right-hand type `R` of
    /// `slot`, forwarding to `R`'s `{Op}Rhs` impl. Each impl names its
    /// type, never a parameter: a caller's own `{Op}<Other> for Target`
    /// overlaps none of them (ADR 0059).
    pub(crate) fn rhs_operator_impls(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        body: &Body,
        form: &SlotForm,
    ) -> TokenStream {
        let target = self.target.ty();
        let generics = self.target.external_generics();
        let (_, arguments, _) = generics.split_for_impl();
        let trait_name = self.rhs_trait(operator.op);
        let method = format_ident!("{}", operator.method);
        let operation = format_ident!("{}", operator.trait_name);
        let is_konst = self.rhs_konst(operator);
        let konst = Konst::konst(is_konst);
        let output_ty = self
            .output_of(slot, true, body.fails, form.translation)
            .ty();
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.rhs_panics(slot, body, form), Output::Unmarked);

        return self
            .rhs_types(slot)
            .iter()
            .map(|rhs_ty| {
                let (parameters, where_clause) =
                    self.rhs_operator_header(slot, rhs_ty, is_konst);
                return quote! {
                    #[allow(private_bounds)]
                    #konst impl #parameters ::core::ops::#operation<#rhs_ty>
                        for #target
                    #where_clause {
                        type Output = #output_ty;

                        #[inline(always)]
                        #track_caller
                        fn #method(
                            self,
                            rhs: #rhs_ty,
                        ) -> Self::Output {
                            return <#rhs_ty as #trait_name #arguments>::#method(
                                self,
                                rhs,
                            );
                        }
                    }
                };
            })
            .merged();
    }

    /// `core::ops::{Op}Assign<R> for Target` for each right-hand type `R`
    /// of a slot whose output is `Self`, forwarding to `R`'s `{Op}Rhs`
    /// impl. `panics`: that impl can panic.
    pub(crate) fn rhs_assign_impls(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        panics: bool,
    ) -> TokenStream {
        let target = self.target.ty();
        let generics = self.target.external_generics();
        let (_, arguments, _) = generics.split_for_impl();
        let trait_name = self.rhs_trait(operator.op);
        let method = format_ident!("{}", operator.method);
        let assign_trait = format_ident!("{}Assign", operator.trait_name);
        let assign_method = format_ident!("{}_assign", operator.method);
        let doc = self.slot_proof_doc(operator, slot);
        let is_konst = self.rhs_konst(operator);
        let konst = Konst::konst(is_konst);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(panics, Output::Unmarked);

        return self
            .rhs_types(slot)
            .iter()
            .map(|rhs_ty| {
                let (parameters, where_clause) =
                    self.rhs_operator_header(slot, rhs_ty, is_konst);
                return quote! {
                    #[allow(private_bounds)]
                    #konst impl #parameters ::core::ops::#assign_trait<#rhs_ty>
                        for #target
                    #where_clause {
                        #doc
                        #[inline(always)]
                        #track_caller
                        fn #assign_method(
                            &mut self,
                            rhs: #rhs_ty,
                        ) {
                            *self = <#rhs_ty as #trait_name #arguments>::#method(
                                *self,
                                rhs,
                            );
                        }
                    }
                };
            })
            .merged();
    }

    pub(crate) fn ekran_friendship(
        &self,
        visibility: &Visibility,
    ) -> TokenStream {
        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let target_conversion =
            self.ctx.cfg.flags.has(IntegralFlag::FriendSeal).then(|| {
                quote! {
                    return #raw_fn(self);
                }
            });
        let friends = self
            .ctx
            .cfg
            .friends
            .iter()
            .filter_map(|friend| self.protocol_friend(friend))
            .vec();

        let protocol = emit_protocol(Protocol {
            target: self.ctx.ty.clone(),
            generics: self.target.external_generics(),
            relation: parse_quote! { #el },
            seal: self.ctx.friends.seal().clone(),
            conversion: self.ctx.friends.conversion().clone(),
            capabilities: self.protocol_capabilities(),
            friends,
            emit_seal: self.ctx.cfg.flags.has(IntegralFlag::FriendzoneSeal),
            target_conversion,
            construction: Some(self.protocol_construction()),
            konst: self.ctx.cfg.konst_friendship(),
        });

        let rhs_traits = self.make_rhs_traits(visibility);

        return quote! {
            #protocol

            #rhs_traits
        };
    }

    /// The capability traits the protocol declares, in declaration order;
    /// `Within` only for a `Within` friend, `Rescale` only for a `Rescale`
    /// friend.
    fn protocol_capabilities(&self) -> Vec<ProtocolCapability> {
        let flags = &self.ctx.cfg.flags;
        let friends = &self.ctx.cfg.friends;
        let constructs = flags.has(IntegralFlag::FriendzoneFriendMake);
        let within = constructs && any_friend_has(friends, Capability::Within);
        let rescale =
            constructs && any_friend_has(friends, Capability::Rescale);
        return PROTOCOL_TRAITS
            .iter()
            .map(|&(flag, capability)| (flags.has(flag), capability))
            .chain([
                (within, Capability::Within),
                (rescale, Capability::Rescale),
            ])
            .filter_map(|(enabled, capability)| enabled.then_some(capability))
            .filter_map(|capability| {
                let name = self.emitted_trait(capability)?;
                return Some(ProtocolCapability { capability, name });
            })
            .vec();
    }

    /// The protocol parts a `without` removes must be unused, since
    /// `emit_protocol` emits the rest as it is: a capability trait (one of
    /// `PROTOCOL_TRAITS`) is used by a friend holding it, a root slot
    /// dispatching on it, or `of` (`Make`); the wrapper's own seal impl
    /// (`friend_seal`) by its own friendship; the seal (`friendzone_seal`)
    /// by every declared trait and by that impl.
    fn reject_broken_protocol(&self) -> syn::Result<()> {
        let cfg = &self.ctx.cfg;
        let removed = |flag: IntegralFlag, part: String, user: String| {
            let flag_name = flag.name();
            return cfg.explicit_span(flag).fail(format!(
                "`{flag_name}` removes the friend protocol's {part}, which \
                {user} needs"
            ));
        };
        for &(flag, capability) in PROTOCOL_TRAITS {
            if cfg.flags.has(flag) || self.emitted_trait(capability).is_none() {
                continue;
            }
            if let Some(user) = self.protocol_trait_user(capability) {
                let part = format!("`{}` trait", capability.name());
                return removed(flag, part, user);
            }
        }

        let own = cfg
            .friends
            .iter()
            .filter(|it| self.target.is_target(it.ty.path()))
            .flat_map(|it| self.emitted_capabilities(it.capabilities.iter()))
            .next();
        if !cfg.flags.has(IntegralFlag::FriendSeal)
            && let Some((_, capability)) = own
        {
            let user =
                format!("the wrapper's own `{}` friendship", capability.name());
            return removed(
                IntegralFlag::FriendSeal,
                "seal impl for the wrapper".to_string(),
                user,
            );
        }

        if cfg.flags.has(IntegralFlag::FriendzoneSeal) {
            return Ok(());
        }
        let user = self
            .protocol_capabilities()
            .first()
            .map(|it| format!("the `{}` trait", it.name))
            .or_else(|| {
                let flag = IntegralFlag::FriendSeal;
                return cfg
                    .flags
                    .has(flag)
                    .then(|| format!("`{}`", flag.name()));
            });
        return match user {
            Some(user) => {
                removed(IntegralFlag::FriendzoneSeal, "seal".to_string(), user)
            }
            None => Ok(()),
        };
    }

    /// What uses `capability`'s protocol trait, the first found: a friend
    /// holding it, a root slot dispatching on its friends, or `of` and
    /// `try_of` (`Make`).
    fn protocol_trait_user(
        &self,
        capability: Capability,
    ) -> Option<String> {
        let cfg = &self.ctx.cfg;
        if let Some(friend) = cfg.friends.iter().find(|it| it.has(capability)) {
            let path = friend.ty.path();
            return Some(match self.target.is_target(path) {
                true => format!(
                    "the wrapper's own `{}` friendship",
                    capability.name(),
                ),
                false => format!(
                    "the `{}` friend `{}`",
                    capability.name(),
                    quote! { #path },
                ),
            });
        }
        let dispatching = OPS.iter().find(|operator| {
            return cfg.slots.of(operator.op).iter().any(|slot| {
                return matches!(
                    slot.rhs,
                    RhsKind::Friend(it) if it == capability,
                );
            });
        });
        if let Some(operator) = dispatching {
            let flag = IntegralFlag::of_op(operator.op).math;
            return Some(format!("`{}`", flag.name()));
        }
        let of = IntegralFlag::FnConvOf;
        return (capability == Capability::Make && cfg.flags.has(of))
            .then(|| format!("`{}`", of.name()));
    }

    /// The protocol trait of `capability`, unless facets dispatch operators.
    /// `Within` changes how `Make` constructs; it has a trait of its own
    /// only where `Make` reports failure, keeping the `make` that cannot
    /// fail for the `of` its friends keep.
    fn emitted_trait(
        &self,
        capability: Capability,
    ) -> Option<Ident> {
        let omitted = match capability {
            Capability::Within => self.fixed_form().is_some(),
            _ => self.ctx.cfg.slots.by_facets() && capability.is_operator(),
        };
        if omitted {
            return None;
        }
        return Some(self.ctx.friends.of(capability).expect(TRAITS).clone());
    }

    /// The written capabilities that get a protocol impl, by trait name.
    fn emitted_capabilities<'a>(
        &self,
        written: impl Iterator<Item = &'a Ident>,
    ) -> BTreeMap<Ident, Capability> {
        return written
            .filter_map(|written| {
                let capability = Capability::of(written).expect(TRAITS);
                let name = self.emitted_trait(capability)?;
                return Some((name, capability));
            })
            .collect();
    }

    fn protocol_friend(
        &self,
        friend: &Friend,
    ) -> Option<ProtocolFriend> {
        let capabilities =
            self.emitted_capabilities(friend.capabilities.iter());
        if capabilities.is_empty() {
            return None;
        }

        let make_cfg = primitive(friend.ty.path())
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

        let within = friend.has(Capability::Within);
        let rescale = friend
            .has(Capability::Rescale)
            .then(|| self.rescale_make(friend));
        let rescale_only =
            capabilities.values().all(|it| *it == Capability::Rescale);
        let conversion = if self.target.is_target(friend.ty.path()) {
            None
        }
        else if within {
            Some(self.within_conversion(friend))
        }
        else if let Some(rescale) = rescale.as_ref().filter(|_| rescale_only)
        {
            // The seal of a friend that only rescales converts as `make`
            // does: no other conversion is declared.
            let raw = &rescale.raw;
            Some(quote! { return #raw; })
        }
        else if let Some(via) = &friend.via {
            // A `typekin` friend `via` a typekin type: into it, then as a
            // friend of that type converts.
            let ty = self.target.external_type(&parse_quote! { #via });
            let value = self.friend_conversion_expression(
                via,
                None,
                quote! { <Self as ::core::convert::Into<#ty>>::into(self) },
            );
            Some(quote! { return #value; })
        }
        else {
            let value = self.friend_conversion_expression(
                friend.ty.path(),
                friend.conv.as_ref(),
                quote! { self },
            );
            Some(quote! { return #value; })
        };

        let friend_ty = friend.ty.path();
        let (doc, make_with, try_make_with) = self.friend_constructors(friend);
        return Some(ProtocolFriend {
            ty: syn::parse2(
                self.target.external_type(&parse_quote! { #friend_ty }),
            )
            .expect("friend types remain valid after target lowering"),
            capabilities,
            conversion,
            seal_cfg,
            capability_cfgs,
            doc,
            make_with,
            try_make_with,
            make_panics: self.make_panics(friend),
            try_make_panics: self.try_make_panics(friend),
            rescale,
        });
    }

    /// The `make` doc and the constructors `make` and `try_make` call in
    /// place of `_or_panic` and the target's reporting one: a `Within`
    /// friend's `make` calls `_within`, which its `try_make` wraps in `Ok`
    /// where `make` exists beside it; a `typekin` friend's both call its
    /// own.
    fn friend_constructors(
        &self,
        friend: &Friend,
    ) -> (Option<TokenStream>, Option<TokenStream>, TryMakeWith) {
        let constructor = |name: Ident| {
            return self.target.qualify_path(&parse_quote! { Self::#name });
        };
        let beside = self.fixed_form().is_some();
        if friend.has(Capability::Within) {
            let within = self.ctx.names.get(IntegralName::WithinFn);
            let try_make_with = match beside {
                true => TryMakeWith::Make,
                false => TryMakeWith::Target,
            };
            return (
                Some(self.within_doc(friend)),
                Some(constructor(within)),
                try_make_with,
            );
        }
        return match self.typekin_index(friend) {
            Some(index) => {
                let names = &self.ctx.names;
                let own =
                    constructor(names.get(IntegralName::TypekinFn(index)));
                let try_own = match beside {
                    true => constructor(
                        names.get(IntegralName::TypekinTryFn(index)),
                    ),
                    false => own.clone(),
                };
                (
                    Some(self.typekin_doc(friend)),
                    Some(own),
                    TryMakeWith::Own(try_own),
                )
            }
            None => (None, None, TryMakeWith::Target),
        };
    }

    /// Whether `friend`'s `make` can panic, by the constructor it calls.
    /// `_or_err` (or a `typekin` friend's own), where construction reports
    /// failure, can panic only in the storage's write test, and the
    /// constructor of a `Within` friend only writes the storage; every
    /// other friend goes through `_or_panic`.
    fn make_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        if friend.has(Capability::Within) {
            return self.storage.write_panics();
        }
        return match self.fixed_form() {
            None => self.rejecting_write_panics(),
            Some(_) => self.validation_panics(),
        };
    }

    /// Whether `friend`'s `Make::try_make` can panic: as `make` where it
    /// reports failure instead; beside `make`, only in the storage's write
    /// test (`_try_make` and a `typekin` friend's own reject what the
    /// storage refuses, a `Within` friend's builds through `_within`).
    fn try_make_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        if self.fixed_form().is_none() || friend.has(Capability::Within) {
            return self.make_panics(friend);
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
    /// `_or_panic` for `make`, and for `try_make` `_try_make` beside it or,
    /// where an invalid value may not panic, `_or_err` instead of it.
    fn protocol_construction(&self) -> Construction {
        let or_panic = self.target.qualify_path(&self.ctx.fp_or_panic);
        let constructor = |name: Ident| {
            return self.target.qualify_path(&parse_quote! { Self::#name });
        };
        let reporting = match self.fixed_form() {
            None => Reporting::Instead(constructor(
                self.ctx.names.get(IntegralName::OrErr),
            )),
            Some(_) => Reporting::Beside(constructor(
                self.ctx.names.get(IntegralName::TryMakeFriendFn),
            )),
        };
        let error = self.ctx.error.as_ref().map(|it| quote! { #it });
        return Construction {
            or_panic,
            reporting,
            error,
        };
    }
}
