//! `Rescale` friends of integral targets (ADR 0049): a source's hull mapped
//! linearly onto the target's, without validation.
//!
//! Both hulls must be one interval at every pointer width. The target's is
//! decided here, at expansion, from its validation's form. A primitive
//! source's hull is its whole type; a wrapper source's comes from the form
//! it publishes for `Within` (its API domain), read in an associated
//! constant that rustc evaluates and that fails to compile where the form
//! is missing or not one interval. The map itself is
//! `integral_rescale_const`, emitted verbatim.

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

use crate::integral::Maker;
use crate::integral_cfg::{
    IntegralFlag,
    IntegralName,
    Round,
};
use crate::integral_rescale_const::{
    __TypekinRescaleHull,
    __typekin_rescale_hull,
};
use crate::zz_domain_within::Form;
use crate::zz_friend::{
    Capability,
    Friend,
    RescaleMake,
};
use crate::zz_lib::{
    Check,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
};
use crate::zz_rt_engines::RESCALE;
use crate::zz_runner::MkErr;
use crate::zz_values::{
    Int,
    Num,
    Width,
    by_width,
};

/// The least and the greatest member of `form` when its members are one
/// interval (a single member included); `None` with holes or no member.
pub(crate) fn interval_hull(form: &Form) -> Option<(Int, Int)> {
    let lo = form.pieces.iter().map(|it| it.lo).min()?;
    let hi = form.pieces.iter().map(|it| it.hi).max()?;
    let data = form.data();
    return match __typekin_rescale_hull(Some((form.modulus, &data))) {
        __TypekinRescaleHull::Interval(..) | __TypekinRescaleHull::Point => {
            Some((lo, hi))
        }
        __TypekinRescaleHull::Holes | __TypekinRescaleHull::Opaque => None,
    };
}

/// `(least bits, span)` of the hull `lo..=hi`, as the map takes it.
fn hull_tokens((lo, hi): (Int, Int)) -> (Literal, Literal) {
    let span = hi.pattern().wrapping_sub(lo.pattern());
    return (
        Literal::u128_suffixed(lo.pattern()),
        Literal::u128_suffixed(span),
    );
}

/// A path as written, without token spacing.
fn spelled(path: &syn::Path) -> String {
    return path.to_token_stream().to_string().replace(' ', "");
}

/// A friend as messages name it: its source type, followed by `via` and
/// the `via` type where it has one.
fn spelled_friend(friend: &Friend) -> String {
    let source = spelled(friend.ty.path());
    return match &friend.via {
        Some(via) => format!("{source} via {}", spelled(via)),
        None => source,
    };
}

