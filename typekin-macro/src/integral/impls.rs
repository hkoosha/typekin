use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;
use syn::ext::IdentExt as _;
use syn::parse_quote;
use syn::spanned::Spanned as _;

use crate::integral::cfg::{
    Kind,
    Translation,
    translate,
};
use crate::integral::compute::{
    Body,
    OpRef,
    Placement,
    arithmetic_panics,
};
use crate::integral::flags::{
    IntegralFlag,
    IntegralName,
};
use crate::integral::forward::{
    CheckedItems,
    OptionHelpers,
    Site,
};
use crate::integral::items::Miss;
use crate::integral::maker::Maker;
use crate::integral::overlay::Slot;
use crate::zmachinery::facet::base::{
    BaseParts,
    Conversions,
};
use crate::zmachinery::facet::rows::MathOps;
use crate::zmachinery::zz_friend::{
    Capability,
    assert_copy,
    primitive,
};
use crate::zmachinery::zz_lib::{
    Check,
    Failure,
    FnAttrs,
    Konst,
    Konsts,
    OnInvalid,
    Output,
};
use crate::zmachinery::zz_quote::{
    generated,
    lifetime,
    quote,
    quote_into,
};
use crate::zmachinery::zz_values::{
    Int,
    Num,
    OPS,
    OpKind,
    OpSpec,
    Width,
    pointer_width_cfg,
};

/// One form a slot gets: the operator by value (`type Output`) or its
/// assignment.
#[derive(Clone, Copy)]
pub(crate) struct SlotForm {
    /// What the form does with a failing body.
    pub(crate) translation: Translation,
    /// Whether the form can panic: its body does, or its translation.
    pub(crate) panics: bool,
}

/// The forms a slot can get: the operator, whose output is free, and the
/// assignment, where the slot has one and its fixed output allows it.
struct SlotForms {
    value: SlotForm,
    assign: Option<SlotForm>,
}

/// The public forwards of a binary operator. Facet slots share an output
/// and assignment policy, but may differ in panic paths and proofs.
pub(crate) struct RhsForms {
    pub(crate) output: TokenStream,
    pub(crate) panics: bool,
    pub(crate) assign: Option<bool>,
    pub(crate) doc: TokenStream,
}

/// The integral `core::fmt` traits, in output order.
const FMT_TRAITS: [(IntegralFlag, &str); 5] = [
    (IntegralFlag::Display, "Display"),
    (IntegralFlag::FmtBinary, "Binary"),
    (IntegralFlag::FmtOctal, "Octal"),
    (IntegralFlag::FmtHexLower, "LowerHex"),
    (IntegralFlag::FmtHexUpper, "UpperHex"),
];

/// One impl's `cfg` attribute (empty where the impl holds everywhere) and
/// its methods.
type Gated = (TokenStream, TokenStream);

/// The targets where a float's `PartialOrd` methods stay written out
/// rather than derived or forwarded to the facet crate (ADR 0019). Core's
/// default `ge` goes through `partial_cmp`, which LLVM does not fold back
/// into one comparison for floats on AArch64 and ARM at opt-levels 1, s,
/// and z (3 against 8 instructions on AArch64, 5 against 11 on ARMv7).
/// Integers, and floats on every other target, compile alike either way.
/// `test_partial_ord_asm.rs` fails once LLVM folds it; then this can go.
pub(crate) fn explicit_float_order() -> TokenStream {
    return quote! { any(target_arch = "aarch64", target_arch = "arm") };
}

impl Maker {
    /// The integral `core::fmt` traits.
    pub(crate) fn make_fmt(&self) -> TokenStream {
        return self.make_fmt_traits(&FMT_TRAITS);
    }

    /// One impl of `path(R)` for each `Rel` friend `R`, once per form of
    /// `forms(R, raw)` (a `cfg` attribute and the impl's methods), `raw`
    /// being the friend's raw value of `rhs`. Each impl names its friend,
    /// never a parameter: a caller's own comparison with another type
    /// overlaps none of them (ADR 0020). The friend's seal impl is
    /// `[const]` under `is_konst`, as its conversion must be. A friend that
    /// names the target's parameters (the generic wrapper itself) is
    /// bounded on its seal and `Copy`, so its impls exist where those hold.
    /// A concrete friend is bounded on `Copy` alone: the bound names no
    /// parameter, and without `Copy` it is false, which makes the impl
    /// ill-formed, so rustc reports the missing `Copy` (as `assert_copy`
    /// does at the declaration) and skips borrow-checking the body, whose
    /// `*__rhs` would add a "cannot move out of a shared reference". Its
    /// seal bound would hold or fail with the seal impl, so it is left out.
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

