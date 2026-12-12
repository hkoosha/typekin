use proc_macro2::{
    Ident,
    Literal,
    Span,
    TokenStream,
};
use quote::{
    format_ident,
    quote,
};
use syn::LitInt;

use crate::domain::within::Opaque;
use crate::integral::cast;
use crate::integral::cfg::{
    Translation,
    translate,
};
use crate::integral::compute::OpRef;
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::forward::Site;
use crate::integral::maker::Maker;
use crate::zmachinery::rt::base::DomainConsts;
use crate::zmachinery::zz_friend::{
    Capability,
    Friend,
    any_friend_has,
};
use crate::zmachinery::zz_lib::{
    CLAMP_VIOLATED,
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
    Validation,
};
use crate::zmachinery::zz_runner::MkErr;
use crate::zmachinery::zz_values::{
    Int,
    IntTy,
    N,
    Num,
    Width,
    by_width_grouped,
    pointer_width_cfg,
};

/// Bit-access part types after the halves, in output order.
const BIT_PARTS: [N; 4] = [
    N::U008,
    N::U016,
    N::U032,
    N::U064,
];

/// A lowest or highest value as `FIRST`, `MIN`, and `MAX` spell it: the raw
/// type's `MIN` or `MAX`, which read the same at every pointer width, or a
/// literal.
#[derive(Clone, Copy, PartialEq)]
enum Extreme {
    Min,
    Max,
    Value(Int),
}

impl Extreme {
    /// `value` of a type ranging over `ty`.
    fn of(
        value: Int,
        ty: IntTy,
    ) -> Self {
        return match value {
            it if it == ty.min => Self::Min,
            it if it == ty.max => Self::Max,
            it => Self::Value(it),
        };
    }
}

/// What `saturating_next` and `checked_next` return where `next` fails.
#[derive(Clone, Copy)]
pub(crate) enum Miss {
    /// `saturating_next`: `self`.
    Saturate,
    /// `checked_next`: `None`.
    Check,
}

impl Miss {
    /// What an invalid successor gives.
    fn invalid(self) -> OnInvalid {
        return match self {
            Self::Saturate => OnInvalid::Else(quote! { self }),
            Self::Check => OnInvalid::None,
        };
    }

    /// The statement that returns the successor, `constructed`.
    fn found(
        self,
        constructed: TokenStream,
    ) -> TokenStream {
        return match self {
            Self::Saturate => quote! { return #constructed; },
            Self::Check => {
                quote! { return ::core::option::Option::Some(#constructed); }
            }
        };
    }

    /// The form's documentation, its output, and what a miss returns.
    fn parts(self) -> (TokenStream, TokenStream, TokenStream) {
        return match self {
            Self::Saturate => (
                quote! {
                    /// The value after this one, or this one where there is none:
                    /// at the type's maximum or before a value validation rejects.
                },
                quote! { Self },
                quote! { self },
            ),
            Self::Check => (
                quote! {
                    /// The value after this one, or `None` where there is none: at
                    /// the type's maximum or before a value validation rejects.
                },
                quote! { ::core::option::Option<Self> },
                quote! { ::core::option::Option::None },
            ),
        };
    }
}

impl Maker {
    /// A form's `Self` output: in a `Result` with `_or_err`'s error when
    /// its body `fails` and `translation` passes the failure on.
    fn self_output(
        &self,
        fails: bool,
        translation: Translation,
    ) -> (TokenStream, Output) {
        return match self.passed_failure(fails, translation) {
            Some(failure) => (
                quote! { ::core::result::Result<Self, #failure> },
                Output::MustUseType,
            ),
            None => (quote! { Self }, Output::Value),
        };
    }

    /// The bit-access items, which `Cfg::settle` leaves on only for an
    /// unsigned value.
    pub(crate) fn ekran_bit_access_items(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::BitAccess) {
            return TokenStream::new();
        }

        let mut stream = self.bit_access_halves();
        stream.extend(BIT_PARTS.into_iter().map(|part| {
            return self.bit_access_parts(part);
        }));
        return stream;
    }

    /// Every `part`-sized slice of the raw value, low to high, each behind
    /// the pointer widths that have it.
    fn bit_access_parts(
        &self,
        part: N,
    ) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;
        let el = &self.el;
        let repr = self.repr();
        let bits = part.bits_for_pointer_width(Width::W64);
        let ty = part;
        let shift = Literal::usize_unsuffixed(bits);
        let mask = LitInt::new(
            &format!("0x{}", "F".repeat(bits / 4)),
            Span::call_site(),
        );
        return (0..repr.bits_for_pointer_width(Width::W64) / bits)
            .filter_map(|i| {
                let cfg = pointer_width_cfg(|width| {
                    return repr.bits_for_pointer_width(width) >= bits * (i + 1);
                })?;
                let name = self.ctx.names.get(IntegralName::BitPart(part, i));
                return Some(quote! {
                    #cfg
                    #[must_use]
                    #[inline(always)]
                    pub const fn #name(self) -> #ty {
                        return ((#raw_fn(self) >> (#shift * #i)) & (#mask as #el)) as #ty;
                    }
                });
            })
            .collect::<TokenStream>();
    }

    /// The low and high halves, from the `BIT_PARTS` row of half the width;
    /// none for `usize`.
    fn bit_access_halves(&self) -> TokenStream {
        let repr = self.repr();
        let half = BIT_PARTS.into_iter().find(|part| {
            return repr != N::USIZ
                && 2 * part.bits_for_pointer_width(Width::W64)
                    == repr.bits_for_pointer_width(Width::W64);
        });
        let Some(half) = half
        else {
            return TokenStream::new();
        };

        let names = &self.ctx.names;
        let ty = half;
        let low = names.get(IntegralName::LowHalf(half));
        let high = names.get(IntegralName::HighHalf(half));
        let low_part = names.get(IntegralName::BitPart(half, 0));
        let high_part = names.get(IntegralName::BitPart(half, 1));
        return quote! {
            #[must_use]
            #[inline(always)]
            pub const fn #low(self) -> #ty {
                return self.#low_part();
            }

            #[must_use]
            #[inline(always)]
            pub const fn #high(self) -> #ty {
                return self.#high_part();
            }
        };
    }

    /// `of` and `try_of`. `of` takes the friends whose `make` cannot fail
    /// where a failure may not panic: every `Make` friend at
    /// no `checked`, else only the `Within` friends, through their
    /// own trait. `try_of` takes every `Make` friend at every level (ADR
    /// 0052).
    pub(crate) fn make_fn_conv_of(&self) -> TokenStream {
        if self.ctx.cfg.without_of {
            return TokenStream::new();
        }

        let of = match self.fixed_form() {
            Some(_) => Some(Capability::Make),
            None => self
                .has_friend_with(Capability::Within)
                .then_some(Capability::Within),
        };
        let of = of.map(|capability| {
            return self.fn_conv_of(
                capability,
                &self.ctx.names.get(IntegralName::OfFn),
                TokenStream::new(),
                self.of_panics(capability),
            );
        });
        let try_of = self.fn_conv_try_of();
        return quote! {
            #of
            #try_of
        };
    }

    /// `of<T>(it: T) -> Self`, named `name` and documented by `docs`, over
    /// the friends of `capability`'s trait, whose `make` it calls and may
    /// panic where `panics`: `of`, and `rescale` over `Rescale`.
    pub(crate) fn fn_conv_of(
        &self,
        capability: Capability,
        name: &Ident,
        docs: TokenStream,
        panics: bool,
    ) -> TokenStream {
        let ty = &self.ctx.ty;
        let is_konst = self.konst_of();
        let konst = Konst::konst(is_konst);
        let what = self.ctx.friends.bound(capability);
        let bound = Konst::bound(is_konst, what.clone());
        let parameter = format_ident!("__T");
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(panics, Output::Value);

        return quote! {
            #docs
            #must_use
            #[inline(always)]
            #track_caller
            #[allow(private_bounds)]
            pub #konst fn #name<#parameter>(
                __it: #parameter,
            ) -> #ty
            where
                #parameter: #bound,
            {
                return <#parameter as #what>::make(__it);
            }
        };
    }