/// The primitive integer `path` names, if any.
fn primitive(path: &syn::Path) -> Option<Num> {
    return path.get_ident().and_then(|it| Num::of(it.to_string()));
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
        if let Some(Num::Float(_)) = primitive(path) {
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
        let repr = self.repr();
        let hulls = Width::ALL.map(|width| {
            let form = cfg
                .validation
                .form(repr, width)
                .map_err(|it| cfg.opaque.clone().unwrap_or(it).cause())?;
            if form.pieces.is_empty() {
                return Err("the domain admits no value".to_string());
            }
            return interval_hull(&form)
                .ok_or_else(|| "the domain is not one interval".to_string());
        });
        let Some(position) = hulls.iter().position(Result::is_err)
        else {
            return Ok(hulls.map(|it| it.expect("every hull is found")));
        };
        let cause = hulls[position].clone().expect_err("a missing hull");
        return match hulls.iter().all(|it| *it == hulls[position]) {
            true => Err(cause),
            false => Err(format!(
                "{cause} at {}-bit pointer width",
                Width::ALL[position]
            )),
        };
    }

    /// Whether a `Rescale` source is a wrapper, whose hull rustc reads from
    /// its published form.
    pub(crate) fn rescale_compiled(&self) -> bool {
        return self
            .rescale
            .iter()
            .any(|it| primitive(it.domain_source()).is_none());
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

    /// The map's helpers, verbatim (under `rt`, the runtime's, imported),
    /// and the constants that force a non-generic target's wrapper sources
    /// to be proven during `cargo check`; a generic target proves them where
    /// its `make` is instantiated.
    pub(crate) fn ekran_rescale(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        let helpers = match self.ctx.cfg.rt() {
            Some(rt) => RESCALE.imports(&rt),
            None => include_str!("integral_rescale_const.rs")
                .parse()
                .expect("the rescale helpers are valid Rust"),
        };
        let forced = (!self.target.has_generics()).then(|| {
            let target = self.target.ty();
            let names = self
                .rescale
                .iter()
                .enumerate()
                .filter(|(_, it)| primitive(it.domain_source()).is_none())
                .map(|(index, _)| {
                    self.ctx.names.get(IntegralName::RescaleHulls(index))
                });
            quote! {
                #(const _: (u128, u128, u128, u128) = <#target>::#names;)*
            }
        });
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
        let targets = self
            .interval_hulls()
            .expect("`plan_rescale` found the target's hulls");
        return self
            .rescale
            .iter()
            .enumerate()
            .flat_map(|(index, friend)| {
                let name = self.ctx.names.get(IntegralName::RescaleHulls(index));
                let values = Width::ALL.map(|width| {
                    let (lo, span) = hull_tokens(targets[width.index()]);
                    let source = self.rescale_source_hull(friend, width);
                    return quote! { { let (lo, span) = #source; (lo, span, #lo, #span) } };
                });
                return by_width(values).into_iter().map(move |(cfg, value)| {
                    return quote! {
                        #cfg
                        #[doc(hidden)]
                        const #name: (u128, u128, u128, u128) = #value;
                    };
                });
            })
            .collect();
    }

    /// The source hull of `friend` at `width`, `(least bits, span)`: a
    /// primitive's whole type, else what its published form gives, which
    /// fails to compile where the form is missing, has holes, or holds a
    /// single value.
    fn rescale_source_hull(
        &self,
        friend: &Friend,
        width: Width,
    ) -> TokenStream {
        let path = friend.domain_source();
        if let Some(Num::Int(source)) = primitive(path) {
            let (lo, span) =
                hull_tokens(source.bounds_for_pointer_width(width));
            return quote! { (#lo, #span) };
        }
        let names = &self.ctx.names;
        let form = names.get(IntegralName::WithinForm);
        let why = names.get(IntegralName::WithinWhy);
        let ty = self.target.ident.unraw();
        let domain = spelled(path);
        let cannot =
            format!("cannot rescale {} onto {ty}: ", spelled_friend(friend));
        let holes = format!("the domain of {domain} is not one interval");
        let point = format!("the domain of {domain} holds a single value");
        return quote! {
            match __typekin_rescale_hull(<#path>::#form) {
                __TypekinRescaleHull::Interval(lo, span) => (lo, span),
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
    /// through `_rescaled`.
    pub(crate) fn rescale_make(
        &self,
        friend: &Friend,
    ) -> RescaleMake {
        let el = &self.el;
        let target = self.target.ty();
        let index = self.rescale_index(friend);
        let names = &self.ctx.names;
        let hulls = names.get(IntegralName::RescaleHulls(index));
        let path = friend.domain_source();
        let source = self.target.external_type(&parse_quote! { #path });
        let friend_value = match &friend.via {
            Some(_) => {
                quote! { <Self as ::core::convert::Into<#source>>::into(self) }
            }
            None => quote! { self },
        };
        let value = match primitive(path) {
            Some(_) => quote! { #friend_value as u128 },
            None => {
                let raw = names.get(IntegralName::WithinRawFn);
                quote! { <#source>::#raw(#friend_value) as u128 }
            }
        };
        let signed = self.repr().is_signed();
        let round = match self.round() {
            Round::HalfAway => quote! { __TypekinRescaleRound::HalfAway },
            Round::Floor => quote! { __TypekinRescaleRound::Floor },
            Round::Ceil => quote! { __TypekinRescaleRound::Ceil },
        };
        let rescaled = names.get(IntegralName::RescaledFn);
        let constructor =
            self.target.qualify_path(&parse_quote! { Self::#rescaled });
        return RescaleMake {
            raw: quote! {
                {
                    let hulls = <#target>::#hulls;
                    __typekin_rescale(
                        #value,
                        (hulls.0, hulls.1),
                        (hulls.2, hulls.3),
                        #signed,
                        #round,
                    ) as #el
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
            text if text.is_empty() => format!("the range of `{}`", self.el),
            text => format!("the domain of `{ty}` (`{text}`)"),
        };
    }

    /// The doc line on a `Rescale` friend's `make`.
    fn rescale_friend_doc(
        &self,
        friend: &Friend,
    ) -> TokenStream {
        let by = match primitive(friend.domain_source()) {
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
        if self.rescale.is_empty()
            || !self.ctx.cfg.flags.has(IntegralFlag::FriendzoneFriendMake)
        {
            return TokenStream::new();
        }
        let ty = &self.ctx.ty;
        let arguments = &self.ctx.arguments;
        let is_konst = self.ctx.cfg.konst_for(&[
            Konsts::Of,
            Konsts::Conversion,
        ]);
        let konst = Konst::konst(is_konst);
        let what = self
            .ctx
            .friends
            .of(Capability::Rescale)
            .expect("integral capabilities have protocol traits");
        let bound = Konst::bound(is_konst, quote! { #what #arguments });
        let parameter = self.target.fresh_ident("T");
        let name = self.ctx.names.get(IntegralName::RescaleFn);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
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
        return quote! {
            #[doc = #maps]
            #[doc = ""]
            #[doc = #proven]
            #must_use
            #[inline(always)]
            #track_caller
            #[allow(private_bounds)]
            pub #konst fn #name<#parameter>(
                it: #parameter,
            ) -> #ty
            where
                #parameter: #bound,
            {
                return <#parameter as #what #arguments>::make(it);
            }
        };
    }

    /// The constructor of rescaled values (`_rescaled`): no validation,
    /// which a `debug_assert!` still checks.
    pub(crate) fn make_rescaled(&self) -> TokenStream {
        if self.rescale.is_empty() {
            return TokenStream::new();
        }
        let el = &self.el;
        let name = self.ctx.names.get(IntegralName::RescaledFn);
        let violated = "typekin rescale proof violated";
        let body = self.construction(
            quote! { raw },
            Check::DebugOnly(violated),
            OnInvalid::Panic(violated.to_string()),
        );
        let track_caller = self.track_write();
        return quote! {
            /// Builds a value a `Rescale` friend mapped onto the domain's
            /// hull, which is one interval (proven); debug builds still
            /// check it.
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #track_caller
            pub(self) const fn #name(raw: #el) -> Self {
                #body
            }
        };
    }
}
