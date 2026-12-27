//! `Rescale` friends: turns a number into the same place on another scale (ADR
//! 0027). From `0..=255` to `0..=100`, 128 becomes 50.
//!
//! This needs the range of both types. The range of this type is known here.
//! The range of a friend is what it publishes, so the compiler reads it in a
//! constant. The result is always valid, so it needs no check. The calculation
//! itself is in `typekin_proof::internal::hot`.

use proc_macro2::{
    Ident,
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

/// A range, as it is written in the generated code.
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
    /// The `Rescale` friends. This stops the build if one of them can't work,
    /// or if the domain of this type is not a single range.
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

    /// Stops the build if the friend is a float or the type itself.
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

    /// The position of `friend` among the `Rescale` friends.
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

    /// Makes `cargo check` look at the ranges of all friends, so that a mistake
    /// is found even if `rescale` is never called. That is not possible for a
    /// friend that uses a generic parameter of this type. It is checked where
    /// `rescale` is called.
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
                    return self.rescale_const(&format_ident!("_"), friend);
                })
                .collect(),
        };
    }

    /// The constants `RESCALE_0`, `RESCALE_1` and so on: the range of each
    /// friend, and the range of this type.
    pub(crate) fn make_rescale_hulls(&self) -> TokenStream {
        return self
            .rescale
            .iter()
            .enumerate()
            .map(|(index, friend)| {
                let name =
                    self.ctx.names.get(IntegralName::RescaleHulls(index));
                return self.rescale_const(&name, friend);
            })
            .collect();
    }

    /// The type of these constants.
    fn scales_type(&self) -> TokenStream {
        let hot = Facet::internal(self.ctx.cfg.facet.as_ref(), "hot");
        return quote! { (#hot::Scale, #hot::Scale) };
    }

    /// One such constant.
    fn rescale_const(
        &self,
        name: &Ident,
        friend: &Friend,
    ) -> TokenStream {
        let targets = self
            .interval_hulls()
            .expect("`plan_rescale` found the target's hulls");
        let facet = self.ctx.cfg.facet.as_ref();
        let values = Width::ALL.map(|width| {
            let source = self.rescale_source_hull(friend, width);
            let target = scale_tokens(facet, targets[width.index()]);
            return quote! { (#source, #target) };
        });
        return per_width_const(
            &TokenStream::new(),
            name,
            &self.scales_type(),
            values,
        );
    }

    /// The range of `friend`. For a primitive, that is all of its values. For a
    /// typekin type, the compiler finds it out, and stops the build if there is
    /// no range, or only a single value.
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

    /// The code that rescales one friend.
    ///
    /// If other code may have made an invalid friend, its value is checked
    /// first (`unvouched`).
    ///
    /// Some types check a number again when they store it. The result can't be
    /// too large, but the compiler doesn't see that. So the code limits it once
    /// more, and then the compiler removes the check.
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
        let round = format_ident!("{}", format!("{:?}", self.round()));
        let rescaled = names.get(IntegralName::RescaledFn);
        let constructor = quote! { #items::#rescaled };
        let rescaled_bits = quote! {
            #hot::rescale(
                __value,
                __source,
                __target,
                #signed,
                #hot::Round::#round,
            )
        };
        let bits = match self.storage.tests_hull_on_write() {
            true => quote! {
                let __steps =
                    #rescaled_bits.wrapping_sub(__target.least);
                let __steps = if __steps > __target.span {
                    __target.span
                }
                else {
                    __steps
                };
                __target.least.wrapping_add(__steps)
            },
            false => rescaled_bits,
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
        let doc = " Cannot fail validation: the source's hull maps linearly \
            onto the target's domain.";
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
            doc: quote! { #[doc = #doc] },
            panics: self.rescale_panics(friend),
        };
    }

    /// Whether rescaling this friend can panic.
    fn rescale_panics(
        &self,
        friend: &Friend,
    ) -> bool {
        return self.storage.write_panics() || self.reads_published(friend);
    }

    /// How to round. By default to the nearest number, and a half away from
    /// zero.
    fn round(&self) -> Round {
        return self.ctx.cfg.wide.round.map_or(Round::HalfAway, |it| it.0);
    }

    /// `rescale`: makes the type from a `Rescale` friend.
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

    /// `rescaled`: makes the type from the result, which is always valid. Only
    /// debug builds check it.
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
