//! `Rescale` friends of integral targets (ADR 0027): a source's hull mapped
//! linearly onto the target's, without validation.
//!
//! Both hulls must be one interval at every pointer width. The target's is
//! decided here, at expansion, from its validation's form. A primitive
//! source's hull is its whole type; a typekin source's comes from the form
//! it publishes for `Within`, read in a constant that
//! rustc evaluates and that fails to compile where the form is missing or
//! not one interval. In `typekin_proof::internal`, `rescale` finds the hull
//! and `hot` maps the value.

use proc_macro2::{
    Literal,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
};
use syn::ext::IdentExt as _;
use typekin_proof::internal::hot::Round;

use crate::typ::integral::flags::IntegralName;
use crate::typ::integral::friend_proofs::per_width_const;
use crate::typ::integral::maker::Maker;
use crate::zmachinery::facet::base::Facet;
use crate::zmachinery::friend::{
    Capability,
    Friend,
    RescaleMake,
};
use crate::zmachinery::quote::quote;
use crate::zmachinery::runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::values::{
    Int,
    Num,
    Width,
};

/// The hull `lo..=hi` as a `hot::Scale`.
fn scale_tokens(
    facet: Option<&Facet>,
    (lo, hi): (Int, Int),
) -> TokenStream {
    let hot = Facet::internal(facet, "hot");
    let least = Literal::u128_suffixed(lo.pattern());
    let span = Literal::u128_suffixed(hi.pattern().wrapping_sub(lo.pattern()));
    return quote! { #hot::Scale { least: #least, span: #span } };
}

impl Maker {
    // -------------------------------------------------------------------------
    // Planning

    /// The `Rescale` friends, once the target and every source are known
    /// to have a hull: the target's validation one interval at every
    /// pointer width, and integer sources other than the target.
    /// `round` without a `Rescale` friend is an error.
    pub(crate) fn plan_rescale(&self) -> syn::Result<Vec<Friend>> {
        let friends = self
            .ctx
            .cfg
            .friends
            .iter()
            .filter(|it| it.has(Capability::Rescale))
            .cloned()
            .collect::<Vec<_>>();
        let Some(first) = friends.first()
        else {
            if let Some((_, span)) = self.ctx.cfg.wide.round {
                return span.fail(
                    "`round` selects how `Rescale` friends round, and there \
                    is none; declare one or remove `round`",
                );
            }
            return Ok(friends);
        };
        for friend in &friends {
            self.check_rescale_source(friend)?;
        }
        let capability = first
            .capability(Capability::Rescale)
            .expect("a `Rescale` friend");
        if let Err(cause) = self.interval_hulls() {
            return capability.fail(format!(
                "`Rescale` maps onto one interval, but {cause}"
            ));
        }
        return Ok(friends);
    }

    /// A source other than the target, an integer where it is primitive.
    fn check_rescale_source(
        &self,
        friend: &Friend,
    ) -> syn::Result<()> {
        if self.target.is_target(friend.ty.path()) {
            return friend.ty.path().fail(
                "a type rescales onto itself unchanged; remove this friend",
            );
        }
        if let Some(Num::Float(_)) = friend.source_primitive() {
            return friend
                .ty
                .path()
                .fail("`Rescale` supports integer sources only");
        }
        return Ok(());
    }

    /// The hull `lo..=hi` validation admits at each
    /// pointer width, every raw value without validation; or why it is not
    /// one interval at some width (the first such, named where others are).
    pub(crate) fn interval_hulls(
        &self
    ) -> Result<[(Int, Int); Width::COUNT], String> {
        let cfg = &self.ctx.cfg;
        return cfg
            .validation
            .interval_hulls(self.repr(), cfg.opaque.as_ref());
    }

    /// The number of `friend` among the `Rescale` friends.
    fn rescale_index(
        &self,
        friend: &Friend,
    ) -> usize {
        return self
            .rescale
            .iter()
            .position(|it| it == friend)
            .expect("`Rescale` friends are planned");
    }

    // -------------------------------------------------------------------------
    // Emission

    /// Force each typekin source's proof during `cargo check`: a non-generic
    /// target's hulls, and a generic target's where the source does not
    /// mention its parameters (or `Self`). A generic target proves other
    /// sources where its `make` is instantiated.
    pub(crate) fn ekran_rescale(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        let typekin_sources = self
            .rescale
            .iter()
            .enumerate()
            .filter(|(_, it)| it.source_primitive().is_none());
        return match self.target.has_generics() {
            false => {
                let items = &self.ctx.items;
                let names = typekin_sources.map(|(index, _)| {
                    self.ctx.names.get(IntegralName::RescaleHulls(index))
                });
                let ty = self.scales_type();
                quote! { #(const _: #ty = #items::#names;)* }
            }
            true => typekin_sources
                .filter(|(_, it)| {
                    let path = it.ty.path().to_token_stream();
                    return !self.target.uses_generic_names(path);
                })
                .map(|(_, friend)| {
                    return per_width_const(
                        &TokenStream::new(),
                        &format_ident!("_"),
                        &self.scales_type(),
                        self.rescale_hull_values(friend),
                    );
                })
                .collect(),
        };
    }

    /// `RESCALE_{n}`, per `Rescale` friend: its source hull and
    /// the target's, `(source least, source span, target least, target
    /// span)` as two's-complement bits, per pointer width.
    pub(crate) fn make_rescale_hulls(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        return self
            .rescale
            .iter()
            .enumerate()
            .map(|(index, friend)| {
                let name =
                    self.ctx.names.get(IntegralName::RescaleHulls(index));
                return per_width_const(
                    &TokenStream::new(),
                    &name,
                    &self.scales_type(),
                    self.rescale_hull_values(friend),
                );
            })
            .collect();
    }

    /// The type of `RESCALE_{n}`: the source's scale, then the target's.
    fn scales_type(&self) -> TokenStream {
        let hot = Facet::internal(self.ctx.cfg.facet.as_ref(), "hot");
        return quote! { (#hot::Scale, #hot::Scale) };
    }

    /// `friend`'s hulls at each pointer width, as `make_rescale_hulls`
    /// publishes them.
    fn rescale_hull_values(
        &self,
        friend: &Friend,
    ) -> [TokenStream; Width::COUNT] {
        let targets = self
            .interval_hulls()
            .expect("`plan_rescale` found the target's hulls");
        return Width::ALL.map(|width| {
            let facet = self.ctx.cfg.facet.as_ref();
            let target = scale_tokens(facet, targets[width.index()]);
            let source = self.rescale_source_hull(friend, width);
            return quote! { (#source, #target) };
        });
    }

    /// The source hull of `friend` at `width`: a
    /// primitive's whole type, else what its published form gives, which
    /// fails to compile where the form is missing, has holes, or holds a
    /// single value.
    fn rescale_source_hull(
        &self,
        friend: &Friend,
        width: Width,
    ) -> TokenStream {
        let path = friend.ty.path();
        if let Some(Num::Int(source)) = friend.source_primitive() {
            return scale_tokens(
                self.ctx.cfg.facet.as_ref(),
                source.bounds_for_pointer_width(width),
            );
        }
        let source = self.int_domain(friend.source_path());
        let ty = self.target.ident.unraw();
        let domain = spelled(path);
        let cannot = format!("cannot rescale {} onto {ty}: ", friend.spelled());
        let holes = format!("the domain of {domain} is not one interval");
        let point = format!("the domain of {domain} holds a single value");
        let rescale = Facet::internal(self.ctx.cfg.facet.as_ref(), "rescale");
        return quote! {
            #rescale::source_hull(&#source, #cannot, #holes, #point)
        };
    }

    /// How `friend`'s `make` rescales: the source's raw value as
    /// two's-complement bits, mapped onto the target's hull, then built
    /// through `rescaled`. Where the storage tests its hull on release
    /// writes (`StoragePlan::tests_hull_on_write`), the map's steps are clamped to the
    /// target's span: they never exceed it, and the clamp shows the
    /// optimizer that the value lies in the hull, so the test and its panic
    /// fold away. Other storage keeps the map alone, without the `cmov`. A
    /// source that does not vouch for its values is first checked against
    /// its hull.
    pub(crate) fn rescale_make(
        &self,
        friend: &Friend,
    ) -> RescaleMake {
        let el = &self.el;
        let items = &self.ctx.items;
        let index = self.rescale_index(friend);
        let names = &self.ctx.names;
        let hulls = names.get(IntegralName::RescaleHulls(index));
        let value = self.source_raw(friend, quote! { ::core::primitive::u128 });
        let signed = self.repr().is_signed();
        let hot = Facet::internal(self.ctx.cfg.facet.as_ref(), "hot");
        let round = match self.round() {
            Round::HalfAway => quote! { #hot::Round::HalfAway },
            Round::Floor => quote! { #hot::Round::Floor },
            Round::Ceil => quote! { #hot::Round::Ceil },
        };
        let rescaled = names.get(IntegralName::RescaledFn);
        let constructor = quote! { #items::#rescaled };
        let map = quote! {
            #hot::map(
                __value,
                __source,
                __target,
                #signed,
                #round,
            )
        };
        let bits = match self.storage.tests_hull_on_write() {
            true => quote! {
                let __steps = #map.wrapping_sub(__target.least);
                let __steps = if __steps > __target.span {
                    __target.span
                }
                else {
                    __steps
                };
                __target.least.wrapping_add(__steps)
            },
            false => map,
        };
        let force = self.forced_friend_proof(friend);
        let checked = self.reads_published(friend).then(|| {
            let unvouched = self.unvouched(friend);
            let panic = self.outside_published(friend);
            return quote! {
                if #unvouched
                    && __value.wrapping_sub(__source.least) > __source.span
                {
                    #panic
                }
            };
        });
        return RescaleMake {
            raw: quote! {
                {
                    #force
                    let (__source, __target) = #items::#hulls;
                    let __value = #value;
                    #checked
                    let __bits: ::core::primitive::u128 = { #bits };
                    __bits as #el
                }
            },
            constructor,
            doc: Self::rescale_friend_doc(),
            panics: self.rescale_panics(friend),
        };
    }

    /// Whether `friend`'s `make` can panic: in the storage's write test, or
    /// on a value its type does not vouch for.
    fn rescale_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        return self.storage.write_panics() || self.reads_published(friend);
    }

    /// `round`, `half_away` by default.
    fn round(&self) -> Round {
        return self.ctx.cfg.wide.round.map_or(Round::HalfAway, |it| it.0);
    }

    /// The doc line on a `Rescale` friend's `make`.
    fn rescale_friend_doc() -> TokenStream {
        let doc = " Cannot fail validation: the source's hull maps linearly \
            onto the target's domain.";
        return quote! { #[doc = #doc] };
    }

    /// `rescale<T>(it: T) -> Self` over the `Rescale` friends, whose `make`
    /// it calls; `const` like `of`.
    pub(crate) fn make_rescale(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        let name = self.ctx.names.get(IntegralName::RescaleFn);
        let round = match self.round() {
            Round::HalfAway => "half away from zero",
            Round::Floor => "down (`round = floor`)",
            Round::Ceil => "up (`round = ceil`)",
        };
        let maps = format!(
            " Cannot fail validation: maps a `Rescale` friend's hull \
            linearly onto the type's domain, rounding {round}."
        );
        return self.fn_conv_of(
            Capability::Rescale,
            &name,
            quote! { #[doc = #maps] },
            self.ctx.cfg.friends.iter().any(|it| {
                it.has(Capability::Rescale) && self.rescale_panics(it)
            }),
        );
    }

    /// The constructor of rescaled values (`rescaled`): no validation,
    /// which a `debug_assert!` still checks.
    pub(crate) fn make_rescaled(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        return self.debug_checked_constructor(
            &self.ctx.names.get(IntegralName::RescaledFn),
            "typekin rescale proof violated",
            true,
        );
    }
}
