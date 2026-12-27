//! The trait impls of an integer or float type: `Debug`, `Display`, `FromStr`,
//! `Default`, `Hash`, the comparisons, the operators, `From` for primitives,
//! Serde and `Step`.
//!
//! What an operator calculates is decided in `compute`. The code for each
//! right-hand side is in `friend`.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use syn::ext::IdentExt as _;
use syn::parse_quote;
use syn::spanned::Spanned as _;

use crate::typ::float::maker::explicit_float_order;
use crate::typ::integral::cfg::{
    Kind,
    Translation,
    translate,
};
use crate::typ::integral::compute::{
    Body,
    OpRef,
    Placement,
    arithmetic_panics,
};
use crate::typ::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::typ::integral::forward::{
    CheckedItems,
    OptionHelpers,
    Site,
    map_some,
};
use crate::typ::integral::items::Miss;
use crate::typ::integral::maker::Maker;
use crate::typ::integral::overlay::Slot;
use crate::zmachinery::facet::base::{
    BaseParts,
    Conversions,
};
use crate::zmachinery::facet::rows::MathOps;
use crate::zmachinery::friend::{
    Capability,
    assert_copy,
    primitive,
};
use crate::zmachinery::lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
};
use crate::zmachinery::quote::{
    generated,
    lifetime,
    quote,
    quote_into,
};
use crate::zmachinery::values::{
    Int,
    Num,
    OPS,
    OpKind,
    OpSpec,
    Width,
    pointer_width_cfg,
};

/// An operator such as `+`, or its assignment `+=`, for one right-hand side.
#[derive(Clone, Copy)]
pub(crate) struct SlotForm {
    /// What happens if the calculation fails: panic, or return a `Result`.
    pub(crate) translation: Translation,
    /// Whether it can panic, in the calculation or because of `translation`.
    pub(crate) panics: bool,
}

/// The operator, and its assignment if there is one. `+=` can't return a
/// `Result`, so it is missing if `+` returns one.
struct SlotForms {
    value: SlotForm,
    assign: Option<SlotForm>,
}

/// What the operator impl of a type looks like from the outside. With the facet
/// crate, all right-hand sides share one impl.
pub(crate) struct RhsForms {
    pub(crate) output: TokenStream,
    pub(crate) panics: bool,
    pub(crate) assign: Option<bool>,
    pub(crate) doc: TokenStream,
}

/// The formatting traits of an integer, in the order they are written.
const FMT_TRAITS: [(IntegralFlag, &str); 5] = [
    (IntegralFlag::Display, "Display"),
    (IntegralFlag::FmtBinary, "Binary"),
    (IntegralFlag::FmtOctal, "Octal"),
    (IntegralFlag::FmtHexLower, "LowerHex"),
    (IntegralFlag::FmtHexUpper, "UpperHex"),
];

/// The `cfg` of an impl (empty if it always applies), and its methods.
type Gated = (TokenStream, TokenStream);

impl Maker {
    /// The formatting traits of an integer.
    pub(crate) fn make_fmt(&self) -> TokenStream {
        return self.make_fmt_traits(&FMT_TRAITS);
    }

    /// Writes the trait `path(R)` for each `Rel` friend `R`. `forms` gives the
    /// methods. It gets the friend and the code that reads its raw value.
    ///
    /// There is one impl per friend, not one for all of them. So you can still
    /// write your own comparison with another type (ADR 0020).
    ///
    /// Each impl requires the friend to be `Copy`. Without that, the compiler
    /// would complain about moving out of a reference, instead of saying that
    /// `Copy` is missing.
    fn impl_rel_friends(
        &self,
        is_konst: bool,
        path: impl Fn(&TokenStream) -> TokenStream,
        forms: impl Fn(&TokenStream, &TokenStream) -> Vec<Gated>,
    ) -> TokenStream {
        let seal = self.ctx.friends.seal_with_arguments();
        let conversion = self.ctx.friends.conversion();
        let bound = Konst::bound(is_konst, seal.clone());
        let mut stream = TokenStream::new();
        for friend in &self.ctx.cfg.friends {
            if !friend.has(Capability::Rel) {
                continue;
            }
            let friend_ty = friend.ty_tokens();
            let rhs_ty =
                self.target.external_type(&parse_quote! { #friend_ty });
            let raw = quote! { <#rhs_ty as #seal>::#conversion(*__rhs) };
            let generic = self.target.has_generics()
                && self.target.uses_generic_names(rhs_ty.clone());
            let predicate: syn::WherePredicate = match generic {
                true => parse_quote! {
                    #rhs_ty: #bound + ::core::marker::Copy
                },
                false => parse_quote! { #rhs_ty: ::core::marker::Copy },
            };
            for (cfg, body) in forms(&rhs_ty, &raw) {
                stream.extend(cfg);
                self.append_trait_with(
                    is_konst,
                    &[],
                    std::slice::from_ref(&predicate),
                    path(&rhs_ty),
                    body,
                    &mut stream,
                );
            }
        }
        return stream;
    }

    /// The range of a type with the `step` overlay, at each pointer width. The
    /// domain must be a single range, because then every number between two
    /// valid ones is valid too. Anything else stops the build. `None` if there
    /// is nothing to check.
    pub(crate) fn plan_step(
        &self
    ) -> syn::Result<Option<[(Int, Int); Width::COUNT]>> {
        let validation = &self.ctx.cfg.validation;
        if !self.ctx.cfg.flags.has(IntegralFlag::Range)
            || !validation.has_validation()
        {
            return Ok(None);
        }
        return match self.interval_hulls() {
            Ok(hulls) => Ok(Some(hulls)),
            Err(cause) => validation.fail_at(format!(
                "the `step` overlay steps through a domain that is one \
                interval at every pointer width, but {cause}"
            )),
        };
    }

    /// `Step`, which lets you write `for it in a..b`.
    pub(crate) fn make_range(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Range) {
            return TokenStream::new();
        }
        let hulls = self.step_hulls;

        let el = &self.el;
        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Iterator]);
        let start = self.storage.extract(quote! { __start.0 });
        let end = self.storage.extract(quote! { __end.0 });
        let (Some(forward), Some(backward)) = (
            self.step_direction(true, hulls.as_ref()),
            self.step_direction(false, hulls.as_ref()),
        )
        else {
            return TokenStream::new();
        };

        return self.impl_trait(
            is_konst,
            quote! { ::core::iter::Step },
            quote! {
                #[inline(always)]
                fn steps_between(
                    __start: &Self,
                    __end: &Self,
                ) -> (::core::primitive::usize, ::core::option::Option<::core::primitive::usize>) {
                    return <#el as ::core::iter::Step>::steps_between(
                        &#start,
                        &#end,
                    );
                }

                #forward
                #backward
            },
        );
    }

