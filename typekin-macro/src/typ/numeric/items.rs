//! The methods of an integer or float type: `of`, `raw`, `try_make`, `next`,
//! `make_clamped` and so on, and the private helpers behind them.
//!
//! Methods copied from the primitive, such as `count_ones`, are in `forward`.
//! Trait impls are in `impls`.

use proc_macro2::{
    Ident,
    Literal,
    Span,
    TokenStream,
};
use syn::LitInt;

use crate::domain::int_form::Opaque;
use crate::machinery::facet::base::DomainConsts;
use crate::machinery::friend::{
    Capability,
    Friend,
    any_friend_has,
};
use crate::machinery::lib::{
    CLAMP_VIOLATED,
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
};
use crate::machinery::quote::{
    generated,
    quote,
    quote_into,
};
use crate::machinery::values::{
    Int,
    IntTy,
    N,
    Num,
    Width,
    by_width_grouped,
    pointer_width_cfg,
};
use crate::typ::numeric::cast;
use crate::typ::numeric::cfg::{
    Translation,
    translate,
};
use crate::typ::numeric::compute::{
    OpRef,
    Placement,
};
use crate::typ::numeric::flags::{
    NumericFlag,
    NumericName,
};
use crate::typ::numeric::forward::Site;
use crate::typ::numeric::maker::Maker;
use crate::typ::numeric::storage::int_literal;

/// The sizes that a value can be split into, such as the four `u8` of a `u32`.
const BIT_PARTS: [N; 4] = [
    N::U008,
    N::U016,
    N::U032,
    N::U064,
];

/// A smallest or largest value, as it is written in the generated code. The
/// ends of the primitive are written as `MIN` and `MAX`, because `usize::MAX`
/// differs between targets.
#[derive(Clone, Copy, PartialEq)]
enum Extreme {
    Min,
    Max,
    Value(Int),
}

impl Extreme {
    /// How to write `value` for a primitive with the range `ty`.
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

/// The doc line of `make_clamped`.
pub(crate) const CLAMPED_DOC: &str = " Clamps the value to the type's domain.";

/// What `saturating_next` and `checked_next` return if there is no next value.
#[derive(Clone, Copy)]
pub(crate) enum Miss {
    /// `saturating_next` returns the value itself.
    Saturate,
    /// `checked_next` returns `None`.
    Check,
}

impl Miss {
    /// What to do if the next number is not in the domain.
    fn invalid(self) -> OnInvalid {
        return match self {
            Self::Saturate => OnInvalid::Else(quote! { self }),
            Self::Check => OnInvalid::None,
        };
    }

    /// Returns the next value, `constructed`.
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

    /// The return type, and what to return if there is no next value.
    fn parts(self) -> (TokenStream, TokenStream) {
        return match self {
            Self::Saturate => (quote! { Self }, quote! { self }),
            Self::Check => (
                quote! { ::core::option::Option<Self> },
                quote! { ::core::option::Option::None },
            ),
        };
    }
}

impl Maker {
    /// The return type of a method that gives a `Self`. It is a `Result` if the
    /// method can fail and `checked` reports that.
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

    /// The methods that split the value into smaller parts. Only unsigned types
    /// have them, and only if they are larger than a `u8`.
    pub(crate) fn ekran_bit_access_items(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(NumericFlag::BitAccess) {
            return TokenStream::new();
        }

        let mut parts = TokenStream::new();
        for part in BIT_PARTS {
            self.bit_access_parts(part, &mut parts);
        }
        if parts.is_empty() {
            return parts;
        }
        let ty = &self.ctx.ty;
        let impl_generics = &self.ctx.impl_generics;
        let where_clause = &self.ctx.where_clause;
        return quote! {
            impl #impl_generics #ty #where_clause {
                #parts
            }
        };
    }

