//! `Rescale` friends of integral targets (ADR 0027): a source's hull mapped
//! linearly onto the target's, without validation.
//!
//! Both hulls must be one interval at every pointer width. The target's is
//! decided here, at expansion, from its validation's form. A primitive
//! source's hull is its whole type; a wrapper source's comes from the form
//! it publishes for `Within` (its API domain), read in a constant that
//! rustc evaluates and that fails to compile where the form is missing or
//! not one interval. The map itself is
//! `integral::rescale_const`, emitted with its items private.

use proc_macro2::{
    Literal,
    TokenStream,
};
use quote::{
    ToTokens as _,
    format_ident,
};
use syn::ext::IdentExt as _;
use syn::parse_quote;

use crate::integral::cfg::Round;
use crate::integral::flags::IntegralName;
use crate::integral::maker::Maker;
use crate::integral::within::per_width_const;
use crate::zmachinery::rt::engines::{
    Part,
    RESCALE,
};
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    RescaleMake,
};
use crate::zmachinery::zz_quote::quote;
use crate::zmachinery::zz_runner::{
    MkErr,
    spelled,
};
use crate::zmachinery::zz_values::{
    Int,
    Num,
    Width,
};

/// `(least_bits, span)` of the hull `lo..=hi`, as the map takes it.
fn hull_tokens((lo, hi): (Int, Int)) -> (Literal, Literal) {
    let span = hi.pattern().wrapping_sub(lo.pattern());
    return (
        Literal::u128_suffixed(lo.pattern()),
        Literal::u128_suffixed(span),
    );
}

impl Maker {
    // -------------------------------------------------------------------------
    // Planning