    /// The three methods of `Step` for one direction, here forwards:
    ///
    /// - `forward_checked` returns `None` past the end of the domain.
    /// - `forward_overflowing` stops at the end of the domain.
    /// - `forward` fails like `+` does.
    ///
    /// `None` if a step can fail but the type may not panic.
    fn step_direction(
        &self,
        forward: bool,
        hulls: Option<&[(Int, Int); Width::COUNT]>,
    ) -> Option<TokenStream> {
        let panic_at = self.ctx.cfg.wide.panic_at;
        let direction = match forward {
            true => "forward",
            false => "backward",
        };
        let plain = format_ident!("{}", direction);
        let checked = format_ident!("{}_checked", direction);
        let overflowing = format_ident!("{}_overflowing", direction);
        let stepped = self.compute(OpRef::Step(&checked));
        let wrapped = self.compute(OpRef::Step(&overflowing));
        let fixed = self.compute(OpRef::StepOrPanic {
            direction: &plain,
            forward,
        });
        let fixed_translation = translate(fixed.fails, panic_at, true)?;
        let fixed_constructed = self.constructed(
            fixed.fails,
            fixed_translation,
            quote! { __value },
        );
        let track = |panics| FnAttrs::of(panics, Output::Unmarked).track_caller;
        let fixed_track_caller = track(self.form_panics(
            fixed.panics,
            fixed.fails,
            fixed_translation,
        ));
        let (checked_body, overflowing_body, track_caller) = match hulls {
            Some(hulls) => {
                let el = &self.el;
                let wrapped = wrapped.tokens;
                let end = match forward {
                    true => quote! { #el::MAX },
                    false => quote! { #el::MIN },
                };
                let stepped = stepped.tokens;
                let valid = self.construction(
                    quote! { __value },
                    Check::Validate,
                    OnInvalid::None,
                );
                let clamped = self.clamped_into(
                    hulls,
                    quote! {
                        if __overflowed {
                            #end
                        }
                        else {
                            __value
                        }
                    },
                );
                let built = self.construction_paired(
                    quote! { __raw },
                    quote! { __overflowed || __raw != __value },
                );
                let checked_body = quote! {
                    let ::core::option::Option::Some(__value) = #stepped
                    else {
                        return ::core::option::Option::None;
                    };
                    #valid
                };
                let overflowing_body = quote! {
                    let (__value, __overflowed) = #wrapped;
                    let __raw = #clamped;
                    #built
                };
                let panics = self.form_panics(false, true, Translation::Pass);
                (checked_body, overflowing_body, track(panics))
            }
            None => {
                let translation = translate(stepped.fails, panic_at, true)?;
                let constructed = self.constructed(
                    stepped.fails,
                    translation,
                    quote! { __value },
                );
                let panics = self.form_panics(
                    stepped.panics,
                    stepped.fails,
                    translation,
                );
                let stepped = stepped.tokens;
                let wrapped = wrapped.tokens;
                let checked_body = quote! {
                    return match #stepped {
                        ::core::option::Option::Some(__value @ _) => {
                            ::core::option::Option::Some(#constructed)
                        }
                        ::core::option::Option::None => {
                            ::core::option::Option::None
                        }
                    };
                };
                let overflowing_body = quote! {
                    let (__value, __overflowed) = #wrapped;
                    return (#constructed, __overflowed);
                };
                (checked_body, overflowing_body, track(panics))
            }
        };
        let fixed = fixed.tokens;

        return Some(quote! {
            #[inline(always)]
            #track_caller
            fn #checked(
                __start: Self,
                __count: ::core::primitive::usize,
            ) -> ::core::option::Option<Self> {
                #checked_body
            }

            #[inline(always)]
            #track_caller
            fn #overflowing(
                __start: Self,
                __count: ::core::primitive::usize,
            ) -> (Self, ::core::primitive::bool) {
                #overflowing_body
            }

            #[inline(always)]
            #fixed_track_caller
            fn #plain(
                __start: Self,
                __count: ::core::primitive::usize,
            ) -> Self {
                let __value = #fixed;
                return #fixed_constructed;
            }
        });
    }

    /// `AsRef` for the primitive. Only if the value is stored as it is, because
    /// there is nothing to borrow otherwise.
    pub(crate) fn make_as_ref(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::AsRef) {
            return TokenStream::new();
        }
        let Some(self_raw_ref) = self.storage.extract_ref(quote! { self.0 })
        else {
            return TokenStream::new();
        };