    /// The hull of a validated `step` type at each pointer width: its
    /// accepted domain must be one interval at every width, so the raw
    /// steps between two valid values are all valid and the primitive's
    /// `steps_between` counts them.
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

    /// `Step`, whose methods step the raw value by a count.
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

    /// `Step`'s methods in one direction (`forward`, else `backward`),
    /// each a step by a count: the checked and overflowing ones, then the
    /// one that overflows as the overlay's arithmetic does. `Step` fixes
    /// their outputs: `None` where a step could fail and may not panic.
    /// With the hulls of a validated domain, the checked step is `None`
    /// past the domain, and the overflowing one stops at its end there,
    /// as saturating steps do, which keeps `Step`'s fold invariant.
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

    /// `AsRef<raw>`, which enum, narrow and safe `NonZero` storage lack
    /// (`Cfg::settle`, `StoragePlan::extract_ref`).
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

    /// `FromStr`: the raw type's, then validation. Its error is `()`, or
    /// `{Type}ParseError` under `error = Name`, for every failure.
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
            // `facet::parse` erases the construction error through `Option`.
            // For validated input the extra branch survives optimization
            // even at O3 (asm_case_error). Emit the single validation here.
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

    /// `Serialize` as the raw value; `Deserialize` reads the raw value and
    /// validates it, rejecting with the type's `Value` message and the value.
    /// Under `external`, both bodies are the facet crate's (`facet::serde`).
    pub(crate) fn make_serde(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Serde) {
            return TokenStream::new();
        }