    /// The `Rescale` friends, once the target and every source are known
    /// to have a hull: the target's validation one interval at every
    /// pointer width, without `refine` (rescaled values would follow it and
    /// change when it widens), and integer sources other than the target.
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
        if self.ctx.cfg.validation.refined() {
            return capability.fail(
                "`Rescale` maps onto the hull of `domain`, but `refine` \
                accepts only part of it, and rescaled values would change \
                when `refine` widens; remove `refine` or this friend",
            );
        }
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
        let path = friend.domain_source();
        if self.target.is_target(path) {
            return path.fail(
                "a type rescales onto itself unchanged; `via` must name \
                another type",
            );
        }
        if let Some(Num::Float(_)) = friend.domain_primitive() {
            return path.fail("`Rescale` supports integer sources only");
        }
        return Ok(());
    }

    /// The hull `lo..=hi` validation (the accepted domain) admits at each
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

    /// Whether a `Rescale` source is a wrapper, whose hull rustc reads from
    /// its published form.
    pub(crate) fn rescale_compiled(&self) -> bool {
        return self
            .rescale
            .iter()
            .any(|it| it.domain_primitive().is_none());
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

    /// The map's helpers, with the hull's for a wrapper source, private
    /// (under `rt`, the runtime's, imported), and the constants that force
    /// wrapper sources to be proven during `cargo check`: a non-generic
    /// target's hulls, and a generic target's where the source does not
    /// mention its parameters (or `Self`). A generic target proves other
    /// sources where its `make` is instantiated.
    pub(crate) fn ekran_rescale(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        let parts: &[Part] = match self.rescale_compiled() {
            true => &[
                Part::Hull,
                Part::Map,
            ],
            false => &[Part::Map],
        };
        let helpers = match self.ctx.cfg.rt.as_ref() {
            Some(rt) => RESCALE.imports(rt, parts),
            None => RESCALE.inline(parts),
        };
        let wrappers = self
            .rescale
            .iter()
            .enumerate()
            .filter(|(_, it)| it.domain_primitive().is_none());
        let forced = match self.target.has_generics() {
            false => {
                let target = self.target.ty();
                let names = wrappers.map(|(index, _)| {
                    self.ctx.names.get(IntegralName::RescaleHulls(index))
                });
                quote! {
                    #(const _: (::core::primitive::u128, ::core::primitive::u128, ::core::primitive::u128, ::core::primitive::u128) = <#target>::#names;)*
                }
            }
            true => wrappers
                .filter(|(_, it)| {
                    let path = it.domain_source().to_token_stream();
                    return !self.target.uses_generic_names(path);
                })
                .map(|(_, friend)| {
                    return per_width_const(
                        &TokenStream::new(),
                        &TokenStream::new(),
                        &format_ident!("_"),
                        &quote! { (::core::primitive::u128, ::core::primitive::u128, ::core::primitive::u128, ::core::primitive::u128) },
                        self.rescale_hull_values(friend),
                    );
                })
                .collect(),
        };
        return quote! {
            #helpers

            #forced
        };
    }

    /// `__TYPEKIN_RESCALE_{n}`, per `Rescale` friend: its source hull and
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
                let name = self.ctx.names.get(IntegralName::RescaleHulls(index));
                return per_width_const(
                    &TokenStream::new(),
                    &TokenStream::new(),
                    &name,
                    &quote! { (::core::primitive::u128, ::core::primitive::u128, ::core::primitive::u128, ::core::primitive::u128) },
                    self.rescale_hull_values(friend),
                );
            })
            .collect();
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
            let (lo, span) = hull_tokens(targets[width.index()]);
            let source = self.rescale_source_hull(friend, width);
            return quote! { { let (__lo, __span) = #source; (__lo, __span, #lo, #span) } };
        });
    }

    /// The source hull of `friend` at `width`, `(least_bits, span)`: a
    /// primitive's whole type, else what its published form gives, which
    /// fails to compile where the form is missing, has holes, or holds a
    /// single value.
    fn rescale_source_hull(
        &self,
        friend: &Friend,
        width: Width,
    ) -> TokenStream {
        let path = friend.domain_source();
        if let Some(Num::Int(source)) = friend.domain_primitive() {
            let (lo, span) =
                hull_tokens(source.bounds_for_pointer_width(width));
            return quote! { (#lo, #span) };
        }
        let names = &self.ctx.names;
        let form = names.get(IntegralName::WithinForm);
        let why = names.get(IntegralName::WithinNoForm);
        let ty = self.target.ident.unraw();
        let domain = spelled(path);
        let cannot = format!("cannot rescale {} onto {ty}: ", friend.spelled());
        let holes = format!("the domain of {domain} is not one interval");
        let point = format!("the domain of {domain} holds a single value");
        return quote! {
            match __typekin_rescale_hull(<#path>::#form) {
                __TypekinRescaleHull::Interval(__lo @ _, __span @ _) => (__lo, __span),
                __TypekinRescaleHull::Opaque => {
                    __typekin_within_explain(#cannot, <#path>::#why)
                }
                __TypekinRescaleHull::Holes => {
                    __typekin_within_explain(#cannot, #holes)
                }
                __TypekinRescaleHull::Point => {
                    __typekin_within_explain(#cannot, #point)
                }
            }
        };
    }

    /// How `friend`'s `make` rescales: its domain source's raw value (a
    /// `via` friend converts into its `via` type with `Into` first) as
    /// two's-complement bits, mapped onto the target's hull, then built
    /// through `_rescaled`. Where the storage tests its hull on release
    /// writes (`StoragePlan::tests_hull_on_write`), the map's steps are clamped to the
    /// target's span: they never exceed it, and the clamp shows the
    /// optimizer that the value lies in the hull, so the test and its panic
    /// fold away. Other storage keeps the map alone, without the `cmov`.
    pub(crate) fn rescale_make(
        &self,
        friend: &Friend,
    ) -> RescaleMake {
        let el = &self.el;
        let target = self.target.ty();
        let index = self.rescale_index(friend);
        let names = &self.ctx.names;
        let hulls = names.get(IntegralName::RescaleHulls(index));
        let value =
            self.domain_source_raw(friend, quote! { ::core::primitive::u128 });
        let signed = self.repr().is_signed();
        let round = match self.round() {
            Round::HalfAway => quote! { __TypekinRescaleRound::HalfAway },
            Round::Floor => quote! { __TypekinRescaleRound::Floor },
            Round::Ceil => quote! { __TypekinRescaleRound::Ceil },
        };
        let rescaled = names.get(IntegralName::RescaledFn);
        let constructor =
            self.target.qualify_path(&parse_quote! { Self::#rescaled });
        let map = quote! {
            __typekin_rescale(
                #value,
                (__hulls.0, __hulls.1),
                (__hulls.2, __hulls.3),
                #signed,
                #round,
            )
        };
        let ranged = self.storage.tests_hull_on_write();
        let bits = match ranged {
            true => quote! {
                let __steps = #map.wrapping_sub(__hulls.2);
                let __steps = if __steps > __hulls.3 {
                    __hulls.3
                }
                else {
                    __steps
                };
                __hulls.2.wrapping_add(__steps)
            },
            false => map,
        };
        return RescaleMake {
            raw: quote! {
                {
                    let __hulls = <#target>::#hulls;
                    let __bits: ::core::primitive::u128 = { #bits };
                    __bits as #el
                }
            },
            constructor,
            doc: self.rescale_friend_doc(friend),
            panics: self.storage.write_panics(),
        };
    }

    /// `round`, `half_away` by default.
    fn round(&self) -> Round {
        return self.ctx.cfg.wide.round.map_or(Round::default(), |it| it.0);
    }

    /// What the rescaled values fill: the domain as written, or the whole
    /// raw type.
    fn rescale_onto(&self) -> String {
        let ty = self.target.ident.unraw();
        return match self.ctx.cfg.validation.domain_text() {
            text if text.is_empty() => {
                format!("the range of `{}`", self.el.name())
            }
            text => format!("the domain of `{ty}` (`{text}`)"),
        };
    }

    /// The doc line on a `Rescale` friend's `make`.
    fn rescale_friend_doc(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let by = match friend.domain_primitive() {
            Some(_) => "typekin at expansion",
            None => "rustc at compile time",
        };
        let source = match &friend.via {
            Some(via) => format!(
                "`{}` converts into `{}`, whose hull",
                spelled(friend.ty.path()),
                spelled(via)
            ),
            None => format!("the hull of `{}`", spelled(friend.ty.path())),
        };
        let doc = format!(
            " Cannot fail validation: {source} maps linearly onto {} \
            (proven one interval by {by}).",
            self.rescale_onto()
        );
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
            " The value of a `Rescale` friend mapped linearly from the hull \
            of its domain onto {}, rounding {round}.",
            self.rescale_onto()
        );
        let proven = " Cannot fail validation: both hulls are one interval \
            (proven by typekin at expansion, for wrapper sources by rustc at \
            compile time).";
        return self.fn_conv_of(
            Capability::Rescale,
            &name,
            quote! {
                #[doc = #maps]
                #[doc = ""]
                #[doc = #proven]
            },
            self.storage.write_panics(),
        );
    }

    /// The constructor of rescaled values (`_rescaled`): no validation,
    /// which a `debug_assert!` still checks.
    pub(crate) fn make_rescaled(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        return self.debug_checked_constructor(
            &self.ctx.names.get(IntegralName::RescaledFn),
            "typekin rescale proof violated",
            quote! {
                /// Builds a value a `Rescale` friend mapped onto the domain's
                /// hull, which is one interval (proven); debug builds still
                /// check it.
            },
            true,
        );
    }
}
