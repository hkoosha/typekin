//! The facet crate's friend protocols and operators (ADR 0038): the protocol
//! traits a friend implements for its target and the target's token, the
//! aspects an `external` wrapper computes with (`Arith`, `Level`, `Produce`), and
//! per operator of `OPS` its dispatch trait with the one impl that holds
//! the body. The arithmetic bodies are `compute.rs`'s, so the inline
//! expansion and the facet crate compute alike.

use proc_macro2::{
    Ident,
    TokenStream,
};
use quote::format_ident;

use crate::typ::integral::compute::{
    checked,
    computed,
    is_division,
    raw_operator,
};
use crate::typ::integral::overlay::{
    Arithmetic,
    FACET_ARITHS,
    FacetArith,
};
use crate::zmachinery::facet::render::traits::{
    Variant,
    doc,
};
use crate::zmachinery::facet::rows::MathOps;
use crate::zmachinery::zz_friend::{
    Capability,
    Grant,
};
use crate::zmachinery::zz_lib::Named as _;
use crate::zmachinery::zz_quote::{
    quote,
    quote_into,
};
use crate::zmachinery::zz_values::{
    Num,
    OPS,
    Op,
    OpKind,
    OpSpec,
    pointer_width_cfg,
};

/// The protocol traits, the aspects, the arithmetic types and their impls,
/// the operator markers (`op`), each operator's dispatch, and the checked
/// extensions whose names the prelude re-exports.
pub(crate) fn ops(variant: Variant) -> (TokenStream, Vec<Ident>) {
    let protocol = protocol(variant);
    let grants = grants(variant);
    let aspects = aspects(variant);
    let arith = arith_traits(variant);
    let markers = OPS.iter().map(|spec| {
        let name = format_ident!("{}", spec.trait_name);
        let text =
            format!("The operator `{}` (`core::ops::{name}`).", spec.symbol);
        let doc = doc(&text);
        return quote! {
            #doc
            pub struct #name;
        };
    });
    let impls = FACET_ARITHS.iter().flat_map(|arith| {
        return OPS
            .iter()
            .filter_map(move |spec| arith_impl(variant, arith, spec));
    });
    let mut extensions = CheckedExtensions {
        tokens: TokenStream::new(),
        names: Vec::with_capacity(OPS.len()),
    };
    let groups =
        crate::zmachinery::facet::rows::SLOT_GROUPS.map(|(kind, name)| {
            let slots = format_ident!("{name}");
            return slot_group(
                variant,
                kind,
                &quote! { #slots },
                &mut extensions,
            );
        });
    let unary = per_wrapper(variant, OpKind::Unary, &mut extensions);
    let shift = per_wrapper(variant, OpKind::Shift, &mut extensions);
    let math = math_ops(variant);
    let compare = compare(variant);
    let checked = extensions.tokens;
    let tokens = quote! {
        // The arithmetic bodies call the primitive layer's methods on the
        // raw values, as `compute.rs` writes them.
        use crate::num::{
            Int as _,
            SignedInt as _,
        };

        #protocol
        #grants
        #aspects
        #arith

        /// The operators, as the second parameter of the arithmetic traits.
        pub mod op {
            #(#markers)*
        }

        #(#impls)*

        /// Use the facet body selected by the wrapper's `Aspects`.
        pub struct DefaultBody;

        /// The wrapper supplies its own body for this operator and operand.
        pub struct Override;

        /// The wrapper does not offer this operator for this operand.
        pub struct Disabled;

        #(#groups)*
        #unary
        #shift
        #checked
        #math
        #compare
    };
    return (tokens, extensions.names);
}

/// `[const] Destruct` in the nightly module: what a `const` body drops.
fn destruct(variant: Variant) -> Option<TokenStream> {
    return variant
        .nightly()
        .then(|| quote! { [const] ::core::marker::Destruct });
}

/// `Compare`: the bodies a wrapper's `PartialOrd` impls forward to under
/// `external`, as its operators forward to `{Op}Rhs` (ADR 0038). Only
/// `partial_cmp` forwards; `lt`, `le`, `gt`, and `ge` are core's defaults.
/// Every `Copy` wrapper has it.
fn compare(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let seal = variant.bound(quote! { Seal<Self, Token> });
    let partial_ord = variant.bound(quote! { ::core::cmp::PartialOrd });
    let destruct = destruct(variant).map(|it| quote! { + #it });
    let raw = quote! { Self::Raw: #partial_ord #destruct };
    let ordering = quote! { ::core::option::Option<::core::cmp::Ordering> };
    return quote! {
        /// The comparisons of a wrapper, under its expansion's `Token`: the
        /// bodies its `PartialOrd` impls forward to.
        pub #konst trait Compare<Token>: #typekin + ::core::marker::Copy {
            /// `partial_cmp` with another value of the wrapper.
            #[inline(always)]
            fn compare(&self, __rhs: &Self) -> #ordering
            where
                #raw,
            {
                let __lhs = <Self as Typekin>::raw(*self);
                let __rhs = <Self as Typekin>::raw(*__rhs);
                return ::core::cmp::PartialOrd::partial_cmp(&__lhs, &__rhs);
            }

            /// `partial_cmp` with the friend `__R` on the right.
            #[inline(always)]
            fn compare_friend<__R>(&self, __rhs: &__R) -> #ordering
            where
                __R: #seal + ::core::marker::Copy,
                #raw,
            {
                let __lhs = <Self as Typekin>::raw(*self);
                let __rhs = <__R as Seal<Self, Token>>::conversion(*__rhs);
                return ::core::cmp::PartialOrd::partial_cmp(&__lhs, &__rhs);
            }

            /// `partial_cmp` with the raw value `__lhs` on the left.
            #[inline(always)]
            fn compare_raw_left(__lhs: &Self::Raw, __rhs: &Self) -> #ordering
            where
                #raw,
            {
                let __rhs = <Self as Typekin>::raw(*__rhs);
                return ::core::cmp::PartialOrd::partial_cmp(__lhs, &__rhs);
            }
        }

        // Short enough that rustfmt keeps it on one line in both modules.
        #konst impl<W: #typekin + Copy, Token> Compare<Token> for W {}
    };
}

/// `Seal`, `TryMake`, `Make`, the capability markers, `Within`, and
/// `Rescale` (ADR 0024): what a friend implements for a target `W` and the
/// target's private `Token`.
fn protocol(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let seal = variant.bound(quote! { Seal<W, Token> });
    let try_make = variant.bound(quote! { TryMake<W, Token> });
    let typekin = variant.bound(quote! { Typekin });
    let error_destruct = destruct(variant).map(|it| {
        return quote! {
            where
                W: #it,
                W::Error: #it,
        };
    });
    let markers = [
        ("Math", "A right-hand side of the arithmetic operators."),
        ("Bit", "A right-hand side of the bitwise operators."),
        ("Rel", "Compared with the target."),
    ]
    .map(|(name, text)| {
        let name = format_ident!("{name}");
        let doc = doc(text);
        return quote! {
            #doc
            pub #konst trait #name<W: Typekin, Token>: #seal {}
        };
    });
    return quote! {
        /// How a friend converts into `W`'s raw value. `Token` identifies
        /// the protocol; a generic impl can cover every token. Binary
        /// operators on `W` also require a locally declared operand.
        pub #konst trait Seal<W: Typekin, Token> {
            /// The friend as `W`'s raw value.
            fn conversion(self) -> W::Raw;
        }

        /// A friend `W`'s `try_of` takes: its value, validated.
        pub #konst trait TryMake<W: #typekin, Token>: #seal + ::core::marker::Sized {
            /// The friend as `W`, or what `W`'s `try_make` rejects.
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> ::core::result::Result<W, W::Error> {
                return W::try_construct(<Self as Seal<W, Token>>::conversion(self));
            }
        }

        /// A friend `W`'s `of` takes: its value, validated, panicking on a
        /// rejected one.
        pub #konst trait Make<W: #typekin, Token>: #try_make {
            /// The friend as `W`. Panics with `W::FAILURE_VALUE` on a value
            /// `W` rejects.
            #[inline(always)]
            #[track_caller]
            fn make(self) -> W
            #error_destruct
            {
                return match W::try_construct(<Self as Seal<W, Token>>::conversion(self)) {
                    ::core::result::Result::Ok(__it) => __it,
                    ::core::result::Result::Err(_) => crate::fail(W::FAILURE_VALUE),
                };
            }
        }

        #(#markers)*

        /// A friend whose every value a proof places in `W`'s domain (ADR
        /// 0026), where `W`'s `Make` reports failure.
        pub #konst trait Within<W: Typekin, Token>: #seal {
            /// The friend as `W`, without validation.
            fn make(self) -> W;
        }

        /// A friend mapped linearly onto `W` (ADR 0027).
        pub #konst trait Rescale<W: Typekin, Token> {
            /// The friend's value rescaled into `W`.
            fn make(self) -> W;
        }
    };
}