        let el = &self.el;
        let raw_fn = &self.ctx.raw_fn;
        let serializer = generated("__S");
        let deserializer = generated("__D");
        let de = lifetime("__de");
        let (serialized, deserialized) = match self.ctx.cfg.facet.as_ref() {
            Some(facet) => {
                let serde = facet.item("serde");
                (
                    quote! { return #serde::serialize_raw(self, __serializer); },
                    quote! { return #serde::deserialize_raw(__deserializer); },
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
        // Under `external`, the body is a call that panics nowhere generated.
        let track_caller = self
            .ctx
            .cfg
            .facet
            .as_ref()
            .is_none()
            .then(|| self.track_write())
            .flatten();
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

    /// `From<Ty>` (`safe`, the lossless targets) or `TryFrom<Ty>` (the lossy
    /// ones) for each primitive cast target, under its pointer-width `#cfg`:
    /// core's blanket impls give the wrapper `Into` and `TryInto`. The
    /// orphan rule allows them because the wrapper is local.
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

        // The facet crate's lossless extensions call `Into` (through `From`);
        // for fallible conversions `TryFrom` calls `TryIntoPrim` instead.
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

    pub(crate) fn make_debug(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Debug) {
            return TokenStream::new();
        }

        let self_raw = &self.self_raw();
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

    /// `Default` from the primitive's default (`0`, `+0.0`): built without
    /// a runtime check for a consumed `#[derive(Default)]`, whose validation
    /// `settle` showed admits it, or validated and panicking on rejection
    /// for `with = default_or_panic`. A `const impl` by `konst_default`,
    /// whose validation it writes inline rather than through a helper.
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

    /// The facet crate's base traits (ADR 0038): `Typekin`, and
    /// `Construct` where `make` exists; `const impl` by `konst_facet`.
    pub(crate) fn make_facet(&self) -> TokenStream {
        let Some(facet) = self.ctx.cfg.facet.as_ref()
        else {
            return TokenStream::new();
        };

        let is_konst = self.ctx.cfg.konst_for(&[Konsts::Facet]);
        let el = &self.el;
        let self_raw = &self.self_raw();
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

    /// The facet crate's `TryIntoPrim` (`facet_conversions`): its default methods
    /// convert the raw value. Where the wrapper's domain makes a target
    /// lossless that the raw type is not, at a pointer width, the method
    /// is overridden there with the plain cast.
    pub(crate) fn facet_conversion_overrides(&self) -> TokenStream {
        let raw_fn = &self.ctx.raw_fn;
        let mut overrides = TokenStream::new();
        for target in Num::items() {
            let Some(cfg) = pointer_width_cfg(|width| {
                return self.casts.has(target, width)
                    && !self.num.can_safe_cast_to(target, width);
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

    /// The facet crate's `Counter` (`facet_counter`): its default methods check
    /// and validate `self + 1`. Where the domain's shape proves the sum
    /// valid, the inline bodies override all three.
    pub(crate) fn make_facet_counter(&self) -> TokenStream {
        let Some(facet) = self.ctx.cfg.facet.as_ref()
        else {
            return TokenStream::new();
        };
        let overrides = match self.counter_placement(Site::Trait) {
            Placement::Inline => return TokenStream::new(),
            Placement::FacetDefault => None,
            Placement::FacetOverride => Some(()),
        };
        let overrides = overrides.map(|()| {
            let name =
                |it: &str| Ident::new(it, proc_macro2::Span::call_site());
            let next = self.next_tokens(&name("next"), Site::Trait);
            let saturating = self.bounded_next_tokens(
                &name("saturating_next"),
                Site::Trait,
                Miss::Saturate,
            );
            let checked = self.bounded_next_tokens(
                &name("checked_next"),
                Site::Trait,
                Miss::Check,
            );
            return quote! {
                #next
                #saturating
                #checked
            };
        });
        return self.impl_trait(
            self.ctx.cfg.konst_for(&[Konsts::Facet]),
            facet.item("Counter"),
            overrides.unwrap_or_default(),
        );
    }

    pub(crate) fn make_hash(&self) -> TokenStream {
        if !self.ctx.cfg.flags.has(IntegralFlag::Hash) {
            return TokenStream::new();
        }

        let self_raw = &self.self_raw();
        let hasher = generated("__H");
        // `total_float` tells the zeros and every NaN payload apart by
        // their bits; a type with primitive equality has totality only
        // where it holds one zero and no NaN, so its bits decide too.
        let hashed = match self.ctx.cfg.kind {
            Kind::Int => quote! { #self_raw },
            Kind::Float | Kind::TotalFloat | Kind::NormalizedFloat => {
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

    /// Whether the declaration derives the same-type comparison `flag`
    /// (`Cfg::derived_comparison`), so no impl of it is written.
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

    /// `Eq` where the declaration does not derive it: a float, and a
    /// wrapper that compares with itself as a `Rel` friend.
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

    /// `Ord` where the declaration does not derive it: a float, and a
    /// wrapper whose ordering is not structural (`Cfg::structural_ord`).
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
        let body = match self.ctx.cfg.kind {
            Kind::Int => quote! {
                return self.partial_cmp(__that).unwrap();
            },
            Kind::TotalFloat => {
                let raw = &self.ctx.raw_fn;
                quote! { return #raw(*self).total_cmp(&#raw(*__that)); }
            }
            // NaN-free: no panic path, const on every konst mode.
            Kind::Float | Kind::NormalizedFloat => {
                let raw_fn = &self.ctx.raw_fn;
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

    /// The layout assertions, and the `Copy` of each declared `Rel` friend
    /// at its declaration (a primitive always has it, and the wrapper
    /// compares with itself only where it has it).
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

    /// The operator impls: rows in `OPS` order, each row's slots in slot
    /// order, each slot's forms in form order.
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

    /// Whether `operator` has a checked form (`checked_add`): the operator
    /// is generated, and one of its right-hand sides can fail before
    /// proofs, or `checked_all` asks for one.
    pub(crate) fn has_checked_form(
        &self,
        operator: &OpSpec,
    ) -> bool {
        let all = self.ctx.cfg.flags.has(IntegralFlag::CheckedAll);
        return self.ctx.cfg.slots.of(operator.op).iter().any(|slot| {
            return all || self.can_fail(operator, slot);
        });
    }

    /// Whether `operator` can fail for `slot` before proofs: its `Self`
    /// result may be invalid, or its computation may panic (overflow,
    /// division, the shift amount), which bit operators and floats never
    /// do.
    fn can_fail(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> bool {
        let plain =
            operator.family == Konsts::Bit || matches!(self.num, Num::Float(_));
        return (self.ctx.cfg.validation.has_validation()
            && slot.produce.is_self())
            || (!plain && arithmetic_panics(slot.arithmetic, operator));
    }

    /// Select facet dispatch and checked extensions together. Binary
    /// forms use `{Op}Rhs` even for proof overrides. A unary or shift
    /// proof instead needs an inherent checked body.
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
            let per_wrapper = (!operator.kind.has_operand()).then_some(first);
            let checked = self.has_checked_form(operator);
            let default_body = per_wrapper.is_none_or(|slot| {
                return self.slot_plan(operator, slot).placement
                    == Placement::FacetDefault;
            });
            if let Some(facet) = facet
                && default_body
            {
                // Binary slots need Aspects for their output even when
                // every body is overridden and no checked form is enabled.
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
            match per_wrapper {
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

    /// The checked form, named `name`, of a unary operator or a shift by a
    /// raw `u32` amount: the operator checked first, then its result
    /// validated into an `Option`. `const` exactly when the operator is.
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
        let doc = self.proof_doc(
            self.ctx.cfg.validation.has_validation() && !body.fails,
            |view| self.checked_slot_proven(operator, slot, view),
        );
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

    /// Under the facet crate's operators, the per-wrapper trait a unary
    /// operator or a shift computes through where its slot computes as
    /// the facet crate does: `facet::Unary::<Token>`.
    fn facet_per_wrapper(
        &self,
        operator: &OpSpec,
        slot: &Slot,
    ) -> Option<TokenStream> {
        match self.slot_plan(operator, slot).placement {
            Placement::FacetDefault => {}
            Placement::Inline | Placement::FacetOverride => return None,
        }
        let protocol = self.ctx.friends.facet()?;
        let name = protocol.facet.item(match operator.kind {
            OpKind::Unary => "Unary",
            _ => "Shift",
        });
        let token = &protocol.token;
        return Some(quote! { #name::<#token> });
    }

    /// The end of a checked form's body: its computation's `Option` of the
    /// raw result validated into an `Option` of the form's value (`make`,
    /// or `make_proven` where proven), or handed to the slot's `produce`
    /// callback. `external`: named outside an impl of the target.
    pub(crate) fn checked_result(
        &self,
        operator: &OpSpec,
        slot: &Slot,
        body: &Body,
        external: bool,
        helpers: &mut OptionHelpers,
    ) -> TokenStream {
        let value = &body.tokens;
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
        return quote! {
            return match #value {
                ::core::option::Option::Some(__value @ _) => #produced,
                ::core::option::Option::None => ::core::option::Option::None,
            };
        };
    }

    /// Keep computation and proofs per slot. Inline operators forward per
    /// operand; facet operators share one forward across eligible slots.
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

    /// The forms `slot` can get, each with what it does with `body` failing
    /// and whether it can panic: the operator, whose `Output` is free, then
    /// the assignment, whose output is fixed. A slot that produces from the raw result
    /// builds no `Self`, so only its computation can panic.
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

    /// A unary operator's impl, or a shift's by a raw amount and its
    /// assignment, which is const exactly when the operator is.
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

    /// A unary operator, or a shift by a raw `u32` amount: the raw
    /// operands, `body`, then the construction `form` asks for, or the
    /// slot's `produce` callback on the raw result.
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
        let dispatch = self.facet_per_wrapper(operator, slot);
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

    /// A shift's assignment uses its operator, including any proof.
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

    /// The `core::fmt` traits whose flag is on, each formatting the raw
    /// value: `(flag, trait name)` rows.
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

    /// `PartialEq<R>` for every `Rel` friend `R`. The wrapper is one of them
    /// unless its own `==` is structural (`Cfg::structural_eq`), which its
    /// declaration derives.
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
            Kind::Float | Kind::NormalizedFloat | Kind::Int => {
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

    /// `PartialOrd<R>` for every `Rel` friend `R`, and same-type
    /// `PartialOrd` where `==` is structural (the wrapper is then no `Rel`
    /// friend) and the declaration does not derive it: ordering is not
    /// structural, or a float on the targets of `explicit_float_order`.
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
        // The facet's Compare forwards primitive PartialOrd, which is
        // unordered for NaN. Use the raw total order in every mode, even
        // if the user turned off Ord or the core_float forwards.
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
            (true, true) => match self.num {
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

    /// The forms of one `PartialOrd` impl with `rhs` on the right, each a
    /// `cfg` attribute and the impl's methods: `explicit`, written out
    /// (`partial_ord_body`); or under `external`, `partial_cmp` returning
    /// `forward(compare)`, a call of the facet crate's `Compare<Token>`, beside
    /// core's default `lt`, `le`, `gt`, and `ge`, as the operators forward
    /// to the facet crate. A float keeps `explicit` on the targets of
    /// `explicit_float_order` and forwards elsewhere.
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
        return match self.num {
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

    /// `PartialOrd<#rhs>`'s methods, `#lhs` against `#rhs_raw` as raw
    /// values: `partial_cmp`, and `lt`, `le`, `gt`, and `ge` written out,
    /// where core's defaults would cost instructions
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

    /// `PartialEq<Ty>` and `PartialOrd<Ty>` for the primitive under
    /// `primitive_left`, which needs the primitive as a `Rel` friend
    /// (`Maker::fix_friendship`): `len > limit` beside `limit < len`. The
    /// orphan rule allows them because the wrapper is local; they follow
    /// the wrapper's own comparison flags and constness.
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

    /// `#konst impl<..> #path for #el where .. { #body }`: an impl on the
    /// primitive over the target's generics, which `#path` names; `Self` in
    /// them means the target (`external_header`).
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