        let el = &self.el;
        let path = quote! { ::core::convert::AsRef<#el> };
        return self.impl_trait(
            false,
            path,
            quote! {
                #[inline(always)]
                fn as_ref(&self) -> &#el {
                    return #self_raw_ref;
                }
            },
        );
    }

    /// `FromStr`: reads the number and checks that it is valid. The error is
    /// `()`, or `{Type}ParseError` with `error = Name`.
    pub(crate) fn make_from_str(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::FromStr) {
            return TokenStream::new();
        }

        let el = &self.el;
        let error = match &self.ctx.error {
            Some(_) => {
                let name = self.ctx.names.get(IntegralName::ParseError);
                quote! { #name }
            }
            None => quote! { () },
        };
        let body = match self.ctx.cfg.facet.as_ref() {
            // `facet::parse` turns the error into an `Option` first. With
            // validation, that costs an extra branch even at the highest
            // optimization level (`asm_case_error`), so the code is written
            // here instead.
            Some(facet) if !self.ctx.cfg.validation.has_validation() => {
                let parse = facet.item("parse");
                quote! { return #parse::<Self>(__source).ok_or(#error); }
            }
            _ => {
                let result = self.construction(
                    quote! { __value },
                    Check::Validate,
                    OnInvalid::Err(error.clone()),
                );
                quote! {
                    let __value =
                        match <#el as ::core::str::FromStr>::from_str(__source) {
                            ::core::result::Result::Ok(__value @ _) => __value,
                            ::core::result::Result::Err(_) => {
                                return ::core::result::Result::Err(#error);
                            }
                        };

                    #result
                }
            }
        };
        let track_caller = self.track_write();
        return self.impl_trait(
            false,
            quote! { ::core::str::FromStr },
            quote! {
                type Err = #error;

                #[inline(always)]
                #track_caller
                fn from_str(
                    __source: &::core::primitive::str,
                ) -> ::core::result::Result<Self, Self::Err> {
                    #body
                }
            },
        );
    }

    /// `Serialize` writes the raw value. `Deserialize` reads it and rejects an
    /// invalid one. With `external`, the facet crate does both.
    pub(crate) fn make_serde(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Serde) {
            return TokenStream::new();
        }

        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let serializer = generated("__S");
        let deserializer = generated("__D");
        let de = lifetime("__de");
        let (serialized, deserialized, track_caller) = match self
            .ctx
            .cfg
            .facet
            .as_ref()
        {
            Some(facet) => {
                let serde = facet.item("serde");
                (
                    quote! { return #serde::serialize_raw(self, __serializer); },
                    quote! { return #serde::deserialize_raw(__deserializer); },
                    // A call of the facet crate cannot panic here.
                    None,
                )
            }
            None => {
                let head = self.ctx.messages.head(Failure::Value);
                let result = self.construction(
                    quote! { __value },
                    Check::Validate,
                    OnInvalid::Err(quote! {
                        <#deserializer::Error as ::serde::de::Error>::custom(
                            ::core::format_args!("{}{}", #head, __value),
                        )
                    }),
                );
                (
                    quote! {
                        let __value = #raw_fn(*self);
                        return <#el as ::serde::Serialize>::serialize(
                            &__value,
                            __serializer,
                        );
                    },
                    quote! {
                        let __value =
                            <#el as ::serde::Deserialize<#de>>::deserialize(
                                __deserializer,
                            )?;

                        #result
                    },
                    self.track_write(),
                )
            }
        };
        let serialize = quote! {
            #[inline(always)]
            fn serialize<#serializer>(
                &self,
                __serializer: #serializer,
            ) -> ::core::result::Result<#serializer::Ok, #serializer::Error>
            where
                #serializer: ::serde::Serializer,
            {
                #serialized
            }
        };
        let deserialize = quote! {
            #[inline(always)]
            #track_caller
            fn deserialize<#deserializer>(
                __deserializer: #deserializer,
            ) -> ::core::result::Result<Self, #deserializer::Error>
            where
                #deserializer: ::serde::Deserializer<#de>,
            {
                #deserialized
            }
        };

        let mut stream =
            self.impl_trait(false, quote! { ::serde::Serialize }, serialize);
        self.append_trait_with(
            false,
            &[parse_quote! { #de }],
            &[],
            quote! { ::serde::Deserialize<#de> },
            deserialize,
            &mut stream,
        );
        return stream;
    }

    /// `From<Percent> for u32` for every primitive that can hold all values
    /// (`safe`), and `TryFrom` for the others. That also gives the type
    /// `into()` and `try_into()`.
    pub(crate) fn make_cast_impls(
        &self,
        safe: bool,
    ) -> TokenStream {
        let (flag, konsts) = match safe {
            true => (
                IntegralFlag::Into,
                [
                    Konsts::Into,
                    Konsts::Conversion,
                ],
            ),
            false => (
                IntegralFlag::TryInto,
                [
                    Konsts::TryInto,
                    Konsts::Conversion,
                ],
            ),
        };
        if !self.ctx.cfg.flags.has(flag) {
            return TokenStream::new();
        }

        // With the facet crate, `TryFrom` calls `TryIntoPrim`. `From` is still
        // written here, because the facet crate itself uses it.
        let facet = self.ctx.cfg.facet.as_ref().filter(|_| {
            return safe || self.ctx.cfg.facet_conversions();
        });
        let is_konst = match facet {
            Some(_) => self.ctx.cfg.konst_for(&[Konsts::Facet]),
            None => self.ctx.cfg.konst_for(&konsts),
        };
        // `Self` is the primitive in these impls.
        let ty = &self.ctx.ty;
        let (impl_generics, where_clause) =
            self.target.external_header(&[], &[]);
        let konst = Konst::konst(is_konst);
        let path = match safe {
            true => quote! { ::core::convert::From<#ty> },
            false => quote! { ::core::convert::TryFrom<#ty> },
        };
        let provider = match facet {
            Some(facet) if !safe => facet.item("TryIntoPrim"),
            _ => quote! { <#ty> },
        };
        let mut stream = TokenStream::new();
        for (target, cfg) in self.cast_targets(safe) {
            let body = match (safe, facet) {
                (true, Some(_)) => {
                    let raw = self.ctx.names.get(IntegralName::RawFn);
                    quote! {
                        #[inline(always)]
                        fn from(__value: #ty) -> Self {
                            return __value.#raw() as Self;
                        }
                    }
                }
                (true, None) => {
                    let conv = self.ctx.names.get(IntegralName::Into(target));
                    quote! {
                        #[inline(always)]
                        fn from(__value: #ty) -> Self {
                            return <#ty>::#conv(__value);
                        }
                    }
                }
                (false, _) => {
                    let conv =
                        self.ctx.names.get(IntegralName::TryInto(target));
                    quote! {
                        type Error = ();

                        #[inline(always)]
                        fn try_from(
                            __value: #ty,
                        ) -> ::core::result::Result<Self, Self::Error> {
                            return #provider::#conv(__value);
                        }
                    }
                }
            };
            quote_into! { &mut stream =>
                #cfg
                #konst impl #impl_generics #path for #target #where_clause {
                    #body
                }
            };
        }
        return stream;
    }

    /// `Debug`, such as `Percent(5)`.
    pub(crate) fn make_debug(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Debug) {
            return TokenStream::new();
        }

        let self_raw = self.self_raw();
        let name = self.target.ident.unraw().to_string();
        return self.impl_trait(
            false,
            quote! { ::core::fmt::Debug },
            quote! {
                #[inline(always)]
                fn fmt(
                    &self,
                    __f: &mut ::core::fmt::Formatter<'_>,
                ) -> ::core::fmt::Result {
                    return __f
                        .debug_tuple(#name)
                        .field(&#self_raw)
                        .finish();
                }
            },
        );
    }

    /// `Default`, with the default of the primitive. For `#[derive(Default)]`,
    /// zero is already known to be valid. With `default_or_panic` it is checked
    /// when the program runs, and panics if it is not valid.
    pub(crate) fn make_default(&self) -> TokenStream {
        let or_panic = self.ctx.cfg.flags.has(IntegralFlag::DefaultOrPanic);
        if !or_panic && self.ctx.cfg.derived_default.is_none() {
            return TokenStream::new();
        }

        let el = &self.el;
        let (body, track_caller) = match or_panic {
            true => (
                self.construction(
                    quote! { __it },
                    Check::Validate,
                    OnInvalid::Panic(self.message(Failure::Default)),
                ),
                FnAttrs::of(self.validation_panics(), Output::Unmarked)
                    .track_caller,
            ),
            false => {
                let constructed = self.construct_self(quote! { __it });
                (quote! { return #constructed; }, self.track_write())
            }
        };
        return self.impl_trait(
            self.ctx.cfg.konst_for(&[Konsts::Default]),
            quote! { ::core::default::Default },
            quote! {
                #[inline(always)]
                #track_caller
                fn default() -> Self {
                    let __it = <#el as ::core::default::Default>::default();
                    #body
                }
            },
        );
    }

    /// The basic traits of the facet crate (ADR 0038): `Typekin`, and
    /// `Construct` if the type has `make`.
    pub(crate) fn make_facet(&self) -> TokenStream {
        let Some(facet) = self.ctx.cfg.facet.as_ref()
        else {
            return TokenStream::new();
        };

        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Facet]);
        let el = &self.el;
        let self_raw = self.self_raw();
        let parts = BaseParts {
            raw: quote! { #el },
            error: self.rejection(),
            conversions: if self.ctx.cfg.flags.has(IntegralFlag::Into) {
                &self.casts
            }
            else {
                &Conversions::NONE
            },
            try_construct: self.try_make_body(),
            raw_body: quote! { return #self_raw; },
        };
        let typekin = self.impl_trait(
            is_konst,
            facet.item("Typekin"),
            facet.base_items(parts, &self.ctx.messages),
        );
        if !self.makes_raw() {
            return typekin;
        }

        let (track_caller, body) = self.make_body();
        let construct = self.impl_trait(
            is_konst,
            facet.item("Construct"),
            quote! {
                #[inline(always)]
                #track_caller
                fn construct(__it: #el) -> Self {
                    #body
                }
            },
        );
        return quote! {
            #typekin
            #construct
        };
    }

    /// The methods of the facet crate's `TryIntoPrim` that can be simpler for
    /// this type. A `u32` may not fit into a `u8`, but with the domain
    /// `1..=100` it always does. So `try_into_u8` needs no check.
    pub(crate) fn facet_conversion_overrides(&self) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;
        let mut overrides = TokenStream::new();
        for target in Num::items() {
            let Some(cfg) = pointer_width_cfg(|width| {
                return self.casts.has(target, width)
                    && !self.el.can_safe_cast_to(target, width);
            })
            else {
                continue;
            };
            let name = format_ident!("try_into_{}", target.name());
            quote_into! { &mut overrides =>
                #cfg
                #[inline(always)]
                fn #name(self) -> ::core::result::Result<#target, ()> {
                    return ::core::result::Result::Ok(#raw_fn(self) as #target);
                }
            };
        }
        return overrides;
    }

    /// The facet crate's `Counter`, with `next` and its variants. Its methods
    /// check the result. If the result is known to be valid, they are replaced
    /// by ones that don't.
    pub(crate) fn make_facet_counter(&self) -> TokenStream {
        let Some(facet) = self.ctx.cfg.facet.as_ref()
        else {
            return TokenStream::new();
        };
        let overrides = match self.counter_placement(Site::Trait) {
            Placement::Inline => return TokenStream::new(),
            Placement::FacetDefault => TokenStream::new(),
            Placement::FacetOverride => {
                let next =
                    self.next_tokens(&format_ident!("next"), Site::Trait);
                let saturating = self.bounded_next_tokens(
                    &format_ident!("saturating_next"),
                    Site::Trait,
                    Miss::Saturate,
                );
                let checked = self.bounded_next_tokens(
                    &format_ident!("checked_next"),
                    Site::Trait,
                    Miss::Check,
                );
                quote! {
                    #next
                    #saturating
                    #checked
                }
            }
        };
        return self.impl_trait(
            self.ctx.cfg.konst_for(&[Konsts::Facet]),
            facet.item("Counter"),
            overrides,
        );
    }

    /// `Hash`, of the raw value.
    pub(crate) fn make_hash(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Hash) {
            return TokenStream::new();
        }

        let self_raw = self.self_raw();
        let hasher = generated("__H");
        // Equal values must have equal hashes. `total_float` compares the bits,
        // so hashing the bits is right. The other floats have `Hash` only if
        // they can't be NaN and have only one zero, so equal values have equal
        // bits.
        let hashed = match self.ctx.cfg.kind {
            Kind::Int => quote! { #self_raw },
            Kind::IeeeFloat | Kind::TotalFloat | Kind::NormalizedFloat => {
                quote! { #self_raw.to_bits() }
            }
        };
        return self.impl_trait(
            false,
            quote! { ::core::hash::Hash },
            quote! {
                #[inline(always)]
                fn hash<#hasher>(
                    &self,
                    __state: &mut #hasher,
                )
                where
                    #hasher: ::core::hash::Hasher,
                {
                    return ::core::hash::Hash::hash(&#hashed, __state);
                }
            },
        );
    }

    /// Whether the type gets the comparison `flag` by a `derive`. Then no impl
    /// is written here.
    fn derived(
        &self,
        flag: IntegralFlag,
    ) -> bool {
        return self
            .ctx
            .cfg
            .derived_comparison(self.target.has_generics(), flag)
            .is_some();
    }

    /// `Eq`, unless it is derived.
    pub(crate) fn make_eq(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Eq)
            || self.derived(IntegralFlag::Eq)
        {
            return TokenStream::new();
        }

        let is_konst = self.ctx.cfg.konst_for(&[
            Konsts::Eq,
            Konsts::Comparison,
        ]);
        return self.impl_trait(
            is_konst,
            quote! { ::core::cmp::Eq },
            TokenStream::new(),
        );
    }

    /// `Ord`, unless it is derived. A float can't derive it. Neither can a type
    /// with `storage = niche`, because the stored numbers are in a different
    /// order than the values.
    pub(crate) fn make_ord(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Ord)
            || self.derived(IntegralFlag::Ord)
        {
            return TokenStream::new();
        }

        let is_konst = self.ctx.cfg.konst_for(&[
            Konsts::Ord,
            Konsts::Comparison,
        ]);
        let raw_fn = &self.ctx.raw_fn;
        let body = match self.ctx.cfg.kind {
            Kind::Int => quote! {
                return ::core::cmp::Ord::cmp(
                    &#raw_fn(*self),
                    &#raw_fn(*__that),
                );
            },
            Kind::TotalFloat => quote! {
                return #raw_fn(*self).total_cmp(&#raw_fn(*__that));
            },
            // There is no NaN here, so this needs no `unwrap`, and it can
            // always be `const`.
            Kind::IeeeFloat | Kind::NormalizedFloat => {
                let compared = Self::float_cmp();
                quote! {
                    let __lhs = #raw_fn(*self);
                    let __rhs = #raw_fn(*__that);
                    #compared
                }
            }
        };
        return self.impl_trait(
            is_konst,
            quote! { ::core::cmp::Ord },
            quote! {
                #[inline(always)]
                fn cmp(&self, __that: &Self) -> ::core::cmp::Ordering {
                    #body
                }
            },
        );
    }

    /// Checks that the compiler does: the type has the expected size, and each
    /// `Rel` friend is `Copy`.
    pub(crate) fn make_assertions(&self) -> TokenStream {
        let ty = &self.ctx.ty;
        let mut assertions = self
            .storage
            .layout_assertions(ty, self.ctx.cfg.facet.as_ref());
        for friend in &self.ctx.cfg.friends {
            let path = friend.ty.path();
            if friend.has(Capability::Rel)
                && primitive(path).is_none()
                && !self.target.is_target(path)
            {
                let friend_ty = friend.ty_tokens();
                let friend_ty =
                    self.target.external_type(&parse_quote! { #friend_ty });
                assertions.extend(assert_copy(&friend_ty, path.span()));
            }
        }
        if !self.target.has_generics() {
            return assertions;
        }
        let name = self.target.layout_assertion();
        return self.carrier.items(quote! {
            const #name: () = {
                #assertions
            };
        });
    }

    /// All operators of the type.
    pub(crate) fn make_operators(
        &self,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        let mut stream = helpers.section();
        for operator in OPS {
            self.make_operator(operator, &mut stream);
        }
        return stream.tokens;
    }

    /// Whether there is a checked variant of `operator`, such as `checked_add`:
    /// only if the operator can fail, or if you asked for all of them with
    /// `checked_all`.
    pub(crate) fn has_checked_form(
        &self,
        operator: &OpSpec,
    ) -> bool {
        let all = self.ctx.cfg.flags.has(IntegralFlag::CheckedAll);
        return self.ctx.cfg.slots.of(operator.op).iter().any(|slot| {
            return all || self.can_fail(operator, slot);
        });
    }

    /// Whether `operator` can fail for `slot`, without looking at proofs.
    /// Either the result may not be valid, or the calculation itself may fail,
    /// such as by an overflow. Bit operators and floats never do the latter.
    fn can_fail(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> bool {
        let plain =
            operator.family == Konsts::Bit || matches!(self.el, Num::Float(_));
        return (self.ctx.cfg.validation.has_validation()
            && slot.produce.is_self())
            || (!plain && arithmetic_panics(slot.arithmetic, operator));
    }

    /// Writes the checked variants of all operators, such as `checked_add`, and
    /// the facet crate's operator traits. With the facet crate, most checked
    /// variants come from there.
    pub(crate) fn operator_checked_forms(
        &self,
        out: &mut CheckedItems<'_>,
        impls: &mut TokenStream,
    ) {
        let facet = self.ctx.friends.facet().filter(|_| self.facet_operators());
        let mut aspects = None;
        let mut operations = MathOps::default();
        for operator in OPS {
            let Some(first) = self.ctx.cfg.slots.of(operator.op).first()
            else {
                continue;
            };
            let per_type = (!operator.kind.has_operand()).then_some(first);
            let checked = self.has_checked_form(operator);
            let default_body = per_type.is_none_or(|slot| {
                return self.slot_plan(operator, slot).placement
                    == Placement::FacetDefault;
            });
            if let Some(facet) = facet
                && default_body
            {
                // `Aspects` also says what the operators return, so it is
                // needed even if nothing else comes from the facet crate.
                aspects = Some(facet);
                match operator.kind {
                    OpKind::Unary => operations.unary = true,
                    OpKind::Shift => operations.shift = true,
                    OpKind::Arith | OpKind::Bitwise => {}
                }
                operations.checked[operator.op as usize] = checked;
                continue;
            }
            if !checked {
                continue;
            }
            let name = self.ctx.names.get(IntegralName::from(operator.checked));
            match per_type {
                Some(slot) => {
                    self.inline_checked_form(operator, slot, &name, out)
                }
                None => self.rhs_checked_form(operator, &name, &mut out.tokens),
            }
        }
        if let Some(facet) = aspects {
            impls.extend(self.make_facet_operators(facet, operations));
        }
    }

    /// The checked variant of a unary operator or of a shift, such as
    /// `checked_neg` and `checked_shl`.
    fn inline_checked_form(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        name: &Ident,
        out: &mut CheckedItems<'_>,
    ) {
        let is_konst = self.rhs_konst(operator);
        let body = self.compute(OpRef::Checked {
            spec: operator,
            slot,
        });
        let value_ty =
            self.output_of(slot, false, false, Translation::Pass).ty();
        let raw_fn = &self.ctx.raw_fn;
        let result =
            self.checked_result(operator, slot, &body, false, out.helpers);
        let parameter = (operator.kind == OpKind::Shift)
            .then(|| quote! { __rhs: ::core::primitive::u32, });
        let konst = Konst::konst(is_konst);
        let doc = self
            .proof_doc(self.ctx.cfg.validation.has_validation() && !body.fails);
        let FnAttrs {
            must_use,
            track_caller,
        } = FnAttrs::of(self.storage.write_panics(), Output::Value);
        quote_into! { &mut out.tokens =>
            #doc
            #must_use
            #[inline(always)]
            #track_caller
            pub #konst fn #name(
                self,
                #parameter
            ) -> ::core::option::Option<#value_ty> {
                let __lhs = #raw_fn(self);
                #result
            }
        };
    }

    /// The facet crate's trait that calculates a unary operator or a shift.
    /// `None` if this type has its own code for it.
    fn facet_per_type(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> Option<TokenStream> {
        let placement = self.slot_plan(operator, slot).placement;
        if placement != Placement::FacetDefault {
            return None;
        }
        let protocol = self.ctx.friends.facet()?;
        let name = protocol.facet.item(match operator.kind {
            OpKind::Unary => "Unary",
            _ => "Shift",
        });
        let token = &protocol.token;
        return Some(quote! { #name::<#token> });
    }

    /// The end of a checked variant: checks the calculated number and returns
    /// it in an `Option`. `external` means that the code is outside an impl of
    /// the type, so it can't say `Self`.
    pub(crate) fn checked_result(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        body: &Body,
        external: bool,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        let produced = match slot.produce.is_self() {
            true => {
                let constructor = self.option_constructor(
                    body.fails,
                    self.rhs_konst(operator),
                    helpers,
                );
                let constructor = match external {
                    true => self.target.qualify_path(&constructor),
                    false => quote! { #constructor },
                };
                quote! { #constructor(__value) }
            }
            false => {
                let output =
                    self.output_of(slot, external, false, Translation::Pass);
                let produced =
                    output.produce(quote! { __value }, &self.no_result());
                quote! { ::core::option::Option::Some(#produced) }
            }
        };
        let result = map_some(&body.tokens, &produced);
        return quote! { return #result; };
    }

    /// Writes one operator, for each of its right-hand sides. With the facet
    /// crate, they share one impl of `Add`. Without it, each one has its own.
    fn make_operator(
        &self,
        operator: &OpSpec,
        out: &mut CheckedItems<'_>,
    ) {
        let slots = self.ctx.cfg.slots.of(operator.op);
        if !operator.kind.has_operand() {
            for slot in slots {
                self.make_inline_operator(operator, slot, &mut out.tokens);
            }
            return;
        }
        let facet = self.facet_operators();
        let mut shared: Option<RhsForms> = None;
        for slot in slots {
            let body = self.compute(OpRef::Operator {
                spec: operator,
                slot,
            });
            let forms = self.slot_forms(slot, &body);
            self.rhs_impl(operator, slot, &body, &forms.value, out);
            let panics = self.rhs_panics(slot, &body, &forms.value);
            let assign = forms.assign.as_ref().map(|form| {
                return self.rhs_panics(slot, &body, form);
            });
            if let Some(first) = &mut shared {
                first.panics |= panics;
                if let (Some(any), Some(this)) = (&mut first.assign, assign) {
                    *any |= this;
                }
                if !first.doc.is_empty()
                    && self.slot_proof_doc(operator, slot).is_empty()
                {
                    first.doc = TokenStream::new();
                }
                continue;
            }
            let forwards = RhsForms {
                output: self
                    .output_of(
                        slot,
                        !facet,
                        body.fails,
                        forms.value.translation,
                    )
                    .ty(),
                panics,
                assign,
                doc: if assign.is_some() {
                    self.slot_proof_doc(operator, slot)
                }
                else {
                    TokenStream::new()
                },
            };
            if facet {
                shared = Some(forwards);
            }
            else {
                self.rhs_forwards(
                    operator,
                    Some(slot),
                    forwards,
                    &mut out.tokens,
                );
            }
        }
        if let Some(forms) = shared {
            self.rhs_forwards(operator, None, forms, &mut out.tokens);
        }
    }

    /// The operator and its assignment for `slot`, and whether they can panic.
    /// If your own `produce` function takes the result, no value of the type is
    /// made, so only the calculation can panic.
    fn slot_forms(
        &self,
        slot: &Slot,
        body: &Body,
    ) -> SlotForms {
        let panic_at = self.ctx.cfg.wide.panic_at;
        let form = |fixed_output: bool| {
            let translation = translate(body.fails, panic_at, fixed_output)?;
            let panics = match slot.produce.is_self() {
                true => self.form_panics(body.panics, body.fails, translation),
                false => body.panics,
            };
            return Some(SlotForm {
                translation,
                panics,
            });
        };
        return SlotForms {
            value: form(false).expect("an operator's output is free"),
            assign: form(true).filter(|_| slot.assign),
        };
    }

    /// A unary operator, or a shift and its assignment.
    fn make_inline_operator(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        out: &mut TokenStream,
    ) {
        let is_konst = self.rhs_konst(operator);
        let body = self.compute(OpRef::Operator {
            spec: operator,
            slot,
        });
        let forms = self.slot_forms(slot, &body);
        self.inline_value_impl(
            operator,
            slot,
            &forms.value,
            &body,
            is_konst,
            out,
        );
        if let Some(assign) = &forms.assign {
            self.inline_assign_impl(operator, slot, assign, is_konst, out);
        }
    }

    /// The impl of a unary operator, or of a shift by a `u32`.
    fn inline_value_impl(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        form: &SlotForm,
        body: &Body,
        is_konst: bool,
        out: &mut TokenStream,
    ) {
        let output = self.output_of(slot, false, body.fails, form.translation);
        let output_ty = output.ty();
        let trait_name = format_ident!("{}", operator.trait_name);
        let method = format_ident!("{}", operator.method);
        let raw_fn = &self.ctx.raw_fn;
        let tokens = &body.tokens;
        let amount = (operator.kind == OpKind::Shift).then(|| quote! { __rhs });
        let dispatch = self.facet_per_type(operator, slot);
        let result = match (dispatch, slot.produce.is_self()) {
            (Some(dispatch), _) => quote! {
                return #dispatch::#method(self, #amount);
            },
            (None, true) => {
                let constructed = self.constructed(
                    body.fails,
                    form.translation,
                    quote! { __value },
                );
                quote! {
                    let __lhs = #raw_fn(self);
                    let __value = #tokens;
                    return #constructed;
                }
            }
            (None, false) => {
                let produced =
                    output.produce(tokens.clone(), &self.no_result());
                quote! {
                    let __lhs = #raw_fn(self);
                    return #produced;
                }
            }
        };
        let (path, parameter) = match operator.kind == OpKind::Shift {
            true => (
                quote! { ::core::ops::#trait_name<::core::primitive::u32> },
                quote! { __rhs: ::core::primitive::u32, },
            ),
            false => (quote! { ::core::ops::#trait_name }, TokenStream::new()),
        };
        let doc = self.slot_proof_doc(operator, slot);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(form.panics, Output::Unmarked);
        self.append_trait(
            is_konst,
            path,
            quote! {
                type Output = #output_ty;

                #doc
                #[inline(always)]
                #track_caller
                fn #method(
                    self,
                    #parameter
                ) -> Self::Output {
                    #result
                }
            },
            out,
        );
    }

    /// The assignment of a shift, such as `<<=`. It uses the shift itself.
    fn inline_assign_impl(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        form: &SlotForm,
        is_konst: bool,
        out: &mut TokenStream,
    ) {
        let trait_name = format_ident!("{}Assign", operator.trait_name);
        let method = format_ident!("{}_assign", operator.method);
        let symbol = operator.token();
        let doc = self.slot_proof_doc(operator, slot);
        let FnAttrs { track_caller, .. } =
            FnAttrs::of(form.panics, Output::Unmarked);
        self.append_trait(
            is_konst,
            quote! { ::core::ops::#trait_name<::core::primitive::u32> },
            quote! {
                #doc
                #[inline(always)]
                #track_caller
                fn #method(
                    &mut self,
                    __rhs: ::core::primitive::u32,
                ) {
                    *self = *self #symbol __rhs;
                }
            },
            out,
        );
    }

    /// The formatting traits whose flag is on. Each one formats the raw value.
    pub(crate) fn make_fmt_traits(
        &self,
        traits: &[(IntegralFlag, &str)],
    ) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;

        let mut stream = TokenStream::new();

        for &(flag, name) in traits {
            if !self.ctx.cfg.flags.has(flag) {
                continue;
            }
            let format = format_ident!("{}", name);
            let path = quote! { ::core::fmt::#format };
            self.append_trait(
                false,
                path,
                quote! {
                    #[inline(always)]
                    fn fmt(
                        &self,
                        __f: &mut ::core::fmt::Formatter<'_>,
                    ) -> ::core::fmt::Result {
                        let __raw = #raw_fn(*self);
                        return ::core::fmt::#format::fmt(&__raw, __f);
                    }
                },
                &mut stream,
            );
        }

        return stream;
    }

    /// `PartialEq` for every `Rel` friend. The type's own `==` is normally
    /// derived. If it can't be, the type is one of these friends.
    pub(crate) fn make_partial_eq(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::PartialEq) {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let is_konst = self.ctx.cfg.konst_for(&[
            Konsts::PartialEq,
            Konsts::Comparison,
        ]);
        let equal = match self.ctx.cfg.kind {
            Kind::TotalFloat => quote! { __lhs.to_bits() == __rhs.to_bits() },
            Kind::IeeeFloat | Kind::NormalizedFloat | Kind::Int => {
                quote! { __lhs == __rhs }
            }
        };
        return self.impl_rel_friends(
            is_konst,
            |rhs_ty| quote! { ::core::cmp::PartialEq<#rhs_ty> },
            |rhs_ty, raw| {
                let body = quote! {
                    #[inline(always)]
                    fn eq(
                        &self,
                        __rhs: &#rhs_ty,
                    ) -> ::core::primitive::bool {
                        let __lhs = #raw_fn(*self);
                        let __rhs = #raw;
                        return #equal;
                    }
                };
                return vec![(TokenStream::new(), body)];
            },
        );
    }

    /// `PartialOrd` for every `Rel` friend, and for the type itself where it is
    /// not derived.
    pub(crate) fn make_partial_ord(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::PartialOrd) {
            return TokenStream::new();
        }

        let raw_fn = &self.ctx.raw_fn;
        let is_konst = self.ctx.cfg.konst_for(&[
            Konsts::PartialOrd,
            Konsts::Comparison,
        ]);
        let lhs = quote! { #raw_fn(*self) };
        // The facet crate compares floats with the ordinary `<`, which has no
        // answer for NaN. `total_float` needs one, so it never uses the facet
        // crate for this.
        if self.ctx.cfg.kind == Kind::TotalFloat {
            return self.impl_rel_friends(
                is_konst,
                |rhs| quote! { ::core::cmp::PartialOrd<#rhs> },
                |rhs, raw| {
                    let body = quote! {
                        #[inline(always)]
                        fn partial_cmp(
                            &self,
                            __rhs: &#rhs,
                        ) -> ::core::option::Option<::core::cmp::Ordering> {
                            return ::core::option::Option::Some(
                                #lhs.total_cmp(&#raw),
                            );
                        }
                    };
                    return vec![(TokenStream::new(), body)];
                },
            );
        }
        let friends = self.impl_rel_friends(
            is_konst,
            |rhs_ty| quote! { ::core::cmp::PartialOrd<#rhs_ty> },
            |rhs_ty, raw| {
                return self.partial_ord_forms(
                    rhs_ty,
                    Self::partial_ord_body(rhs_ty, &lhs, raw),
                    |compare| {
                        quote! { <Self as #compare>::compare_friend(self, __rhs) }
                    },
                );
            },
        );
        let explicit = Self::partial_ord_body(
            &quote! { Self },
            &lhs,
            &quote! { #raw_fn(*__rhs) },
        );
        let structural = self.ctx.cfg.structural_eq(self.target.has_generics());
        let same = match (structural, self.derived(IntegralFlag::PartialOrd)) {
            (false, _) => Vec::new(),
            (true, true) => match self.el {
                Num::Int(_) => Vec::new(),
                Num::Float(_) => {
                    let targets = explicit_float_order();
                    vec![(quote! { #[cfg(#targets)] }, explicit)]
                }
            },
            (true, false) => {
                self.partial_ord_forms(&quote! { Self }, explicit, |compare| {
                    quote! { <Self as #compare>::compare(self, __rhs) }
                })
            }
        };
        let same = same.into_iter().map(|(cfg, body)| {
            let it = self.impl_trait(
                is_konst,
                quote! { ::core::cmp::PartialOrd },
                body,
            );
            return quote! { #cfg #it };
        });
        return quote! {
            #friends
            #(#same)*
        };
    }

    /// The methods of one `PartialOrd` impl. Without the facet crate they are
    /// `explicit`. With it, they call the facet crate through `forward`. A
    /// float uses both, each on its own targets (`explicit_float_order`).
    fn partial_ord_forms(
        &self,
        rhs: &TokenStream,
        explicit: TokenStream,
        forward: impl FnOnce(&TokenStream) -> TokenStream,
    ) -> Vec<Gated> {
        let Some(facet) = self.ctx.friends.facet()
        else {
            return vec![(TokenStream::new(), explicit)];
        };
        let call = forward(&facet.tokened("Compare"));
        let forwarded = quote! {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &#rhs,
            ) -> ::core::option::Option<::core::cmp::Ordering> {
                return #call;
            }
        };
        return match self.el {
            Num::Int(_) => vec![(TokenStream::new(), forwarded)],
            Num::Float(_) => {
                let targets = explicit_float_order();
                vec![
                    (quote! { #[cfg(#targets)] }, explicit),
                    (quote! { #[cfg(not(#targets))] }, forwarded),
                ]
            }
        };
    }

    /// The methods of `PartialOrd`, written out. `lt`, `le`, `gt` and `ge` are
    /// there because the default ones are slower for floats on some targets
    /// (`explicit_float_order`).
    fn partial_ord_body(
        rhs: &TokenStream,
        lhs: &TokenStream,
        rhs_raw: &TokenStream,
    ) -> TokenStream {
        let comparisons = [
            ("lt", quote! { < }),
            ("le", quote! { <= }),
            ("gt", quote! { > }),
            ("ge", quote! { >= }),
        ]
        .into_iter()
        .map(|(name, symbol)| {
            let method = format_ident!("{}", name);
            return quote! {
                #[inline(always)]
                fn #method(
                    &self,
                    __rhs: &#rhs,
                ) -> ::core::primitive::bool {
                    return #lhs #symbol #rhs_raw;
                }
            };
        })
        .collect::<TokenStream>();
        return quote! {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &#rhs,
            ) -> ::core::option::Option<::core::cmp::Ordering> {
                let __lhs = #lhs;
                let __rhs = #rhs_raw;
                return ::core::cmp::PartialOrd::partial_cmp(&__lhs, &__rhs);
            }

            #comparisons
        };
    }

    /// The comparisons with the primitive on the left, such as `len > limit`.
    /// Only with `with = primitive_left`.
    pub(crate) fn make_primitive_comparisons(&self) -> TokenStream {
        let flags = &self.ctx.cfg.flags;
        if !flags.has(IntegralFlag::PrimitiveLeft) {
            return TokenStream::new();
        }

        let ty = &self.ctx.ty;
        // `Self` is the primitive in these impls.
        let raw_fn = self.target.qualify_path(&self.ctx.raw_fn);
        let eq = flags.has(IntegralFlag::PartialEq).then(|| {
            let is_konst = self.ctx.cfg.konst_for(&[
                Konsts::PartialEq,
                Konsts::Comparison,
            ]);
            return self.impl_on_primitive(
                is_konst,
                quote! { ::core::cmp::PartialEq<#ty> },
                quote! {
                    #[inline(always)]
                    fn eq(
                        &self,
                        __rhs: &#ty,
                    ) -> ::core::primitive::bool {
                        return *self == #raw_fn(*__rhs);
                    }
                },
            );
        });
        let ord = flags.has(IntegralFlag::PartialOrd).then(|| {
            let is_konst = self.ctx.cfg.konst_for(&[
                Konsts::PartialOrd,
                Konsts::Comparison,
            ]);
            let explicit = Self::partial_ord_body(
                ty,
                &quote! { *self },
                &quote! { #raw_fn(*__rhs) },
            );
            let forms = self.partial_ord_forms(ty, explicit, |compare| {
                quote! { <#ty as #compare>::compare_raw_left(self, __rhs) }
            });
            return forms
                .into_iter()
                .map(|(cfg, body)| {
                    let it = self.impl_on_primitive(
                        is_konst,
                        quote! { ::core::cmp::PartialOrd<#ty> },
                        body,
                    );
                    return quote! { #cfg #it };
                })
                .collect::<TokenStream>();
        });
        return quote! {
            #eq
            #ord
        };
    }

    /// An impl of the trait `path` for the primitive. `Self` is the primitive
    /// there, not the type.
    fn impl_on_primitive(
        &self,
        is_konst: bool,
        path: TokenStream,
        body: TokenStream,
    ) -> TokenStream {
        let el = &self.el;
        let (impl_generics, where_clause) =
            self.target.external_header(&[], &[]);
        let konst = Konst::konst(is_konst);
        return quote! {
            #konst impl #impl_generics #path for #el #where_clause {
                #body
            }
        };
    }
}