/// Concrete primitive pairs are disjoint from `W` itself: no primitive
/// implements `Typekin`. The raw parameter distinguishes the `as` casts
/// without relying on disjoint associated-type bounds for coherence.
fn builtin_sources(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let casts = Num::items().flat_map(|source| {
        let konst = &konst;
        return Num::items().filter_map(move |raw| {
            let cfg = pointer_width_cfg(|width| {
                source.can_safe_cast_to(raw, width)
            })?;
            let cast = (source != raw).then(|| quote! { as #raw });
            return Some(quote! {
                #cfg
                #konst impl<W: Typekin<Raw = #raw>> Builtin<W, #raw> for #source {
                    #[inline(always)]
                    fn convert(self) -> #raw {
                        return self #cast;
                    }
                }
            });
        });
    });
    return quote! {
        #konst trait Builtin<W: Typekin, Raw>: Sized {
            fn convert(self) -> Raw;
        }

        #konst impl<W: #typekin> Builtin<W, W::Raw> for W {
            #[inline(always)]
            fn convert(self) -> W::Raw {
                return Typekin::raw(self);
            }
        }

        #(#casts)*
    };
}

/// The other flags stay free; this impl requires just the selected right.
pub(super) fn require_slot(
    slots: &[Ident],
    index: usize,
) -> (TokenStream, TokenStream) {
    let free = slots
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != index)
        .map(|(_, slot)| quote! { const #slot: bool });
    let selection = slots.iter().enumerate().map(|(i, slot)| {
        if i == index {
            return quote! { true };
        }
        return quote! { #slot };
    });
    return (quote! { #(#free),* }, quote! { #(#selection),* });
}

/// Only dispatch and method availability move here. The bodies, including
/// their per-operand and const bounds, stay on the original traits.
fn math_ops(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let aspects = variant.bound(quote! { Aspects });
    let names = [
        format_ident!("Unary"),
        format_ident!("Shift"),
    ]
    .into_iter()
    .chain(
        OPS.iter()
            .map(|spec| format_ident!("Checked{}", spec.trait_name)),
    );
    let slots = names
        .clone()
        .map(|name| format_ident!("{}", name.to_string().to_ascii_uppercase()))
        .collect::<Vec<_>>();
    let impls = names.enumerate().map(|(index, name)| {
        let (free, selection) = require_slot(&slots, index);
        return quote! {
            #konst impl<W, Token, #free> #name<Token> for W
            where
                W: #aspects + TypekinMath<Token, Operations = MathOps<#selection>>,
            {}
        };
    });
    let aliases = MathOps::ALIASES.iter().map(|(name, ops)| {
        let name = format_ident!("{name}");
        let flags = ops.flags();
        return quote! {
            /// A common selection of `TypekinMath` operations.
            pub type #name = MathOps<#(#flags),*>;
        };
    });
    return quote! {
        /// Unary and shift dispatch, then one flag per checked operator.
        pub struct MathOps<#(const #slots: bool),*>;

        #(#aliases)*

        /// The operator traits enabled under a wrapper's private token.
        pub trait TypekinMath<Token>: Aspects {
            /// The wrapper's `MathOps` selection.
            type Operations;
        }

        #(#impls)*
    };
}

/// Fix one slot by equality, not a marker bound: rustc must be able to
/// rule out `Math<W, Token> for W` beside a separate same-type slot.
/// `Builtin` also keeps these impls disjoint from downstream local friends
/// that implement a capability for every token (ADR 0038).
fn grants(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let sources = builtin_sources(variant);
    let builtin = variant.bound(quote! { Builtin<W, W::Raw> });
    let slots = Grant::ALL
        .map(|slot| format_ident!("{}", slot.name().to_ascii_uppercase()));
    let impls = Grant::ALL.into_iter().enumerate().map(|(index, grant)| {
        let name = format_ident!("{}", grant.name());
        let (free, selection) = require_slot(&slots, index);
        let parent = if matches!(grant, Grant::Direct(Capability::Make)) {
            variant.bound(quote! { TryMake<W, Token> })
        }
        else {
            variant.bound(quote! { Seal<W, Token> })
        };
        return quote! {
            #konst impl<W, Token, P, #free> #name<W, Token> for P
            where
                W: #typekin + Grant<(Token, P), Rights = Rights<#selection>>,
                P: Builtin<W, W::Raw> + #parent,
            {}
        };
    });
    return quote! {
        /// Capabilities of a built-in friend: `TryMake`, `Make`, `Math`,
        /// `Bit` and `Rel`, in that order.
        pub struct Rights<#(const #slots: bool),*>;

        /// A wrapper's built-in friendship for `(Token, Source)`. The
        /// token belongs to the wrapper's private protocol.
        pub trait Grant<Pair>: Typekin {
            /// The `Rights` of this source. The grant itself supplies `Seal`.
            type Rights;
        }

        #sources

        #konst impl<W, Token, P> Seal<W, Token> for P
        where
            W: Grant<(Token, P)>,
            P: #builtin,
        {
            #[inline(always)]
            fn conversion(self) -> W::Raw {
                return <P as Builtin<W, W::Raw>>::convert(self);
            }
        }

        #(#impls)*
    };
}

/// `Aspects` with `Level`, `Produce`, `Reported`, and `Saturation`, and
/// their facet types.
fn aspects(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let typekin = variant.bound(quote! { Typekin });
    let level = variant.bound(quote! { Level<Self> });
    let produce = variant.bound(quote! { Produce<Self> });
    let produce_w = variant.bound(quote! { Produce<W> });
    let reported = variant.bound(quote! { Reported });
    let destruct = destruct(variant);
    let raw_bound = match &destruct {
        Some(destruct) => quote! { ::core::marker::Copy + #destruct },
        None => quote! { ::core::marker::Copy },
    };
    let error_destruct = destruct
        .as_ref()
        .map(|it| quote! { W: #it, W::Error: #it, });
    let out_destruct_decl = destruct
        .as_ref()
        .map(|it| quote! { where P::Out: #it, W::Raw: #it });
    let out_destruct = destruct
        .as_ref()
        .map(|it| quote! { where P::Out: #it, W::Raw: #it, });
    let op_error_destruct = destruct
        .as_ref()
        .map(|it| quote! { where W::OpError: #it, });
    return quote! {
        /// How an `external` wrapper's operators compute (ADR 0038): one facet
        /// type per arithmetic, per level, and per output, never per overlay.
        pub #konst trait Aspects: #typekin {
            /// How the raw values combine: `Primitive`, `Wrapping`,
            /// `Sequential`, `Saturating`, or `Float`.
            type Arith;
            /// What a failure becomes: `Panics` or `Reports`.
            type Level: #level;
            /// What the result is produced as: `Validated`, `RawResult`, or
            /// a `produce` callback.
            type Produce: #produce;
        }

        /// What an operator produces from its raw result (`produce`, ADR
        /// 0020).
        pub #konst trait Produce<W: Typekin> {
            /// The produced value.
            type Out;

            /// The produced value, or the raw result where `W` rejects it.
            fn produce(__raw: W::Raw) -> ::core::result::Result<Self::Out, W::Raw>;
        }

        /// The result as `W`, validated.
        pub struct Validated;

        /// The raw result itself (`produce = P`).
        pub struct RawResult;

        #konst impl<W: #typekin> Produce<W> for Validated
        where
            W::Raw: #raw_bound,
            #error_destruct
        {
            type Out = W;

            #[inline(always)]
            fn produce(__raw: W::Raw) -> ::core::result::Result<W, W::Raw> {
                return match W::try_construct(__raw) {
                    ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                    ::core::result::Result::Err(_) => ::core::result::Result::Err(__raw),
                };
            }
        }

        #konst impl<W: Typekin> Produce<W> for RawResult {
            type Out = W::Raw;

            #[inline(always)]
            fn produce(__raw: W::Raw) -> ::core::result::Result<W::Raw, W::Raw> {
                return ::core::result::Result::Ok(__raw);
            }
        }

        /// A wrapper whose operators report failure (the `checked` overlay,
        /// ADR 0008): the error a failing operator returns.
        pub #konst trait Reported: #typekin {
            /// `Option<Raw>`, or the enum of `error = Name`.
            type OpError;

            /// The error of a rejected raw result (`Some`) or of no result
            /// (`None`).
            fn op_error(__raw: ::core::option::Option<Self::Raw>) -> Self::OpError;
        }

        /// What a failing operator does.
        pub #konst trait Level<W: Typekin> {
            /// An operator's output, producing `T`.
            type Out<__T>;

            /// Whether failures are reported, computing with `report`.
            const REPORTS: ::core::primitive::bool;

            /// The output of a raw result.
            fn finish<P: #produce_w>(__raw: W::Raw) -> Self::Out<P::Out>
            #out_destruct_decl;

            /// The output of a raw result, `None` where there is none.
            fn finish_report<P: #produce_w>(
                __raw: ::core::option::Option<W::Raw>,
            ) -> Self::Out<P::Out>
            #out_destruct_decl;
        }

        /// Failures panic: with `W::FAILURE_VALUE` on a rejected result,
        /// `W::FAILURE_OVERFLOW` where there is none.
        pub struct Panics;

        /// Failures are an `Err` of the wrapper's `Reported::OpError`.
        pub struct Reports;

        #konst impl<W: Typekin> Level<W> for Panics {
            type Out<__T> = __T;

            const REPORTS: ::core::primitive::bool = false;

            #[inline(always)]
            #[track_caller]
            fn finish<P: #produce_w>(__raw: W::Raw) -> P::Out
            #out_destruct
            {
                return match P::produce(__raw) {
                    ::core::result::Result::Ok(__it) => __it,
                    ::core::result::Result::Err(_) => crate::fail(W::FAILURE_VALUE),
                };
            }

            #[inline(always)]
            #[track_caller]
            fn finish_report<P: #produce_w>(
                __raw: ::core::option::Option<W::Raw>,
            ) -> P::Out
            #out_destruct
            {
                return match __raw {
                    ::core::option::Option::Some(__raw) => match P::produce(__raw) {
                        ::core::result::Result::Ok(__it) => __it,
                        ::core::result::Result::Err(_) => crate::fail(W::FAILURE_VALUE),
                    },
                    ::core::option::Option::None => crate::fail(W::FAILURE_OVERFLOW),
                };
            }
        }

        #konst impl<W: #reported> Level<W> for Reports
        #op_error_destruct
        {
            type Out<__T> = ::core::result::Result<__T, W::OpError>;

            const REPORTS: ::core::primitive::bool = true;

            #[inline(always)]
            fn finish<P: #produce_w>(
                __raw: W::Raw,
            ) -> ::core::result::Result<P::Out, W::OpError>
            #out_destruct
            {
                return <Self as Level<W>>::finish_report::<P>(
                    ::core::option::Option::Some(__raw),
                );
            }

            #[inline(always)]
            fn finish_report<P: #produce_w>(
                __raw: ::core::option::Option<W::Raw>,
            ) -> ::core::result::Result<P::Out, W::OpError>
            #out_destruct
            {
                return match __raw {
                    ::core::option::Option::Some(__raw) => match P::produce(__raw) {
                        ::core::result::Result::Ok(__it) => ::core::result::Result::Ok(__it),
                        ::core::result::Result::Err(__raw) => ::core::result::Result::Err(
                            W::op_error(::core::option::Option::Some(__raw)),
                        ),
                    },
                    ::core::option::Option::None => {
                        ::core::result::Result::Err(W::op_error(::core::option::Option::None))
                    }
                };
            }
        }

        /// The hull a `Saturating` wrapper clamps into (ADR 0016).
        pub trait Saturation: Typekin {
            /// The least valid raw value.
            const FLOOR: Self::Raw;
            /// The greatest valid raw value.
            const CEILING: Self::Raw;
        }
    };
}

/// `Arith`, `ArithAmount`, and `ArithUnary`: an arithmetic's three forms
/// of an operator on raw values, and the arithmetic types.
fn arith_traits(variant: Variant) -> TokenStream {
    let konst = variant.konst();
    let forms = |args: TokenStream| {
        return quote! {
            /// The operator without `checked`: panics where it fails.
            fn compute(#args) -> W::Raw;
            /// The operator under `checked`: `None` where there is no
            /// result.
            fn report(#args) -> ::core::option::Option<W::Raw>;
            /// The operator's checked form (ADR 0021).
            fn checked(#args) -> ::core::option::Option<W::Raw>;
        };
    };
    let binary = forms(quote! { __lhs: W::Raw, __rhs: W::Raw });
    let amount = forms(quote! { __lhs: W::Raw, __rhs: ::core::primitive::u32 });
    let unary = forms(quote! { __lhs: W::Raw });
    let types = FACET_ARITHS.iter().map(|arith| {
        let name = format_ident!("{}", arith.name);
        let text = match arith.arithmetic {
            Some(Arithmetic::Primitive) => {
                "The raw operators, checked by rustc (`int`)."
            }
            Some(Arithmetic::PrimitiveWrapping) => {
                "Wrapping arithmetic (`circular`, `delta`, `wrapping`)."
            }
            Some(Arithmetic::Checked) => {
                "Checked arithmetic failing with `FAILURE_OVERFLOW`, or \
                `FAILURE_DIVISION_BY_ZERO` on a zero divisor (`sequential`, \
                `counter`)."
            }
            Some(Arithmetic::Saturating) => {
                "Saturating arithmetic clamped into `Saturation` \
                (`saturating`)."
            }
            None => "The float operators.",
        };
        let doc = doc(text);
        return quote! {
            #doc
            pub struct #name;
        };
    });
    return quote! {
        /// How an arithmetic computes the binary operator `Op` on raw values.
        pub #konst trait Arith<W: Typekin, Op> {
            #binary
        }

        /// How an arithmetic computes the shift `Op` by a raw amount.
        pub #konst trait ArithAmount<W: Typekin, Op> {
            #amount
        }

        /// How an arithmetic computes the unary operator `Op`.
        pub #konst trait ArithUnary<W: Typekin, Op> {
            #unary
        }

        #(#types)*
    };
}

/// `Some(value)`.
fn some(value: TokenStream) -> TokenStream {
    return quote! { ::core::option::Option::Some(#value) };
}

/// `value` when the divisor `rhs` is not zero, else `None`.
fn unless_zero(value: TokenStream) -> TokenStream {
    return quote! {
        if <W::Raw as crate::num::Int>::is_zero(__rhs) {
            ::core::option::Option::None
        }
        else {
            ::core::option::Option::Some(#value)
        }
    };
}

/// The primitive layer's bit method of a bitwise operator.
fn bit_method(spec: &OpSpec) -> TokenStream {
    let method = match spec.op {
        Op::BitAnd => "bit_and",
        Op::BitOr => "bit_or",
        Op::BitXor => "bit_xor",
        Op::Not => "bit_not",
        _ => unreachable!("only bit operators have a bit method"),
    };
    let method = format_ident!("{method}");
    return match spec.kind == OpKind::Unary {
        true => quote! { <W::Raw as crate::num::Int>::#method(__lhs) },
        false => quote! { <W::Raw as crate::num::Int>::#method(__lhs, __rhs) },
    };
}

/// `value` clamped into the wrapper's `Saturation` hull.
fn clamped(value: TokenStream) -> TokenStream {
    return quote! {
        {
            let __value = #value;
            if __value < W::FLOOR {
                W::FLOOR
            }
            else if __value > W::CEILING {
                W::CEILING
            }
            else {
                __value
            }
        }
    };
}

/// The core operator trait `spec`'s raw operator needs, as a bound on the
/// raw type.
fn core_bound(
    variant: Variant,
    spec: &OpSpec,
) -> TokenStream {
    let name = format_ident!("{}", spec.trait_name);
    let bound = match spec.kind {
        OpKind::Shift => {
            quote! { ::core::ops::#name<::core::primitive::u32, Output = W::Raw> }
        }
        _ => quote! { ::core::ops::#name<Output = W::Raw> },
    };
    return variant.bound(bound);
}

/// `arith`'s three forms of `spec`, with the bounds they need on the raw
/// type; `None` where the arithmetic has no such operator.
fn arith_bodies(
    variant: Variant,
    arith: &FacetArith,
    spec: &OpSpec,
) -> Option<([TokenStream; 3], Vec<TokenStream>)> {
    let int = variant.bound(quote! { crate::num::Int });
    let bitwise =
        matches!(spec.op, Op::BitAnd | Op::BitOr | Op::BitXor | Op::Not);
    let Some(arithmetic) = arith.arithmetic
    else {
        // Floats: the operator, which never fails to produce a result.
        if bitwise || spec.kind == OpKind::Shift {
            return None;
        }
        let value = raw_operator(spec);
        return Some((
            [
                value.clone(),
                some(value.clone()),
                some(value),
            ],
            vec![core_bound(variant, spec)],
        ));
    };
    if bitwise {
        if arithmetic == Arithmetic::Saturating {
            return None;
        }
        let value = bit_method(spec);
        return Some((
            [
                value.clone(),
                some(value.clone()),
                some(value),
            ],
            vec![int],
        ));
    }
    let checked = checked(spec);
    return match arithmetic {
        Arithmetic::Primitive => Some((
            [
                raw_operator(spec),
                checked.clone(),
                checked,
            ],
            vec![
                int,
                core_bound(variant, spec),
            ],
        )),
        Arithmetic::PrimitiveWrapping => {
            let value = computed(arithmetic, spec);
            let report = match is_division(spec) {
                true => unless_zero(value.clone()),
                false => some(value.clone()),
            };
            Some((
                [
                    value,
                    report.clone(),
                    report,
                ],
                vec![int],
            ))
        }
        Arithmetic::Checked => {
            // A zero divisor is division by zero; any other `None`
            // (`MIN / -1` too) overflowed.
            let zero = is_division(spec).then(|| {
                return quote! {
                    ::core::option::Option::None
                        if <W::Raw as crate::num::Int>::is_zero(__rhs) =>
                    {
                        crate::fail(W::FAILURE_DIVISION_BY_ZERO)
                    }
                };
            });
            let value = quote! {
                match #checked {
                    ::core::option::Option::Some(__value) => __value,
                    #zero
                    ::core::option::Option::None => crate::fail(W::FAILURE_OVERFLOW),
                }
            };
            Some((
                [
                    value,
                    checked.clone(),
                    checked,
                ],
                vec![int],
            ))
        }
        Arithmetic::Saturating => {
            if !matches!(
                spec.op,
                Op::Add | Op::Sub | Op::Mul | Op::Div | Op::Neg
            ) {
                return None;
            }
            let value = clamped(computed(Arithmetic::Saturating, spec));
            let report = match is_division(spec) {
                true => unless_zero(value.clone()),
                false => some(value.clone()),
            };
            let mut bounds = vec![
                int,
                variant.bound(quote! { ::core::cmp::PartialOrd }),
            ];
            if spec.op == Op::Neg {
                bounds.push(variant.bound(quote! { crate::num::SignedInt }));
            }
            Some((
                [
                    value,
                    report,
                    checked,
                ],
                bounds,
            ))
        }
    };
}

/// `arith`'s impl of its arithmetic trait for `spec`, where it has the
/// operator.
fn arith_impl(
    variant: Variant,
    arith: &FacetArith,
    spec: &OpSpec,
) -> Option<TokenStream> {
    let (
        [
            compute,
            report,
            checked,
        ],
        bounds,
    ) = arith_bodies(variant, arith, spec)?;
    let konst = variant.konst();
    let name = format_ident!("{}", arith.name);
    let op = format_ident!("{}", spec.trait_name);
    let (trait_name, args) = match spec.kind {
        OpKind::Arith | OpKind::Bitwise => {
            (quote! { Arith }, quote! { __lhs: W::Raw, __rhs: W::Raw })
        }
        OpKind::Shift => (
            quote! { ArithAmount },
            quote! { __lhs: W::Raw, __rhs: ::core::primitive::u32 },
        ),
        OpKind::Unary => (quote! { ArithUnary }, quote! { __lhs: W::Raw }),
    };
    let saturation = (arith.arithmetic == Some(Arithmetic::Saturating))
        .then(|| quote! { W: Saturation, });
    return Some(quote! {
        #konst impl<W: Typekin> #trait_name<W, op::#op> for #name
        where
            #saturation
            W::Raw: #(#bounds)+*,
        {
            #[inline(always)]
            #[track_caller]
            fn compute(#args) -> W::Raw {
                return #compute;
            }

            #[inline(always)]
            fn report(#args) -> ::core::option::Option<W::Raw> {
                return #report;
            }

            #[inline(always)]
            fn checked(#args) -> ::core::option::Option<W::Raw> {
                return #checked;
            }
        }
    });
}

/// The output types of an operator of `W`: `(output, value)`.
fn outputs(w: &TokenStream) -> (TokenStream, TokenStream) {
    let produced = quote! { <<#w as Aspects>::Produce as Produce<#w>>::Out };
    return (
        quote! { <<#w as Aspects>::Level as Level<#w>>::Out<#produced> },
        produced,
    );
}

/// The where clause every operator body needs in the nightly module: what
/// it drops is `const`.
fn body_destruct(
    variant: Variant,
    w: &TokenStream,
) -> TokenStream {
    let Some(destruct) = destruct(variant)
    else {
        return TokenStream::new();
    };
    return quote! {
        #w: #destruct,
        <<#w as Aspects>::Produce as Produce<#w>>::Out: #destruct,
        <#w as Typekin>::Raw: #destruct,
    };
}

/// The body of an operator with raw operands `lhs` (and `rhs`): `compute`
/// or `report` by the level, then the level's output; and the body of its
/// checked form.
fn bodies(
    w: &TokenStream,
    arith: &TokenStream,
    args: &TokenStream,
) -> (TokenStream, TokenStream) {
    let level = quote! { <<#w as Aspects>::Level as Level<#w>> };
    let produce = quote! { <#w as Aspects>::Produce };
    let value = quote! {
        return match #level::REPORTS {
            true => #level::finish_report::<#produce>(#arith::report(#args)),
            false => #level::finish::<#produce>(#arith::compute(#args)),
        };
    };
    let checked = quote! {
        return match #arith::checked(#args) {
            ::core::option::Option::Some(__raw) => match <#produce as Produce<#w>>::produce(__raw) {
                ::core::result::Result::Ok(__it) => ::core::option::Option::Some(__it),
                ::core::result::Result::Err(_) => ::core::option::Option::None,
            },
            ::core::option::Option::None => ::core::option::Option::None,
        };
    };
    return (value, checked);
}

/// Each checked form has its own opt-in. Only these extensions go in
/// the prelude, not the dispatch traits with the same method names.
struct CheckedExtensions {
    tokens: TokenStream,
    names: Vec<Ident>,
}

impl CheckedExtensions {
    fn push(
        &mut self,
        variant: Variant,
        spec: &OpSpec,
        method: TokenStream,
    ) {
        let konst = variant.konst();
        let name = format_ident!("Checked{}", spec.trait_name);
        let trait_doc = doc(&format!(
            "The `{}` method for `{}`. Import `typekin::prelude::*` \
            to call it. It is not `const` on stable Rust.",
            spec.checked.name(),
            spec.symbol,
        ));
        quote_into! { &mut self.tokens =>
            #trait_doc
            pub #konst trait #name<Token>: Sized {
                /// The produced value, or `None` if the operation or
                /// validation fails.
                #[inline(always)]
                #[track_caller]
                #method
            }
        };
        self.names.push(name);
    }
}

/// One selection per operator, sharing the wrapper and operand but not
/// the choice of body. Only `DefaultBody` enables the facet impl.
fn slot_group(
    variant: Variant,
    kind: OpKind,
    slots: &TokenStream,
    extensions: &mut CheckedExtensions,
) -> TokenStream {
    let konst = variant.konst();
    let aspects = variant.bound(quote! { Aspects });
    let family = match kind {
        OpKind::Arith => "arithmetic",
        OpKind::Bitwise => "bitwise",
        _ => unreachable!("only operand operators have slot groups"),
    };
    let group_doc = doc(&format!(
        "The {family} operators of a wrapper with right-hand side `Rhs`. \
        Each selects `DefaultBody`, `Override` or `Disabled`.",
    ));
    let rows = OPS.iter().filter(|spec| spec.kind == kind);
    let choices = rows.clone().map(|spec| {
        let op = format_ident!("{}", spec.trait_name);
        let doc = doc(&format!("The body selection for `{}`.", spec.symbol));
        return quote! {
            #doc
            type #op;
        };
    });
    let dispatch = rows.map(|spec| dispatch(variant, spec, slots, extensions));
    return quote! {
        #group_doc
        pub #konst trait #slots<Rhs, Token>: #aspects {
            #(#choices)*
        }

        #(#dispatch)*
    };
}

/// A binary operator's `{Op}Rhs` and its impl for every slot that opts in.
fn dispatch(
    variant: Variant,
    spec: &OpSpec,
    slots: &TokenStream,
    extensions: &mut CheckedExtensions,
) -> TokenStream {
    let konst = variant.konst();
    let op = format_ident!("{}", spec.trait_name);
    let rhs_trait = format_ident!("{}Rhs", spec.trait_name);
    let method = format_ident!("{}", spec.method);
    let checked = format_ident!("{}", spec.checked.name());
    let slot_bound =
        variant.bound(quote! { #slots<__R, Token, #op = DefaultBody> });
    let seal = variant.bound(quote! { Seal<W, Token> });
    let arith = variant.bound(quote! { Arith<W, op::#op> });
    let destruct = destruct(variant).map(|it| quote! { __R: #it, });
    let w = quote! { W };
    let (output, value) = outputs(&w);
    let body_destruct = body_destruct(variant, &w);
    let arith_path = quote! { <W::Arith as Arith<W, op::#op>> };
    let (body, checked_body) =
        bodies(&w, &arith_path, &quote! { __lhs, __rhs });
    let rhs_doc = doc(&format!(
        "The right-hand side `Rhs` of `{}` on a wrapper, under its \
        expansion's `Token`.",
        spec.symbol,
    ));
    let dispatch = quote! { #rhs_trait<__R, Token> };
    let bound = variant.bound(dispatch.clone());
    let forward = quote! {
        fn #checked<__R>(self, __rhs: __R)
            -> ::core::option::Option<<Self as #dispatch>::Value>
        where
            Self: #bound,
        {
            return <Self as #dispatch>::#checked(self, __rhs);
        }
    };
    extensions.push(variant, spec, forward);
    let operand = operand_dispatch(variant, spec, &rhs_trait, &method, &output);
    return quote! {
        #rhs_doc
        pub #konst trait #rhs_trait<Rhs, Token> {
            /// The operator's output.
            type Output;
            /// The checked form's value.
            type Value;

            /// The operator.
            fn #method(self, __rhs: Rhs) -> Self::Output;

            /// Its checked form: `None` where it fails.
            fn #checked(self, __rhs: Rhs) -> ::core::option::Option<Self::Value>;
        }

        #konst impl<W, __R, Token> #rhs_trait<__R, Token> for W
        where
            W: #slot_bound,
            __R: #seal,
            W::Arith: #arith,
            #destruct
            #body_destruct
        {
            type Output = #output;
            type Value = #value;

            #[inline(always)]
            #[track_caller]
            fn #method(self, __rhs: __R) -> Self::Output {
                let __lhs = <W as Typekin>::raw(self);
                let __rhs = <__R as Seal<W, Token>>::conversion(__rhs);
                #body
            }

            #[inline(always)]
            fn #checked(self, __rhs: __R) -> ::core::option::Option<Self::Value> {
                let __lhs = <W as Typekin>::raw(self);
                let __rhs = <__R as Seal<W, Token>>::conversion(__rhs);
                #checked_body
            }
        }

        #operand
    };
}

/// Put dispatch on the operand so a local supertrait bound implies it.
/// The wrapper still owns the computation, including proof overrides.
fn operand_dispatch(
    variant: Variant,
    spec: &OpSpec,
    rhs_trait: &Ident,
    method: &Ident,
    output: &TokenStream,
) -> TokenStream {
    let konst = variant.konst();
    let name = format_ident!("{}", spec.apply_trait());
    let apply = spec.apply_method();
    let bound = variant.bound(quote! {
        #rhs_trait<__R, Token, Output = #output>
    });
    let description = doc(&format!(
        "Operand-side dispatch for `{}`. Forwards to `W`'s `{rhs_trait}` \
         under its expansion's `Token`.",
        spec.symbol,
    ));
    return quote! {
        #description
        pub #konst trait #name<W: Aspects, Token>: Sized {
            /// Apply the operator with `Self` on the right.
            #[track_caller]
            fn #apply(__lhs: W, __rhs: Self) -> #output;
        }

        #konst impl<W: Aspects, __R, Token> #name<W, Token> for __R
        where
            W: #bound,
        {
            #[inline(always)]
            fn #apply(__lhs: W, __rhs: Self) -> #output {
                return #rhs_trait::<_, Token>::#method(__lhs, __rhs);
            }
        }
    };
}

/// `Unary` or `Shift` (by `kind`): the operators of that kind as default
/// methods of the wrapper, each where its arithmetic has it.
fn per_wrapper(
    variant: Variant,
    kind: OpKind,
    extensions: &mut CheckedExtensions,
) -> TokenStream {
    let konst = variant.konst();
    let aspects = variant.bound(quote! { Aspects });
    let w = quote! { Self };
    let (output, value) = outputs(&w);
    let body_destruct = body_destruct(variant, &w);
    let (name, arith_trait, parameter, amount, text) = match kind {
        OpKind::Unary => (
            quote! { Unary },
            quote! { ArithUnary },
            TokenStream::new(),
            TokenStream::new(),
            "The unary operators of a wrapper, under its expansion's `Token`.",
        ),
        _ => (
            quote! { Shift },
            quote! { ArithAmount },
            quote! { __rhs: ::core::primitive::u32, },
            quote! { __rhs },
            "The shifts of a wrapper by a raw amount, under its expansion's \
            `Token`.",
        ),
    };
    let trait_doc = doc(text);
    let args = quote! { __lhs, #amount };
    let dispatch = quote! { #name<Token> };
    let bound = variant.bound(dispatch.clone());
    let methods = OPS.iter().filter(|spec| spec.kind == kind).map(|spec| {
        let op = format_ident!("{}", spec.trait_name);
        let method = format_ident!("{}", spec.method);
        let checked = format_ident!("{}", spec.checked.name());
        let arith = variant.bound(quote! { #arith_trait<Self, op::#op> });
        let arith_path =
            quote! { <Self::Arith as #arith_trait<Self, op::#op>> };
        let (body, checked_body) = bodies(&w, &arith_path, &args);
        let method_doc = doc(&format!("`{}`.", spec.symbol));
        let checked_doc = doc(&format!(
            "`{}`'s checked form: `None` where it fails.",
            spec.symbol
        ));
        let bounds = quote! {
            Self::Arith: #arith,
            #body_destruct
        };
        let forward = quote! {
            fn #checked(self, #parameter) -> ::core::option::Option<#value>
            where
                Self: #bound,
                #bounds
            {
                return <Self as #dispatch>::#checked(self, #amount);
            }
        };
        extensions.push(variant, spec, forward);
        return quote! {
            #method_doc
            #[inline(always)]
            #[track_caller]
            fn #method(self, #parameter) -> #output
            where
                #bounds
            {
                let __lhs = <Self as Typekin>::raw(self);
                #body
            }

            #checked_doc
            #[inline(always)]
            fn #checked(self, #parameter) -> ::core::option::Option<#value>
            where
                #bounds
            {
                let __lhs = <Self as Typekin>::raw(self);
                #checked_body
            }
        };
    });
    return quote! {
        #trait_doc
        pub #konst trait #name<Token>: #aspects {
            #(#methods)*
        }
    };
}