    /// `try_of<T>(it: T) -> Result<Self, Raw>` over every `Make` friend,
    /// whose `try_make` reports the rejected raw value (`error = Name`: the
    /// enum).
    fn fn_conv_try_of(&self) -> TokenStream {
        let ty = &self.ctx.ty;
        let rejection = self.rejection();
        let is_konst = self.konst_of();
        let konst = Konst::konst(is_konst);
        let what = self.ctx.friends.try_bound();
        let bound = Konst::bound(is_konst, what.clone());
        let parameter = format_ident!("__T");
        let fn_try_of = self.ctx.names.get(IntegralName::TryOfFn);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.try_of_panics(), Output::MustUseType);
        return quote! {
            #[inline(always)]
            #track_caller
            #[allow(private_bounds)]
            pub #konst fn #fn_try_of<#parameter>(
                __it: #parameter,
            ) -> ::core::result::Result<#ty, #rejection>
            where
                #parameter: #bound,
            {
                return <#parameter as #what>::try_make(__it);
            }
        };
    }

    /// Whether `of` and `try_of` are `const`.
    fn konst_of(&self) -> bool {
        return self.ctx.cfg.konst_for(&[
            Konsts::Of,
            Konsts::Conversion,
        ]);
    }

    /// `make(raw)`, which exists only for unvalidated types, where the
    /// primitive is a `Make` friend. It skips the friend protocol: the friend
    /// only casts the primitive to itself and builds through an unvalidated
    /// constructor, so `make` calls `_or_panic` directly, `const` like
    /// unvalidated `try_make`.
    pub(crate) fn make_fn_make(&self) -> TokenStream {
        if !self.makes_raw() {
            return TokenStream::new();
        }

        let ty = &self.ctx.ty;
        let el = &self.el;
        let fn_make = self.ctx.names.get(IntegralName::MakeFn);
        let (track_caller, body) = self.make_body();
        let FnAttrs { must_use, .. } =
            FnAttrs::of(self.validation_panics(), Output::Value);
        return quote! {
            #must_use
            #[inline(always)]
            #track_caller
            pub const fn #fn_make(__it: #el) -> #ty {
                #body
            }
        };
    }

    /// Whether `make(raw)` exists, and with it the runtime's `Construct`:
    /// on an unvalidated wrapper whose primitive is a `Make` friend.
    pub(crate) fn makes_raw(&self) -> bool {
        let el_makes = self
            .ctx
            .cfg
            .friends
            .get(&Friend::from(self.el))
            .is_some_and(|it| it.has(Capability::Make));
        return el_makes && !self.ctx.cfg.validation.has_validation();
    }

    /// `make(it)`'s `#[track_caller]` and body, which the runtime's
    /// `Construct::construct` shares.
    pub(crate) fn make_body(&self) -> (Option<TokenStream>, TokenStream) {
        let fp_or_panic = &self.ctx.fp_or_panic;
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.validation_panics(), Output::Value);
        return (
            track_caller,
            quote! {
                return #fp_or_panic(__it);
            },
        );
    }

    /// `raw`: the value as its primitive, on every integral and float
    /// wrapper, always `const` and always under this name; generated code
    /// and other typekin types read the value through it.
    pub(crate) fn make_fn_raw(&self) -> TokenStream {
        let el = &self.el;
        let raw = &self.ctx.self_raw;
        let name = self.ctx.names.get(IntegralName::RawFn);
        return quote! {
            /// The value as its primitive.
            #[must_use]
            #[inline(always)]
            pub const fn #name(self) -> #el {
                return #raw;
            }
        };
    }

    pub(crate) fn make_fn_conv_into(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Into) {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        return self
            .cast_targets(true)
            .map(|(it, cfg)| {
                let target = it;
                let conv = self.ctx.names.get(IntegralName::Into(it));
                return quote! {
                    #cfg
                    #[must_use]
                    #[inline(always)]
                    #[allow(clippy::unnecessary_cast)]
                    pub const fn #conv(self) -> #target {
                        let __it = #raw_fn(self);
                        return __it as #target;
                    }
                };
            })
            .collect::<TokenStream>();
    }

    /// `try_map`, and `map` where an invalid mapped value may panic: `map`
    /// returns `Self`, and ingress keeps its own panic message. Under `rt`
    /// the runtime's `TryMap` and `Map` provide them (`make_rt_map`).
    pub(crate) fn make_map(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Map) {
            return TokenStream::new();
        }

        let rt = self.ctx.cfg.rt.as_ref().is_some();
        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Map]);
        let konst = Konst::konst(is_konst);
        let bound =
            Konst::bound(is_konst, quote! { ::core::ops::FnOnce(#el) -> #el });
        let callback = format_ident!("__F");
        let map = self.fixed_form().filter(|_| !rt).map(|_| {
            let mapped = self.construction(
                quote! { __value },
                Check::Validate,
                OnInvalid::Panic(self.message(Failure::Map)),
            );
            let FnAttrs {
                must_use,
                track_caller,
            } = FnAttrs::of(self.validation_panics(), Output::Value);
            quote! {
                #must_use
                #[inline(always)]
                #track_caller
                pub #konst fn map<#callback>(
                    self,
                    __function: #callback,
                ) -> Self
                where
                    #callback: #bound,
                {
                    let __value = __function(#raw_fn(self));
                    #mapped
                }
            }
        });
        let try_map = (!rt).then(|| {
            let result = self.construction(
                quote! { __value },
                Check::Validate,
                OnInvalid::Err(self.rejected(quote! { __value })),
            );
            let rejection = self.rejection();
            let track_caller = self.track_rejecting_write();
            quote! {
                #[inline(always)]
                #track_caller
                pub #konst fn try_map<#callback>(
                    self,
                    __function: #callback,
                ) -> ::core::result::Result<Self, #rejection>
                where
                    #callback: #bound,
                {
                    let __value = __function(#raw_fn(self));
                    #result
                }
            }
        });
        return quote! {
            #try_map

            #map
        };
    }

    /// Whether the runtime's `Map` provides `map` under `rt`: where `map`
    /// exists.
    pub(crate) fn rt_map(&self) -> bool {
        return self.fixed_form().is_some();
    }

    pub(crate) fn make_fn_conv_try_into_lossless(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if !cfg.flags.has(IntegralFlag::TryInto) || cfg.rt_conversions() {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        return self.cast_targets(true)
            .map(|(it, cfg)| {
                let target = it;
                let conv = self.ctx.names.get(IntegralName::TryInto(it));
                return quote! {
                    #cfg
                    #[inline(always)]
                    #[allow(clippy::unnecessary_cast)]
                    pub const fn #conv(self) -> ::core::result::Result<#target, ()> {
                        return ::core::result::Result::Ok(
                            #raw_fn(self) as #target
                        );
                    }
                };
            })
            .collect::<TokenStream>();
    }

    pub(crate) fn make_fn_conv_try_into_lossy(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if !cfg.flags.has(IntegralFlag::TryInto) || cfg.rt_conversions() {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let held = self.held();
        return self.cast_targets(false)
            .flat_map(|(it, cfg)| {
                let target = it;
                let name = self.ctx.names.get(IntegralName::TryInto(it));
                let bodies = cast::lossy_bodies(self.num, it, cfg, |width| {
                    return self.lossless(&held, it, width);
                });
                return bodies.into_iter().map(move |(cfg, body)| {
                    return quote! {
                        #cfg
                        #[inline(always)]
                        #[allow(clippy::unnecessary_cast)]
                        pub const fn #name(self) -> ::core::result::Result<#target, ()> {
                            let __r = #raw_fn(self);
                            #body
                        }
                    };
                });
            })
            .collect::<TokenStream>();
    }

    pub(crate) fn make_precedes(&self) -> TokenStream {
        if !self.ctx.cfg.profile.emits_precedes() {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let unsigned = self.repr().unsigned();
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        return quote! {
            #[must_use]
            #[inline(always)]
            pub #konst fn precedes(self, __that: Self) -> ::core::primitive::bool {
                let __lhs = #raw_fn(self) as #unsigned;
                let __rhs = #raw_fn(__that) as #unsigned;
                let __difference = __rhs.wrapping_sub(__lhs);
                let __half = (1 as #unsigned) << (#unsigned::BITS - 1);
                return __difference != 0 && __difference < __half;
            }
        };
    }

    /// `FIRST`, the lowest value validation admits, at each pointer width
    /// that has one. It lies in the domain, so it is built without
    /// validation.
    pub(crate) fn make_first(&self) -> syn::Result<TokenStream> {
        if !self.ctx.cfg.flags.has(IntegralFlag::First) {
            return Ok(TokenStream::new());
        }

        let lowest = match self.extremes() {
            Ok(extremes) => extremes.map(|it| it.map(|(lowest, _)| lowest)),
            Err(why) => return self.first_error(&why),
        };
        let name = self.ctx.names.get(IntegralName::FirstConst);
        return Ok(self.per_width_self_const(
            &name,
            " The lowest valid value.",
            lowest,
        ));
    }

    /// The lowest and the highest value validation admits at each pointer
    /// width, `None` where it admits none; or why it has no form.
    fn extremes(
        &self
    ) -> Result<[Option<(Extreme, Extreme)>; Width::COUNT], Opaque> {
        let repr = self.repr();
        let validation = &self.ctx.cfg.validation;
        let mut extremes = [None; Width::COUNT];
        for width in Width::ALL {
            let ty = repr.at(width);
            extremes[width.index()] = validation
                .hull(repr, width)?
                .map(|(lo, hi)| (Extreme::of(lo, ty), Extreme::of(hi, ty)));
        }
        return Ok(extremes);
    }

    /// `pub const {name}: Self`, one per distinct value of `values`, behind
    /// the pointer widths that have it, built without validation.
    fn per_width_self_const(
        &self,
        name: &Ident,
        doc: &str,
        values: [Option<Extreme>; Width::COUNT],
    ) -> TokenStream {
        return by_width_grouped(values)
            .into_iter()
            .filter_map(|(cfg, value)| {
                let raw = self.extreme_tokens(value?);
                let constructed = self.construct_self(raw);
                return Some(quote! {
                    #cfg
                    #[doc = #doc]
                    pub const #name: Self = #constructed;
                });
            })
            .collect::<TokenStream>();
    }

    /// `FIRST` cannot be found where validation has no form: at the first
    /// callback, else at the domain.
    fn first_error<T>(
        &self,
        why: &Opaque,
    ) -> syn::Result<T> {
        return self.ctx.cfg.validation.fail_at(format!(
            "`counter` needs the lowest valid value (`FIRST`) at expansion \
            time, but {}",
            why.cause(),
        ));
    }

    /// `DOMAIN`, the domain as written, and `MIN` and `MAX`, the smallest
    /// and the largest valid value, built without validation (integers at
    /// each pointer width that has them, as `FIRST`); `None` where the flag
    /// is off or, by default, there is no domain. Where `MIN` and `MAX` are
    /// not found at expansion (`valid` callbacks, a domain without a form
    /// or bounds) the flag is an error, as `FIRST` is; an explicit
    /// `with = domain_consts` is also one on a type without a domain.
    pub(crate) fn domain_consts(&self) -> syn::Result<Option<DomainConsts>> {
        if !self.ctx.cfg.flags.has(IntegralFlag::DomainConsts) {
            return Ok(None);
        }

        let validation = &self.ctx.cfg.validation;
        let explicit =
            match self.ctx.cfg.explicit_flag(IntegralFlag::DomainConsts) {
                Some((true, span)) => Some(span),
                _ => None,
            };
        if validation.resolved().is_none()
            && validation.float_domain().is_none()
        {
            return match explicit {
                Some(span) => span.fail(DomainConsts::NO_DOMAIN),
                None => Ok(None),
            };
        }

        let consts = match (self.num, validation.callbacks.is_empty()) {
            (Num::Int(_), _) => self.int_bounds(),
            (Num::Float(_), true) => self.float_bounds(),
            (Num::Float(_), false) => {
                Err(Opaque::callbacks(&validation.callbacks).cause())
            }
        };
        return match consts {
            Ok(consts) => Ok(Some(consts)),
            Err(cause) => self.domain_consts_error(&cause, explicit),
        };
    }

    /// The inherent `DOMAIN`, `MIN`, and `MAX` of `consts`.
    pub(crate) fn make_domain_consts(
        &self,
        consts: Option<&DomainConsts>,
    ) -> TokenStream {
        let Some(consts) = consts
        else {
            return TokenStream::new();
        };
        let names = &self.ctx.names;
        return consts.inherent(
            &names.get(IntegralName::DomainConst),
            &names.get(IntegralName::MinConst),
            &names.get(IntegralName::MaxConst),
        );
    }

    /// `MIN` and `MAX` cannot be found: at an explicit `with`, else at the
    /// first callback, else at the domain.
    fn domain_consts_error<T>(
        &self,
        cause: &str,
        explicit: Option<Span>,
    ) -> syn::Result<T> {
        let message = DomainConsts::refusal(cause, explicit.is_some());
        return match explicit {
            Some(span) => span.fail(message),
            None => self.ctx.cfg.validation.fail_at(message),
        };
    }

    /// An integer type's `MIN` and `MAX` at each pointer width that has
    /// them, or why validation has no form.
    fn int_bounds(&self) -> Result<DomainConsts, String> {
        let extremes = self.extremes().map_err(|why| why.cause())?;
        return Ok(DomainConsts::new(
            self.ctx.cfg.validation.domain_text(),
            extremes,
            |value| self.construct_self(self.extreme_tokens(value)),
        ));
    }

    /// `next`, `saturating_next`, and `checked_next` as inherent functions,
    /// except where the runtime's `Counter` provides them (`rt_counter`).
    pub(crate) fn make_counter(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if cfg.rt_counter() {
            return TokenStream::new();
        }
        let names = &self.ctx.names;
        let next = cfg.flags.has(IntegralFlag::FnNext).then(|| {
            let name = names.get(IntegralName::NextFn);
            return self.next_tokens(&name, Site::Inherent);
        });
        let saturating =
            cfg.flags.has(IntegralFlag::FnSaturatingNext).then(|| {
                let name = names.get(IntegralName::SaturatingNextFn);
                return self.bounded_next_tokens(
                    &name,
                    Site::Inherent,
                    Miss::Saturate,
                );
            });
        let checked = cfg.flags.has(IntegralFlag::FnCheckedNext).then(|| {
            let name = names.get(IntegralName::CheckedNextFn);
            return self.bounded_next_tokens(
                &name,
                Site::Inherent,
                Miss::Check,
            );
        });
        return quote! {
            #next
            #saturating
            #checked
        };
    }

    /// `next`, named `name`: `self + 1` with checked arithmetic, validated
    /// unless the domain's shape proves the sum valid. Where a failure may
    /// not panic it returns `_or_err`'s `Result`.
    pub(crate) fn next_tokens(
        &self,
        name: &Ident,
        site: Site,
    ) -> TokenStream {
        let body = self.compute(OpRef::Next { saturating: false });
        let Some(translation) =
            translate(body.fails, self.ctx.cfg.wide.panic_at, false)
        else {
            return TokenStream::new();
        };
        let (output, returned) = self.self_output(body.fails, translation);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(
            self.form_panics(body.panics, body.fails, translation),
            returned,
        );
        let doc = self.proof_doc(
            self.ctx.cfg.validation.has_validation() && !body.fails,
            || self.next_proven(),
        );
        let konst =
            Konst::konst(self.ctx.cfg.konst_validating(&[Konsts::Value]));
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        let raw_fn = &self.ctx.raw_fn;
        let el = &self.el;
        let expression = &body.tokens;
        let result = self.constructed(body.fails, translation, quote! { __it });
        return quote! {
            /// The value after this one: `self + 1`, which never wraps.
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(self) -> #output {
                let __lhs = #raw_fn(self);
                let __rhs: #el = 1;
                let __it = #expression;
                return #result;
            }
        };
    }

    /// `saturating_next` or `checked_next` (`miss`), named `name`: `next`,
    /// else what `miss` returns where `next` would fail. Its sum is checked
    /// at with and without `checked` and an invalid successor is a miss, so it
    /// never panics on either.
    pub(crate) fn bounded_next_tokens(
        &self,
        name: &Ident,
        site: Site,
        miss: Miss,
    ) -> TokenStream {
        let body = self.compute(OpRef::Next { saturating: true });
        let result = match body.fails {
            true => self.construction(
                quote! { __it },
                Check::Validate,
                miss.invalid(),
            ),
            false => {
                let constructed =
                    self.constructed(false, Translation::Pass, quote! { __it });
                miss.found(constructed)
            }
        };
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(
            self.form_panics(body.panics, body.fails, Translation::Pass),
            Output::Value,
        );
        let doc = self.proof_doc(
            self.ctx.cfg.validation.has_validation() && !body.fails,
            || self.next_proven(),
        );
        let konst =
            Konst::konst(self.ctx.cfg.konst_validating(&[Konsts::Value]));
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        // `saturating_next` reads the field, so `self` stays whole for its
        // miss.
        let lhs = match miss {
            Miss::Saturate => self.ctx.self_raw.clone(),
            Miss::Check => {
                let raw_fn = &self.ctx.raw_fn;
                quote! { #raw_fn(self) }
            }
        };
        let el = &self.el;
        let expression = &body.tokens;
        let (lead, output, missed) = miss.parts();
        return quote! {
            #lead
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            #visibility #konst fn #name(self) -> #output {
                let __lhs = #lhs;
                let __rhs: #el = 1;
                let ::core::option::Option::Some(__it) = #expression
                else {
                    return #missed;
                };
                #result
            }
        };
    }

    /// `make_clamped(raw) -> Self`: `raw` clamped into a domain that is one
    /// interval at every pointer width, built without validation (a float's
    /// NaN panics). Where it cannot be generated, there is none.
    pub(crate) fn make_make_clamped(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::FnMakeClamped) {
            return TokenStream::new();
        }
        let made = match self.num {
            Num::Int(_) => self.int_make_clamped(),
            Num::Float(_) => self.float_make_clamped(),
        };
        return made.unwrap_or_default();
    }

    /// `from_f64_clamped(value) -> Option<Self>` on integers: `value`
    /// rounded half away from zero and clamped as `make_clamped` clamps,
    /// `None` only for NaN. Generated where `make_clamped` can be.
    pub(crate) fn make_from_f64_clamped(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::FnFromF64Clamped) {
            return TokenStream::new();
        }
        let made = self.clamp_hulls().map(|hulls| {
            return self.clamped_items(&hulls, |clamp, construct| {
                let el = &self.el;
                let f64 = quote! { ::core::primitive::f64 };
                let name = self.ctx.names.get(IntegralName::FromF64ClampedFn);
                let FnAttrs {
                    must_use,
                    track_caller,
                } = FnAttrs::of(self.storage.write_panics(), Output::Value);
                let konst =
                    Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
                let doc = format!(
                    " `__value` rounded half away from zero, then clamped into \
                    the domain `{}`; `None` only for NaN, and the infinities \
                    clamp to the ends.",
                    self.ctx.cfg.validation.domain_text(),
                );
                // Below 2^52 in magnitude the whole part converts exactly
                // through `i64`; above, every `f64` is whole already.
                quote! {
                    #[doc = #doc]
                    #[doc = ""]
                    #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
                    #must_use
                    #[inline(always)]
                    #track_caller
                    pub #konst fn #name(
                        __value: #f64,
                    ) -> ::core::option::Option<Self> {
                        if __value.is_nan() {
                            return ::core::option::Option::None;
                        }
                        let __rounded = if __value > -4503599627370496.0
                            && __value < 4503599627370496.0
                        {
                            let __whole = __value as ::core::primitive::i64 as #f64;
                            let __fraction = __value - __whole;
                            if __fraction >= 0.5 {
                                __whole + 1.0
                            }
                            else if __fraction <= -0.5 {
                                __whole - 1.0
                            }
                            else {
                                __whole
                            }
                        }
                        else {
                            __value
                        };
                        let __raw = __rounded as #el;
                        #clamp
                        #construct
                    }
                }
            }, true);
        });
        return made.unwrap_or_default();
    }

    /// The integer `make_clamped`.
    fn int_make_clamped(&self) -> Result<TokenStream, String> {
        let hulls = self.clamp_hulls()?;
        return Ok(self.clamped_items(
            &hulls,
            |clamp, construct| {
                let el = &self.el;
                let name = self.ctx.names.get(IntegralName::MakeClampedFn);
                let FnAttrs {
                    must_use,
                    track_caller,
                } = FnAttrs::of(self.storage.write_panics(), Output::Value);
                let konst =
                    Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
                let doc = format!(
                    " `__raw` clamped into the domain `{}`: `__raw` itself where \
                    it is valid, else the nearer end.",
                    self.ctx.cfg.validation.domain_text(),
                );
                quote! {
                    #[doc = #doc]
                    #[doc = ""]
                    #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
                    #must_use
                    #[inline(always)]
                    #track_caller
                    pub #konst fn #name(__raw: #el) -> Self {
                        #clamp
                        #construct
                    }
                }
            },
            false,
        ));
    }

    /// The hull of the accepted domain at each pointer width, where it is
    /// one interval; else what a clamping constructor lacks.
    fn clamp_hulls(&self) -> Result<[(Int, Int); Width::COUNT], String> {
        if !self.ctx.cfg.validation.has_validation() {
            return Err("clamps into the domain, but there is none".to_string());
        }
        return self.interval_hulls().map_err(|cause| {
            return format!(
                "clamps into a domain that is one interval at every pointer \
                width, but {cause}"
            );
        });
    }

    /// One item per distinct hull of `hulls`, behind the pointer widths
    /// that have it: `item(clamp, construct)` with the statements that
    /// clamp `raw` into the hull and build `Self` from it without
    /// validation, returned in `Some` where `optional`.
    fn clamped_items(
        &self,
        hulls: &[(Int, Int); Width::COUNT],
        item: impl Fn(TokenStream, TokenStream) -> TokenStream,
        optional: bool,
    ) -> TokenStream {
        return by_width_grouped(self.hull_ends(hulls))
            .into_iter()
            .map(|(cfg, ends)| {
                let clamp = self.clamp_statement(ends);
                let on_invalid = match optional {
                    true => OnInvalid::None,
                    false => OnInvalid::Panic(CLAMP_VIOLATED.to_string()),
                };
                let construct = self.construction(
                    quote! { __raw },
                    Check::DebugOnly(CLAMP_VIOLATED),
                    on_invalid,
                );
                let item = item(clamp, construct);
                return quote! {
                    #cfg
                    #item
                };
            })
            .collect::<TokenStream>();
    }

    /// `value`, a raw result, saturated into the accepted domain (ADR
    /// 0016): clamped to its hull at each pointer width (`saturation`);
    /// `value` itself without a domain, whose hull is the raw type's.
    pub(crate) fn clamped_to_domain(
        &self,
        value: TokenStream,
    ) -> TokenStream {
        let Some(hulls) = &self.saturation
        else {
            return value;
        };
        return self.clamped_into(hulls, value);
    }

    /// The runtime's `Saturation` constants (ADR 0038): the hull the
    /// saturating arithmetic clamps into, `FLOOR` and `CEILING` at each
    /// pointer width, as `clamped_to_domain` clamps; the raw type's ends
    /// without a domain.
    pub(crate) fn saturation_consts(&self) -> TokenStream {
        let el = &self.el;
        let Some(hulls) = &self.saturation
        else {
            return quote! {
                const FLOOR: #el = #el::MIN;
                const CEILING: #el = #el::MAX;
            };
        };
        return by_width_grouped(self.hull_ends(hulls))
            .into_iter()
            .map(|(cfg, (lo, hi))| {
                let lo = self.extreme_tokens(lo);
                let hi = self.extreme_tokens(hi);
                return quote! {
                    #cfg
                    const FLOOR: #el = #lo;
                    #cfg
                    const CEILING: #el = #hi;
                };
            })
            .collect();
    }

    /// `value` clamped into `hulls`, the domain's hull at each pointer
    /// width.
    pub(crate) fn clamped_into(
        &self,
        hulls: &[(Int, Int); Width::COUNT],
        value: TokenStream,
    ) -> TokenStream {
        let clamps = by_width_grouped(self.hull_ends(hulls)).into_iter().map(
            |(cfg, ends)| {
                let clamp = self.clamp_statement(ends);
                return quote! {
                    #cfg
                    #clamp
                };
            },
        );
        return quote! {
            {
                let __raw = #value;
                #(#clamps)*
                __raw
            }
        };
    }

    /// The ends of `hulls` at each pointer width, as the raw type spells
    /// them there.
    fn hull_ends(
        &self,
        hulls: &[(Int, Int); Width::COUNT],
    ) -> [(Extreme, Extreme); Width::COUNT] {
        let repr = self.repr();
        return Width::ALL.map(|width| {
            let (lo, hi) = hulls[width.index()];
            let ty = repr.at(width);
            return (Extreme::of(lo, ty), Extreme::of(hi, ty));
        });
    }

    /// `let raw = ..;`: `raw` clamped into `lo..=hi`, without the test of
    /// an end that is the raw type's own, so it stays `const`.
    fn clamp_statement(
        &self,
        (lo, hi): (Extreme, Extreme),
    ) -> TokenStream {
        let below = (lo != Extreme::Min).then(|| {
            let lo = self.extreme_tokens(lo);
            quote! {
                if __raw < #lo {
                    #lo
                }
                else
            }
        });
        let above = (hi != Extreme::Max).then(|| {
            let hi = self.extreme_tokens(hi);
            quote! {
                if __raw > #hi {
                    #hi
                }
                else
            }
        });
        return quote! {
            let __raw = #below #above {
                __raw
            };
        };
    }

    /// An extreme as `FIRST`, `MIN`, and `MAX` spell it.
    fn extreme_tokens(
        &self,
        value: Extreme,
    ) -> TokenStream {
        let el = &self.el;
        return match value {
            Extreme::Min => quote! { #el::MIN },
            Extreme::Max => quote! { #el::MAX },
            Extreme::Value(it) => {
                let magnitude = Literal::u128_unsuffixed(it.magnitude());
                match it.is_negative() {
                    true => quote! { -#magnitude },
                    false => quote! { #magnitude },
                }
            }
        };
    }

    /// Total order of two non-NaN floats `lhs` and `rhs` (`-0.0 == +0.0`).
    pub(crate) fn float_cmp() -> TokenStream {
        return quote! {
            return if __lhs < __rhs {
                ::core::cmp::Ordering::Less
            }
            else if __lhs > __rhs {
                ::core::cmp::Ordering::Greater
            }
            else {
                ::core::cmp::Ordering::Equal
            };
        };
    }

    pub(crate) fn make_fn_make_try(&self) -> TokenStream {
        let el = &self.el;
        let rejection = self.rejection();
        let is_konst = !self.ctx.cfg.validation.has_validation()
            || self.ctx.cfg.konst_validating(&[Konsts::TryMake]);
        let konst = Konst::konst(is_konst);
        let (track_caller, body) = self.try_make_body();
        return quote! {
            #[inline(always)]
            #track_caller
            pub #konst fn try_make(
                __it: #el,
            ) -> ::core::result::Result<Self, #rejection> {
                #body
            }
        };
    }

    /// `try_make(it)`'s `#[track_caller]` and body, which the runtime's
    /// `Typekin::try_construct` shares.
    pub(crate) fn try_make_body(&self) -> (Option<TokenStream>, TokenStream) {
        return self.try_make_body_by(|| {
            return self.ctx.cfg.validation.emit(&quote! { __it });
        });
    }

    /// `try_make_body`, checking `validation` in place of the type's own
    /// (`construction_by`).
    fn try_make_body_by(
        &self,
        validation: impl FnOnce() -> Validation,
    ) -> (Option<TokenStream>, TokenStream) {
        if !self.ctx.cfg.validation.has_validation() {
            let fp_or_panic = &self.ctx.fp_or_panic;
            let FnAttrs { track_caller, .. } =
                FnAttrs::of(self.validation_panics(), Output::MustUseType);
            return (
                track_caller,
                quote! {
                    return ::core::result::Result::Ok(#fp_or_panic(__it));
                },
            );
        }

        let body = self.construction_by(
            validation(),
            quote! { __it },
            Check::Validate,
            OnInvalid::Err(self.rejected(quote! { __it })),
        );
        return (self.track_rejecting_write(), body);
    }

    /// Whether any friend holds `capability`.
    fn has_friend_with(
        &self,
        capability: Capability,
    ) -> bool {
        return any_friend_has(&self.ctx.cfg.friends, capability);
    }

    /// The constructor a failure panics in (`_or_panic`): it validates and
    /// panics with the type's `Value` message, or just constructs where
    /// there is nothing to validate. Its output is fixed, so a validated
    /// type has none where a failure may not panic: `_or_err` validates
    /// instead.
    pub(crate) fn make_or_panic(&self) -> TokenStream {
        let name = self.ctx.names.get(IntegralName::OrPanic);
        return self.or_panic_fn(
            &name,
            || self.ctx.cfg.validation.emit(&quote! { __it }),
            false,
        );
    }

    /// `_or_panic`'s form, named `name`, checking `validation`: the type's
    /// own, or a `typekin` friend's, which skips what its domain implies
    /// and is `hidden`.
    pub(crate) fn or_panic_fn(
        &self,
        name: &Ident,
        validation: impl FnOnce() -> Validation,
        hidden: bool,
    ) -> TokenStream {
        let el = &self.el;
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let fails = self.ctx.cfg.validation.has_validation();
        let Some(translation) =
            translate(fails, self.ctx.cfg.wide.panic_at, true)
        else {
            return TokenStream::new();
        };
        let body = match translation {
            Translation::Unwrap => self.construction_by(
                validation(),
                quote! { __it },
                Check::Validate,
                OnInvalid::Panic(self.message(Failure::Value)),
            ),
            Translation::Pass => {
                let constructed = self.construct_self(quote! { __it });
                quote! { return #constructed; }
            }
        };
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(
            self.form_panics(false, fails, translation),
            Output::Value,
        );
        let hidden = hidden.then(|| quote! { #[doc(hidden)] });
        return quote! {
            #hidden
            #must_use
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(__it: #el) -> Self {
                #body
            }
        };
    }

    /// `_try_make`: a friend's raw value, validated, its rejection reported
    /// as `try_make` reports it (the raw value, or `error = Name`), for the
    /// `Make::try_make` beside a `make` that panics on it. Only where
    /// validation panics (without `checked`) and a friend constructs.
    pub(crate) fn make_try_make_friend(&self) -> TokenStream {
        if self.fixed_form().is_none()
            || !self.has_friend_with(Capability::Make)
        {
            return TokenStream::new();
        }
        let name = self.ctx.names.get(IntegralName::TryMakeFriendFn);
        return self.try_make_friend_fn(
            &name,
            || self.ctx.cfg.validation.emit(&quote! { __it }),
            false,
        );
    }

    /// `_try_make`'s form, named `name`, checking `validation`, `hidden`
    /// as `or_panic_fn`'s.
    pub(crate) fn try_make_friend_fn(
        &self,
        name: &Ident,
        validation: impl FnOnce() -> Validation,
        hidden: bool,
    ) -> TokenStream {
        let el = &self.el;
        let rejection = self.rejection();
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let (track_caller, body) = self.try_make_body_by(validation);
        let hidden = hidden.then(|| quote! { #[doc(hidden)] });
        return quote! {
            #hidden
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(
                __it: #el,
            ) -> ::core::result::Result<Self, #rejection> {
                #body
            }
        };
    }

    /// `_or_err`: an operation's `Option` of a raw result, validated. Its
    /// error is `Some(raw)` for an invalid result and `None` when there is
    /// none (`error = Name`: `Invalid(raw)` and `Arithmetic`). Only emitted
    /// where a failing operator passes its `Result` on.
    pub(crate) fn make_or_err(&self) -> TokenStream {
        let name = self.ctx.names.get(IntegralName::OrErr);
        return self.or_err_fn(
            &name,
            || self.ctx.cfg.validation.emit(&quote! { __it }),
            false,
        );
    }

    /// `_or_err`'s form, named `name`, checking `validation`, `hidden` as
    /// `or_panic_fn`'s; none where failures are not passed on.
    pub(crate) fn or_err_fn(
        &self,
        name: &Ident,
        validation: impl FnOnce() -> Validation,
        hidden: bool,
    ) -> TokenStream {
        let Some(failure) = &self.ctx.failure
        else {
            return TokenStream::new();
        };
        let el = &self.el;
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let none = self.no_result();
        let invalid = match &self.ctx.error {
            Some(error) => quote! { #error::Invalid(__it) },
            None => quote! { ::core::option::Option::Some(__it) },
        };
        let body = self.construction_by(
            validation(),
            quote! { __it },
            Check::Validate,
            OnInvalid::Err(invalid),
        );
        let track_caller = self.track_rejecting_write();
        let hidden = hidden.then(|| quote! { #[doc(hidden)] });
        return quote! {
            #hidden
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(
                __it: ::core::option::Option<#el>,
            ) -> ::core::result::Result<Self, #failure> {
                let ::core::option::Option::Some(__it) = __it
                else {
                    return ::core::result::Result::Err(#none);
                };
                #body
            }
        };
    }

    /// The constructor of results a closure proof, or saturation into the
    /// domain, shows valid (`_proven`).
    pub(crate) fn make_proven(&self) -> TokenStream {
        if !self.has_proven() {
            return TokenStream::new();
        }

        return self.debug_checked_constructor(
            &self.ctx.names.get(IntegralName::ProvenFn),
            "typekin closure proof violated",
            quote! {
                /// Builds a result that an expansion-time closure proof
                /// shows valid; debug builds still check it.
            },
            true,
        );
    }

    /// A version's API (ADR 0017): `CURRENT`, built without a check (it
    /// lies in `supported` at every pointer width, checked at expansion),
    /// `SUPPORTED` as written, `is_supported`, and `require_supported`,
    /// which returns `Maker::unsupported_error` with the version found.
    pub(crate) fn make_version(&self) -> TokenStream {
        let Some(version) = &self.ctx.cfg.version
        else {
            return TokenStream::new();
        };
        let repr = self.repr();
        let values = version.current();
        let current = self.per_width_self_const(
            &self.ctx.names.get(IntegralName::CurrentConst),
            " The version this build writes.",
            Width::ALL.map(|width| {
                return Some(Extreme::of(
                    values[width.index()],
                    repr.at(width),
                ));
            }),
        );
        let text = version.supported_text();
        let supported = self.ctx.names.get(IntegralName::SupportedConst);
        let is_supported = self.ctx.names.get(IntegralName::IsSupportedFn);
        let require = self.ctx.names.get(IntegralName::RequireSupportedFn);
        let error = self.ctx.names.get(IntegralName::Unsupported);
        let condition = version.supported().emit(&quote! { __value });
        let raw = &self.ctx.self_raw;
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        let is_doc = format!(
            " Whether this build reads this version: whether it lies in \
            `{text}`."
        );
        let require_doc = format!(
            " This version where this build reads it (it lies in `{text}`), \
            else the error carrying it."
        );
        return quote! {
            #current

            /// The versions this build reads, as written.
            pub const #supported: &'static ::core::primitive::str = #text;

            #[doc = #is_doc]
            #[must_use]
            #[inline(always)]
            pub #konst fn #is_supported(self) -> ::core::primitive::bool {
                let __value = #raw;
                return #condition;
            }

            #[doc = #require_doc]
            #[inline(always)]
            pub #konst fn #require(
                self,
            ) -> ::core::result::Result<Self, #error> {
                let __value = #raw;
                if #condition {
                    return ::core::result::Result::Ok(self);
                }
                return ::core::result::Result::Err(#error(__value));
            }
        };
    }
}