    /// One method per part of the size `part`, from the lowest bits to the
    /// highest. A `usize` has fewer parts on some targets, so those methods get
    /// a `cfg`.
    fn bit_access_parts(
        &self,
        part: N,
        out: &mut TokenStream,
    ) {
        let raw_fn = &self.ctx.raw_fn;
        let el = &self.el;
        let repr = self.repr();
        let size = |it: N, width| it.bits_for_pointer_width(width) as usize;
        let bits = size(part, Width::W64);
        let ty = part;
        let shift = Literal::usize_unsuffixed(bits);
        let mask = LitInt::new(
            &format!("0x{}", "F".repeat(bits / 4)),
            Span::call_site(),
        );
        for i in 0..size(repr, Width::W64) / bits {
            let Some(cfg) = pointer_width_cfg(|width| {
                return size(repr, width) >= bits * (i + 1);
            })
            else {
                continue;
            };
            let name = self.ctx.names.get(NumericName::BitPart(part, i));
            quote_into! { out =>
                #cfg
                #[must_use]
                #[inline(always)]
                pub const fn #name(self) -> #ty {
                    return ((#raw_fn(self) >> (#shift * #i)) & (#mask as #el)) as #ty;
                }
            };
        }
    }

    /// `of` and `try_of`, which make the type from a friend.
    ///
    /// `try_of` takes every `Make` friend and returns an error for an invalid
    /// value. `of` panics instead. Under `checked` nothing may panic, so there
    /// `of` takes only `Within` friends, whose values are always valid.
    pub(crate) fn make_fn_conv_of(&self) -> TokenStream {
        if self.ctx.cfg.without_of {
            return TokenStream::new();
        }

        let of = match self.fixed_form() {
            Some(_) => Some(Capability::Make),
            None => any_friend_has(&self.ctx.cfg.friends, Capability::Within)
                .then_some(Capability::Within),
        };
        let of = of.map(|capability| {
            return self.fn_conv_of(
                capability,
                &self.ctx.names.get(NumericName::OfFn),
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

    /// A function that makes the type from every friend with `capability`:
    /// `of`, or `rescale` for `Rescale` friends. `panics` says whether it can
    /// panic.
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
        let parameter = generated("__T");
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(panics, Output::Value);

        return quote! {
            #docs
            #must_use
            #[inline(always)]
            #track_caller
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

    /// `try_of`: like `of`, but returns an error for an invalid value. The
    /// error is the value itself, or the enum of `error = Name`. If the value
    /// of a friend may not fit into the primitive and there is no enum, each
    /// friend has its own error type: `Some(raw)` is an invalid value, and
    /// `None` means that it doesn't fit.
    fn fn_conv_try_of(&self) -> TokenStream {
        let ty = &self.ctx.ty;
        let is_konst = self.konst_of();
        let konst = Konst::konst(is_konst);
        let what = self.ctx.friends.try_bound();
        let parameter = generated("__T");
        let differs = self.ctx.error.is_none() && self.narrows();
        let (required, rejection) = match differs {
            true => (what.clone(), quote! { <#parameter as #what>::Rejection }),
            false => {
                let rejection = self.rejection();
                let friends = &self.ctx.friends;
                (friends.try_bound_rejecting(&rejection), rejection)
            }
        };
        let bound = Konst::bound(is_konst, required);
        let fn_try_of = self.ctx.names.get(NumericName::TryOfFn);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(self.try_of_panics(), Output::MustUseType);
        return quote! {
            #[inline(always)]
            #track_caller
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

    /// `make`: makes the type from its primitive. Only a type without
    /// validation has it, because it can't fail then. It is always `const`,
    /// while `of` needs a friend trait and so a nightly compiler for that.
    pub(crate) fn make_fn_make(&self) -> TokenStream {
        if !self.makes_raw() {
            return TokenStream::new();
        }

        let ty = &self.ctx.ty;
        let el = &self.el;
        let fn_make = self.ctx.names.get(NumericName::MakeFn);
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

    /// Whether the type has `make`, and with it the facet crate's `Construct`.
    pub(crate) fn makes_raw(&self) -> bool {
        let el_makes = self
            .ctx
            .cfg
            .friends
            .get(&Friend::from(self.el))
            .is_some_and(|it| it.has(Capability::Make));
        return el_makes && !self.ctx.cfg.validation.has_validation();
    }

    /// The body of `make`, and its `#[track_caller]`. The facet crate's
    /// `Construct` uses the same one.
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

    /// `raw`: the value as its primitive. Every type has it under this name,
    /// and it is always `const`, so other generated code can rely on it.
    pub(crate) fn make_fn_raw(&self) -> TokenStream {
        let el = &self.el;
        let raw = self.self_raw();
        let name = self.ctx.names.get(NumericName::RawFn);
        return quote! {
            #[must_use]
            #[inline(always)]
            pub const fn #name(self) -> #el {
                return #raw;
            }
        };
    }

    /// `into_u32` and so on, for every primitive that can hold all values of
    /// the type.
    pub(crate) fn make_fn_conv_into(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        if cfg.const_facet() || !cfg.flags.has(NumericFlag::Into) {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let mut methods = TokenStream::new();
        for (target, cfg) in self.cast_targets(true) {
            let conv = self.ctx.names.get(NumericName::Into(target));
            quote_into! { &mut methods =>
                #cfg
                #[must_use]
                #[inline(always)]
                pub const fn #conv(self) -> #target {
                    return #raw_fn(self) as #target;
                }
            };
        }
        return methods;
    }

    /// `map` and `try_map`, which apply a function to the raw value and check
    /// the result. Under `checked` there is only `try_map`. With `external`,
    /// both come from the facet crate.
    pub(crate) fn make_map(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(NumericFlag::Map) {
            return TokenStream::new();
        }

        let facet = self.ctx.cfg.facet().is_some();
        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Map]);
        let konst = Konst::konst(is_konst);
        let bound =
            Konst::bound(is_konst, quote! { ::core::ops::FnOnce(#el) -> #el });
        let callback = generated("__F");
        let map = self.fixed_form().filter(|_| !facet).map(|_| {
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
        let try_map = (!facet).then(|| {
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

    /// Whether the facet crate provides `map`: only if the type may panic.
    pub(crate) fn facet_map(&self) -> bool {
        return self.fixed_form().is_some();
    }

    /// `try_into_u32` and so on, for the primitives that can hold every value.
    /// These always return `Ok`.
    pub(crate) fn make_fn_conv_try_into_lossless(&self) -> TokenStream {
        if !self.ctx.cfg.inherent_try_into() {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let mut methods = TokenStream::new();
        for (target, cfg) in self.cast_targets(true) {
            let conv = self.ctx.names.get(NumericName::TryInto(target));
            quote_into! { &mut methods =>
                #cfg
                #[inline(always)]
                pub const fn #conv(self) -> ::core::result::Result<#target, ()> {
                    return ::core::result::Result::Ok(
                        #raw_fn(self) as #target
                    );
                }
            };
        }
        return methods;
    }

    /// `try_into_u8` and so on, for the primitives that can't hold every value.
    /// They return an error if the value doesn't fit.
    pub(crate) fn make_fn_conv_try_into_lossy(&self) -> TokenStream {
        if !self.ctx.cfg.inherent_try_into() {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let mut methods = TokenStream::new();
        for (target, cfg) in self.cast_targets(false) {
            let name = self.ctx.names.get(NumericName::TryInto(target));
            let bodies = cast::lossy_bodies(self.el, target, cfg, |width| {
                return self.casts.has(target, width);
            });
            for (cfg, body) in bodies {
                quote_into! { &mut methods =>
                    #cfg
                    #[inline(always)]
                    pub const fn #name(self) -> ::core::result::Result<#target, ()> {
                        let __r = #raw_fn(self);
                        #body
                    }
                };
            }
        }
        return methods;
    }

    /// `precedes`, for sequence numbers that start again at 0. A number comes
    /// before another one if the way forward to it is shorter than half of all
    /// numbers. So 250 precedes 3 in a `u8`.
    pub(crate) fn make_precedes(&self) -> TokenStream {
        if !self.ctx.cfg.overlay.emits_precedes() {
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

    /// `FIRST`: the smallest valid value. It needs no check, because it was
    /// calculated from the domain.
    pub(crate) fn make_first(&self) -> syn::Result<TokenStream> {
        if !self.ctx.cfg.flags.has(NumericFlag::First) {
            return Ok(TokenStream::new());
        }

        let lowest = match self.extremes() {
            Ok(extremes) => extremes.map(|it| it.map(|(lowest, _)| lowest)),
            Err(why) => return self.first_error(&why),
        };
        let name = self.ctx.names.get(NumericName::FirstConst);
        return Ok(self.per_width_self_const(&name, lowest));
    }

    /// The smallest and the largest valid value at each pointer width. `None`
    /// if no value is valid, `Err` if the domain can't be described as ranges.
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

    /// A constant called `name`. It gets a `cfg` where its value depends on the
    /// pointer width.
    fn per_width_self_const(
        &self,
        name: &Ident,
        values: [Option<Extreme>; Width::COUNT],
    ) -> TokenStream {
        return by_width_grouped(values)
            .into_iter()
            .filter_map(|(cfg, value)| {
                let raw = self.extreme_tokens(value?);
                let constructed = self.construct_self(raw);
                return Some(quote! {
                    #cfg
                    pub const #name: Self = #constructed;
                });
            })
            .collect::<TokenStream>();
    }

    /// The error if `FIRST` can't be calculated. It points at your function, or
    /// else at the domain.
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

    /// The smallest and the largest valid value, for `DOMAIN.min()` and
    /// `DOMAIN.max()`. `None` if they are not known, for example because of
    /// your own functions.
    pub(crate) fn domain_consts(&self) -> Option<DomainConsts> {
        if !self.ctx.cfg.validation.callbacks.is_empty() {
            return None;
        }
        return match self.el {
            Num::Int(_) => {
                Some(DomainConsts::new(self.extremes().ok()?, |value| {
                    self.construct_self(self.extreme_tokens(value))
                }))
            }
            Num::Float(_) => self.float_bounds().ok(),
        };
    }

    /// The call that publishes the domain as you wrote it (ADR 0023).
    pub(crate) fn domain_dsl(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        let dsl = cfg.domain_dsl.clone();
        let dsl = dsl.unwrap_or_else(|| cfg.validation.domain_dsl());
        return quote! { .with_domain_dsl(#dsl) };
    }

    /// `next`, `saturating_next` and `checked_next`, unless the facet crate
    /// provides them.
    pub(crate) fn make_counter(&self) -> TokenStream {
        let cfg = &self.ctx.cfg;
        match self.counter_placement(Site::Inherent) {
            Placement::Inline => {}
            Placement::FacetDefault | Placement::FacetOverride => {
                return TokenStream::new();
            }
        }
        let names = &self.ctx.names;
        let next = cfg.flags.has(NumericFlag::FnNext).then(|| {
            let name = names.get(NumericName::NextFn);
            return self.next_tokens(&name, Site::Inherent);
        });
        let saturating =
            cfg.flags.has(NumericFlag::FnSaturatingNext).then(|| {
                let name = names.get(NumericName::SaturatingNextFn);
                return self.bounded_next_tokens(
                    &name,
                    Site::Inherent,
                    Miss::Saturate,
                );
            });
        let checked = cfg.flags.has(NumericFlag::FnCheckedNext).then(|| {
            let name = names.get(NumericName::CheckedNextFn);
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

    /// `next`: the value plus 1. It fails if that is not valid: by a panic, or
    /// by a `Result` under `checked`.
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
        let doc = self
            .proof_doc(self.ctx.cfg.validation.has_validation() && !body.fails);
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        let raw_fn = &self.ctx.raw_fn;
        let el = &self.el;
        let expression = &body.tokens;
        let result = self.constructed(body.fails, translation, quote! { __it });
        return quote! {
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

    /// `saturating_next` or `checked_next`. They never panic: if there is no
    /// next value, they return what `miss` says.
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
        let doc = self
            .proof_doc(self.ctx.cfg.validation.has_validation() && !body.fails);
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
        let (visibility, konst, must_use) = site.decorations(konst, must_use);
        // Read the field directly: `saturating_next` may still have to return
        // `self`.
        let lhs = match miss {
            Miss::Saturate => self.self_raw(),
            Miss::Check => {
                let raw_fn = &self.ctx.raw_fn;
                quote! { #raw_fn(self) }
            }
        };
        let el = &self.el;
        let expression = &body.tokens;
        let (output, missed) = miss.parts();
        return quote! {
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

    /// `make_clamped`: makes the type from its primitive. An invalid value
    /// becomes the nearest valid one. Only a domain that is a single range has
    /// it.
    pub(crate) fn make_make_clamped(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(NumericFlag::FnMakeClamped) {
            return TokenStream::new();
        }
        let made = match self.el {
            Num::Int(_) => self.int_make_clamped(),
            Num::Float(_) => self.float_make_clamped(),
        };
        return made.unwrap_or_default();
    }

    /// `from_f64_clamped`: rounds a float to the nearest integer, a half away
    /// from zero, and then clamps it like `make_clamped`. Only NaN gives
    /// `None`.
    pub(crate) fn make_from_f64_clamped(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(NumericFlag::FnFromF64Clamped) {
            return TokenStream::new();
        }
        let made = self.clamp_hulls().map(|hulls| {
            return self.clamped_items(&hulls, |clamp, construct| {
                let el = &self.el;
                let f64 = quote! { ::core::primitive::f64 };
                let name = self.ctx.names.get(NumericName::FromF64ClampedFn);
                let FnAttrs {
                    must_use,
                    track_caller,
                } = FnAttrs::of(self.storage.write_panics(), Output::Value);
                let konst =
                    Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
                let doc = " Rounds half away from zero, then clamps to the \
                           type's domain. Returns `None` only for NaN.";
                // Up to 2^52, `i64` holds the whole part exactly. Beyond that,
                // every `f64` is a whole number anyway.
                quote! {
                    #[doc = #doc]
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

    /// `make_clamped` for an integer.
    fn int_make_clamped(&self) -> Option<TokenStream> {
        let hulls = self.clamp_hulls()?;
        return Some(self.clamped_items(
            &hulls,
            |clamp, construct| {
                let el = &self.el;
                let name = self.ctx.names.get(NumericName::MakeClampedFn);
                let FnAttrs {
                    must_use,
                    track_caller,
                } = FnAttrs::of(self.storage.write_panics(), Output::Value);
                let konst =
                    Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Value]));
                quote! {
                    #[doc = #CLAMPED_DOC]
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

    /// The range to clamp to at each pointer width. `None` if there is no
    /// domain, or if it is not a single range.
    fn clamp_hulls(&self) -> Option<[(Int, Int); Width::COUNT]> {
        if !self.ctx.cfg.validation.has_validation() {
            return None;
        }
        return self.interval_hulls().ok();
    }

    /// Writes `item` once for each different range, with a `cfg` if the ranges
    /// depend on the pointer width. It gets the code that clamps the raw value
    /// and the code that makes the type from it. `optional` wraps the result in
    /// `Some`.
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

    /// Limits the result of a saturating operation to the domain (ADR 0016).
    /// Without a domain, the primitive's own limits are enough.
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

    /// The limits of saturating arithmetic, as constants for the facet crate
    /// (ADR 0038).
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

    /// `value`, limited to the range in `hulls`.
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

    /// Both ends of each range, as they are written in the generated code.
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

    /// The code that limits the raw value to `lo..=hi`. An end that is the end
    /// of the primitive needs no comparison.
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

    /// How `value` is written in the generated code.
    fn extreme_tokens(
        &self,
        value: Extreme,
    ) -> TokenStream {
        let el = &self.el;
        return match value {
            Extreme::Min => quote! { #el::MIN },
            Extreme::Max => quote! { #el::MAX },
            Extreme::Value(it) => int_literal(it),
        };
    }

    /// `is_valid`: whether a raw value is valid. Larger checks are not repeated
    /// in every constructor; they call this instead.
    pub(crate) fn make_is_valid(&self) -> TokenStream {
        if !self.ctx.cfg.validation.has_validation() {
            return TokenStream::new();
        }
        let name = self.ctx.names.get(NumericName::IsValidFn);
        let el = &self.el;
        let validation = &self.validation();
        let konst = Konst::konst(self.is_valid_konst());
        let FnAttrs { must_use, .. } = FnAttrs::of(false, Output::Value);
        return quote! {
            #must_use
            #[inline(always)]
            #konst fn #name(__value: #el) -> ::core::primitive::bool {
                return #validation;
            }
        };
    }

    /// Whether `is_valid` is `const`. A float's domain can call functions that
    /// are not `const`, such as `sqrt`. So for floats it is `const` only if
    /// something else needs that.
    pub(crate) fn is_valid_konst(&self) -> bool {
        let cfg = &self.ctx.cfg;
        return match self.el {
            Num::Int(_) => self.validation_konst(),
            Num::Float(_) => {
                cfg.try_make_konst() || cfg.helper_konst() || self.has_proven()
            }
        };
    }

    /// `try_make`: makes the type from its primitive, or returns an error if
    /// the value is not valid.
    pub(crate) fn make_fn_make_try(&self) -> TokenStream {
        let el = &self.el;
        let rejection = self.rejection();
        let konst = Konst::konst(self.ctx.cfg.try_make_konst());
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

    /// The body of `try_make`, and its `#[track_caller]`. The facet crate's
    /// `try_construct` uses the same one.
    pub(crate) fn try_make_body(&self) -> (Option<TokenStream>, TokenStream) {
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

        let body = self.construction(
            quote! { __it },
            Check::Validate,
            OnInvalid::Err(self.rejected(quote! { __it })),
        );
        return (self.track_rejecting_write(), body);
    }

    /// `or_panic`: makes the type and panics if the value is not valid. Under
    /// `checked`, a type with validation has `or_err` instead.
    pub(crate) fn make_or_panic(&self) -> TokenStream {
        let el = &self.el;
        let name = self.ctx.names.get(NumericName::OrPanic);
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let fails = self.ctx.cfg.validation.has_validation();
        let Some(translation) =
            translate(fails, self.ctx.cfg.wide.panic_at, true)
        else {
            return TokenStream::new();
        };
        let body = match translation {
            Translation::Unwrap => self.construction(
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
        return quote! {
            #must_use
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(__it: #el) -> Self {
                #body
            }
        };
    }

    /// `try_make_friend`: checks the value of a friend and reports an invalid
    /// one like `try_make`. Written only if some friend needs it.
    pub(crate) fn make_try_make_friend(
        &self,
        needed: bool,
    ) -> TokenStream {
        if !needed {
            return TokenStream::new();
        }
        let el = &self.el;
        let name = self.ctx.names.get(NumericName::TryMakeFriendFn);
        let rejection = self.rejection();
        let konst = Konst::konst(self.ctx.cfg.konst_for(&[Konsts::Friendship]));
        let (track_caller, body) = self.try_make_body();
        return quote! {
            #[inline(always)]
            #track_caller
            pub(self) #konst fn #name(
                __it: #el,
            ) -> ::core::result::Result<Self, #rejection> {
                #body
            }
        };
    }

    /// `or_err`: makes the type from the result of an operation, for types
    /// under `checked`. The error says whether the result was not valid
    /// (`Some(raw)`) or whether there was none, such as after an overflow
    /// (`None`). With `error = Name` it is that enum.
    pub(crate) fn make_or_err(&self) -> TokenStream {
        let Some(failure) = &self.ctx.failure
        else {
            return TokenStream::new();
        };
        let el = &self.el;
        let name = self.ctx.names.get(NumericName::OrErr);
        let konst = Konst::konst(self.ctx.cfg.helper_konst());
        let none = self.no_result();
        let invalid = match &self.ctx.error {
            Some(error) => quote! { #error::Invalid(__it) },
            None => quote! { ::core::option::Option::Some(__it) },
        };
        let body = self.construction(
            quote! { __it },
            Check::Validate,
            OnInvalid::Err(invalid),
        );
        let track_caller = self.track_rejecting_write();
        return quote! {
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

    /// `proven`: makes the type from a result that is known to be valid. Only
    /// debug builds check it.
    pub(crate) fn make_proven(&self) -> TokenStream {
        if !self.has_proven() {
            return TokenStream::new();
        }

        return self.debug_checked_constructor(
            &self.ctx.names.get(NumericName::ProvenFn),
            "typekin closure proof violated",
            true,
        );
    }
}
