// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! `error = Name`: generated error types instead of the raw value and `()`,
//! each with a fixed message that names the type and its validation. The
//! message is static; `Display` appends the rejected value after `: ` and
//! names the function that rejects it. `noun` words the messages for your users.

use typekin::prelude::*;

fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|it| it.is_ascii_lowercase() || it == b'-');
}

fn is_short(value: &str) -> bool {
    return value.len() <= 16;
}

fn is_alphanumeric(value: &str) -> bool {
    return value.chars().all(|it| it.is_ascii_alphanumeric());
}

const fn is_multiple_of_five(value: u32) -> bool {
    return value.is_multiple_of(5);
}

#[doc(hidden)]
mod interval_ms {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `200..=60000`, storage = `NonZeroU32`"]
    pub struct IntervalMs(core::num::NonZeroU32);

    #[doc(hidden)]
    pub struct IntervalMsItems;

    #[doc = " Why a [`IntervalMs`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum IntervalMsError {
        Invalid(u32),
    }
    impl IntervalMsError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "IntervalMs: value not in 200..=60000",
            };
        }
    }
    impl core::fmt::Display for IntervalMsError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter
                        .write_str("IntervalMs: value not in 200..=60000: ")?;
                    write!(formatter, "{}", value)
                }
            };
        }
    }
    impl core::error::Error for IntervalMsError {}
    #[doc = " Why text did not parse as a [`IntervalMs`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct IntervalMsParseError;

    impl IntervalMsParseError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "IntervalMs: text not a u32 or value not in 200..=60000";
        }
    }
    impl core::fmt::Display for IntervalMsParseError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str(
                "IntervalMs: text not a u32 or value not in 200..=60000",
            );
        }
    }
    impl core::error::Error for IntervalMsParseError {}
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_interval_ms_5a1be919d44d7dc1 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match IntervalMs::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <IntervalMs as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 6493039584930004417u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "IntervalMs: literal not in 200..=60000: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_5A1BE919D44D7DC1: IntervalMs = {
                #[allow(clippy::redundant_pattern)]
                let value = match IntervalMs::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <IntervalMs as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 6493039584930004417u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "IntervalMs: literal not in 200..=60000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_5A1BE919D44D7DC1
        }};
    }
    #[doc = " A compile-time checked [`IntervalMs`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_interval_ms_5a1be919d44d7dc1 as interval_ms;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<IntervalMs, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for IntervalMs {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for IntervalMs {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<IntervalMs> for IntervalMs {}
        impl typekin::facet::MathSlots<IntervalMs, Token> for IntervalMs {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Override;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<IntervalMs> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for IntervalMs
        where
            T: typekin::facet::Math<IntervalMs, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<IntervalMs> for IntervalMs {}
        impl typekin::facet::BitSlots<IntervalMs, Token> for IntervalMs {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<IntervalMs> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for IntervalMs
        where
            T: typekin::facet::Bit<IntervalMs, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl IntervalMs {
            pub const BITS: u32 = u32::BITS;
        }
        impl IntervalMs {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).isqrt(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).to_be(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).to_le(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return IntervalMsItems::result_or_panic(u32::from_be(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return IntervalMsItems::result_or_panic(u32::from_le(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return IntervalMsItems::result_or_panic(u32::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return IntervalMsItems::result_or_panic(u32::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return IntervalMsItems::result_or_panic(u32::from_le_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return IntervalMsItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => IntervalMsItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return IntervalMsItems::result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
        }
        impl IntervalMs {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> IntervalMs
            where
                T: typekin::facet::Make<IntervalMs, Token>,
            {
                return <T as typekin::facet::Make<IntervalMs, Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<IntervalMs, IntervalMsError>
            where
                T: typekin::facet::TryMake<
                        IntervalMs,
                        Token,
                        Rejection = IntervalMsError,
                    >,
            {
                return<T as typekin::facet::TryMake<IntervalMs, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (200 <= raw) & (raw <= 60000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u32) -> Self {
                let raw = if raw < 200 {
                    200
                }
                else if raw > 60000 {
                    60000
                }
                else {
                    raw
                };
                debug_assert!(
                    self::IntervalMsItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u32;
                let raw = if raw < 200 {
                    200
                }
                else if raw > 60000 {
                    60000
                }
                else {
                    raw
                };
                debug_assert!(
                    self::IntervalMsItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u32) -> Result<Self, IntervalMsError> {
                return if (it >= 200) & (it <= 60000) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(IntervalMsError::Invalid(it))
                };
            }
        }
        impl IntervalMsItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return (value >= 200) & (value <= 60000);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> IntervalMs {
                return if (it >= 200) & (it <= 60000) {
                    IntervalMs({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("IntervalMs: value not in 200..=60000")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u32) -> IntervalMs {
                debug_assert!(
                    self::IntervalMsItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return IntervalMs({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u32) -> IntervalMs {
                return if (value >= 200) & (value <= 60000) {
                    IntervalMs({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!(
                        "IntervalMs: operation result not in 200..=60000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u32) -> Option<IntervalMs> {
                return if (value >= 200) & (value <= 60000) {
                    Some(IntervalMs({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u32) -> Option<IntervalMs> {
                return Some(IntervalMsItems::proven(value));
            }
        }
        impl IntervalMs {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u32)
                    as u32;
            }
        }
        impl typekin::proof::IntKin for IntervalMs {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(200, 60000),
                    ]))
                    .with_extremes(
                        Self({
                            let value = 200;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "IntervalMs: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = 60000;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "IntervalMs: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        }),
                    )
                    .with_domain_dsl("200..=60000")
                    .with_declaration(6493039584930004417u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u32> for IntervalMs {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return <&u32 as From<&core::num::NonZeroU32>>::from(&self.0);
            }
        }
        impl core::str::FromStr for IntervalMs {
            type Err = IntervalMsParseError;
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(IntervalMsParseError);
                    }
                };
                return if (value >= 200) & (value <= 60000) {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(IntervalMsParseError)
                };
            }
        }
        impl From<IntervalMs> for usize {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<IntervalMs> for isize {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for u16 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for u32 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for u64 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for u128 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for i32 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for i64 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for i128 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for f32 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<IntervalMs> for f64 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<IntervalMs> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<IntervalMs> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<IntervalMs> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<IntervalMs> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl core::fmt::Debug for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("IntervalMs")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (200 <= raw) & (raw <= 60000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for IntervalMs {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (200 <= raw) & (raw <= 60000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    },
                    state,
                );
            }
        }
        impl typekin::facet::AddRhs<IntervalMs, Token> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(self);
                let rhs = IntervalMs::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = IntervalMsItems::or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(self);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<IntervalMs, Token> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(self);
                let rhs = IntervalMs::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = IntervalMsItems::or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(self);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => IntervalMsItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for IntervalMs
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =  < u32 as typekin::facet::Seal<IntervalMs, Token> > ::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for IntervalMs
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for IntervalMs {
            type Raw = u32;
            type Error = IntervalMsError;
            type Conversions = typekin::facet::conversions::U16;
            const FAILURE_VALUE: &'static str =
                "IntervalMs: value not in 200..=60000";
            const FAILURE_RESULT: &'static str =
                "IntervalMs: operation result not in 200..=60000";
            const FAILURE_MAP: &'static str =
                "IntervalMs: map result not in 200..=60000";
            const FAILURE_OVERFLOW: &'static str =
                "IntervalMs: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "IntervalMs: division by zero";
            const FAILURE_SYNTAX: &'static str = "IntervalMs: text not a u32";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u32) -> Result<Self, IntervalMsError> {
                return if (it >= 200) & (it <= 60000) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(IntervalMsError::Invalid(it))
                };
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (200 <= raw) & (raw <= 60000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::TryIntoPrim for IntervalMs {
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "32")]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
        }
        impl typekin::facet::CoreMath for IntervalMs {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return IntervalMsItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => IntervalMsItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for IntervalMs {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                false,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for IntervalMs {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for IntervalMs {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use interval_ms::IntervalMs;
#[allow(unused_imports)]
pub use interval_ms::IntervalMsError;
#[allow(unused_imports)]
pub use interval_ms::IntervalMsParseError;
#[allow(unused_imports)]
pub use interval_ms::interval_ms;

#[doc(hidden)]
mod retry_limit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=10`, storage = `#[repr(u8)]` enum"]
    pub struct RetryLimit(RetryLimitStorage);

    #[doc(hidden)]
    pub struct RetryLimitItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(u8)]
    enum RetryLimitStorage {
        V1 = 1,
        V2 = 2,
        V3 = 3,
        V4 = 4,
        V5 = 5,
        V6 = 6,
        V7 = 7,
        V8 = 8,
        V9 = 9,
        V10 = 10,
    }
    impl RetryLimitStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 10) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " Why a [`RetryLimit`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum RetryLimitError {
        Invalid(u8),
    }
    impl RetryLimitError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "retry limit not in 1..=10",
            };
        }
    }
    impl core::fmt::Display for RetryLimitError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str("retry limit not in 1..=10: ")?;
                    write!(formatter, "{}", value)
                }
            };
        }
    }
    impl core::error::Error for RetryLimitError {}
    #[doc = " Why text did not parse as a [`RetryLimit`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct RetryLimitParseError;

    impl RetryLimitParseError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "retry limit: text not a u8 or value not in 1..=10";
        }
    }
    impl core::fmt::Display for RetryLimitParseError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str(
                "retry limit: text not a u8 or value not in 1..=10",
            );
        }
    }
    impl core::error::Error for RetryLimitParseError {}
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_retry_limit_d76168b63e6297ed {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match RetryLimit::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <RetryLimit as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 15519800922835425261u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "retry limit: literal not in 1..=10: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_D76168B63E6297ED: RetryLimit = {
                #[allow(clippy::redundant_pattern)]
                let value = match RetryLimit::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <RetryLimit as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 15519800922835425261u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "retry limit: literal not in 1..=10: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_D76168B63E6297ED
        }};
    }
    #[doc = " A compile-time checked [`RetryLimit`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_retry_limit_d76168b63e6297ed as retry_limit;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<RetryLimit, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for RetryLimit {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for RetryLimit {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<RetryLimit> for RetryLimit {}
        impl typekin::facet::MathSlots<RetryLimit, Token> for RetryLimit {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Override;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<RetryLimit> for u8 {}
        impl<T> typekin::facet::MathSlots<T, Token> for RetryLimit
        where
            T: typekin::facet::Math<RetryLimit, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<RetryLimit> for RetryLimit {}
        impl typekin::facet::BitSlots<RetryLimit, Token> for RetryLimit {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<RetryLimit> for u8 {}
        impl<T> typekin::facet::BitSlots<T, Token> for RetryLimit
        where
            T: typekin::facet::Bit<RetryLimit, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl RetryLimit {
            pub const BITS: u32 = u8::BITS;
        }
        impl RetryLimit {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return RetryLimitItems::proven(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u8::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).to_be(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).to_le(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return RetryLimitItems::result_or_panic(u8::from_be(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return RetryLimitItems::result_or_panic(u8::from_le(
                    Self::raw(value),
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return RetryLimitItems::result_or_panic(u8::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return RetryLimitItems::result_or_panic(u8::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return RetryLimitItems::result_or_panic(u8::from_le_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return RetryLimitItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => RetryLimitItems::make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return RetryLimitItems::result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
        }
        impl RetryLimit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> RetryLimit
            where
                T: typekin::facet::Make<RetryLimit, Token>,
            {
                return <T as typekin::facet::Make<RetryLimit, Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<RetryLimit, RetryLimitError>
            where
                T: typekin::facet::TryMake<
                        RetryLimit,
                        Token,
                        Rejection = RetryLimitError,
                    >,
            {
                return<T as typekin::facet::TryMake<RetryLimit, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i8(self) -> i8 {
                return Self::raw(self) as i8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(
                    self::RetryLimitItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match RetryLimitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u8;
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(
                    self::RetryLimitItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match RetryLimitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, RetryLimitError> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = RetryLimitStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitError::Invalid(it));
            }
        }
        impl RetryLimitItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 10);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> RetryLimit {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = RetryLimitStorage::store(it) {
                        return RetryLimit(value);
                    }
                }
                core::panic!("retry limit not in 1..=10")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> RetryLimit {
                debug_assert!(
                    self::RetryLimitItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return RetryLimit(match RetryLimitStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u8) -> RetryLimit {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) = RetryLimitStorage::store(value) {
                        return RetryLimit(value);
                    }
                }
                core::panic!("retry limit: operation result not in 1..=10")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u8) -> Option<RetryLimit> {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) = RetryLimitStorage::store(value) {
                        return Some(RetryLimit(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u8) -> Option<RetryLimit> {
                return Some(RetryLimitItems::proven(value));
            }
        }
        impl RetryLimit {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl typekin::proof::IntKin for RetryLimit {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain =  typekin::proof::IntDomain::of_unsigned(u8::BITS).with_form(typekin::proof::IntForm::new(&[typekin::proof::IntPiece::new(1, 10)])).with_table(&const {
                    let mut table = [false;
                    256];
                    let mut index = 0;
                    while index<256 {
                        let value: u8 = index as u8;
                        table[index] = RetryLimitItems::is_valid(value);
                        index+=1;
                    }
                    table
                }).with_extremes(Self(match RetryLimitStorage::store(1){
                    Some(value) => value,
                    None => {
                        core::panic!("retry limit: value outside the stored range")
                    }
                }), Self(match RetryLimitStorage::store(10){
                    Some(value) => value,
                    None => {
                        core::panic!("retry limit: value outside the stored range")
                    }
                })).with_domain_dsl("1..=10").with_declaration(15519800922835425261u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for RetryLimit {
            type Err = RetryLimitParseError;
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(RetryLimitParseError);
                    }
                };
                if (value >= 1) & (value <= 10) {
                    if let Some(value) = RetryLimitStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitParseError);
            }
        }
        impl From<RetryLimit> for usize {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for isize {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for u8 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for u16 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for u32 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for u64 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for u128 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for i8 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for i16 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for i32 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for i64 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for i128 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for f32 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<RetryLimit> for f64 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("RetryLimit")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for RetryLimit {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl typekin::facet::AddRhs<RetryLimit, Token> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(self);
                let rhs = RetryLimit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = RetryLimitItems::or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(self);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<RetryLimit, Token> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(self);
                let rhs = RetryLimit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = RetryLimitItems::or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(self);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => RetryLimitItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for RetryLimit
        where
            u8: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::facet::Seal<RetryLimit, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for RetryLimit
        where
            u8: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for RetryLimit {
            type Raw = u8;
            type Error = RetryLimitError;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "retry limit not in 1..=10";
            const FAILURE_RESULT: &'static str =
                "retry limit: operation result not in 1..=10";
            const FAILURE_MAP: &'static str =
                "retry limit: map result not in 1..=10";
            const FAILURE_OVERFLOW: &'static str =
                "retry limit: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "retry limit: division by zero";
            const FAILURE_SYNTAX: &'static str = "retry limit: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, RetryLimitError> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = RetryLimitStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitError::Invalid(it));
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl typekin::facet::TryIntoPrim for RetryLimit {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::CoreBits for RetryLimit {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return RetryLimitItems::proven(Self::raw(self).isqrt());
            }
        }
        impl typekin::facet::CoreMath for RetryLimit {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return RetryLimitItems::proven(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => RetryLimitItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for RetryLimit {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for RetryLimit {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for RetryLimit {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use retry_limit::RetryLimit;
#[allow(unused_imports)]
pub use retry_limit::RetryLimitError;
#[allow(unused_imports)]
pub use retry_limit::RetryLimitParseError;
#[allow(unused_imports)]
pub use retry_limit::retry_limit;

#[doc(hidden)]
mod gauge {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `..=1000`, storage = `u32`"]
    pub struct Gauge(u32);

    #[doc(hidden)]
    pub struct GaugeItems;

    #[doc = " Why a [`Gauge`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum GaugeError {
        Invalid(u32),
        Arithmetic,
    }
    impl GaugeError {
        #[must_use]
        #[inline(always)]
        pub fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "Gauge: value not in ..=1000",
                Self::Arithmetic => {
                    "Gauge: operation has no result (overflow or division by zero)"
                }
            };
        }
    }
    impl core::fmt::Display for GaugeError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str("Gauge: value not in ..=1000: ")? ;
                    write!(formatter, "{}", value)
                }
                Self::Arithmetic => formatter.write_str("Gauge: operation has no result (overflow or division by zero)"),
            };
        }
    }
    impl core::error::Error for GaugeError {}
    #[doc = " Why text did not parse as a [`Gauge`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct GaugeParseError;

    impl GaugeParseError {
        #[must_use]
        #[inline(always)]
        pub fn message(&self) -> &'static str {
            return "Gauge: text not a u32 or value not in ..=1000";
        }
    }
    impl core::fmt::Display for GaugeParseError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter
                .write_str("Gauge: text not a u32 or value not in ..=1000");
        }
    }
    impl core::error::Error for GaugeParseError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Gauge, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Gauge {
            type Rights =
                typekin::facet::Rights<true, false, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for Gauge {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Gauge> for Gauge {}
        impl MathRhs<Gauge> for u32 {}
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<Gauge> for Gauge {}
        impl BitRhs<Gauge> for u32 {}
        impl Gauge {
            pub const BITS: u32 = u32::BITS;
        }
        impl Gauge {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl Gauge {
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Gauge, GaugeError>
            where
                T: typekin::facet::TryMake<
                        Gauge,
                        Token,
                        Rejection = GaugeError,
                    >,
            {
                return <T as typekin::facet::TryMake<Gauge, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            pub fn make_clamped(raw: u32) -> Self {
                let raw = if raw > 1000 { 1000 } else { raw };
                debug_assert!(
                    self::GaugeItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(raw);
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            pub fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u32;
                let raw = if raw > 1000 { 1000 } else { raw };
                debug_assert!(
                    self::GaugeItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(raw));
            }
            #[inline(always)]
            pub fn try_make(it: u32) -> Result<Self, GaugeError> {
                return if it <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(GaugeError::Invalid(it))
                };
            }
        }
        impl GaugeItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value <= 1000;
            }
            #[inline(always)]
            pub(self) fn or_err(it: Option<u32>) -> Result<Gauge, GaugeError> {
                let Some(it) = it
                else {
                    return Err(GaugeError::Arithmetic);
                };
                return if it <= 1000 {
                    Ok(Gauge(it))
                }
                else {
                    Err(GaugeError::Invalid(it))
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn make(value: u32) -> Option<Gauge> {
                return if value <= 1000 {
                    Some(Gauge(value))
                }
                else {
                    None
                };
            }
        }
        impl Gauge {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u32)
                    as u32;
            }
        }
        impl typekin::proof::IntKin for Gauge {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 1000),
                    ]))
                    .with_extremes(Self(u32::MIN), Self(1000))
                    .with_domain_dsl("..=1000")
                    .with_declaration(5940779059524678965u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<u32> for Gauge {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Gauge {
            type Err = GaugeParseError;
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(GaugeParseError);
                    }
                };
                return if value <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(GaugeParseError)
                };
            }
        }
        impl From<Gauge> for usize {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for isize {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for u16 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for u32 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for u64 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for u128 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for i16 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for i32 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for i64 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for i128 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for f32 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Gauge> for f64 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Gauge> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Gauge) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Gauge> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Gauge) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Gauge")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for Gauge {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    },
                    state,
                );
            }
        }
        impl typekin::facet::AddRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_add(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_add(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::AddRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = lhs.checked_add(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_add(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_add(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl typekin::facet::SubRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_sub(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = lhs.checked_sub(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_sub(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl typekin::facet::MulRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_mul(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_mul(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::MulRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = lhs.checked_mul(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_mul(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_mul(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl typekin::facet::DivRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_div(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_div(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = lhs.checked_div(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_div(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl typekin::facet::RemRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_rem(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_rem(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = lhs.checked_rem(rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_rem(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl typekin::facet::BitAndRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = Some(lhs & rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = Some(lhs & rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitand(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl typekin::facet::BitOrRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = Some(lhs | rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitor(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitOrRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = Some(lhs | rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitor(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs | rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl typekin::facet::BitXorRhs<Gauge, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                let value = Some(lhs ^ rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitxor(
                self,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs = Gauge::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitXorRhs<u32, Token> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                let value = Some(lhs ^ rhs);
                let value = GaugeItems::or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitxor(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs ^ rhs) {
                    Some(value) => GaugeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl core::ops::Shl<u32> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs.checked_shl(rhs);
                return GaugeItems::or_err(value);
            }
        }
        impl core::ops::Shr<u32> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs.checked_shr(rhs);
                return GaugeItems::or_err(value);
            }
        }
        impl core::ops::Not for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = Some(!lhs);
                return GaugeItems::or_err(value);
            }
        }
        impl core::fmt::Binary for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for Gauge
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::facet::Seal<Gauge, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Gauge
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Gauge {
            type Raw = u32;
            type Error = GaugeError;
            type Conversions = typekin::facet::Targets<
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
            >;
            const FAILURE_VALUE: &'static str = "Gauge: value not in ..=1000";
            const FAILURE_RESULT: &'static str =
                "Gauge: operation result not in ..=1000";
            const FAILURE_MAP: &'static str =
                "Gauge: map result not in ..=1000";
            const FAILURE_OVERFLOW: &'static str = "Gauge: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Gauge: division by zero";
            const FAILURE_SYNTAX: &'static str = "Gauge: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, GaugeError> {
                return if it <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(GaugeError::Invalid(it))
                };
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::TryIntoPrim for Gauge {
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
        }
        impl typekin::facet::TypekinCore for Gauge {
            type Operations = typekin::facet::CoreOps<
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for Gauge {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Reports;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::Reported for Gauge {
            type OpError = GaugeError;
            #[inline(always)]
            fn op_error(raw: Option<u32>) -> GaugeError {
                return match raw {
                    Some(it) => GaugeError::Invalid(it),
                    None => GaugeError::Arithmetic,
                };
            }
        }
        impl typekin::facet::TypekinMath<Token> for Gauge {
            type Operations = typekin::facet::MathOps<
                false,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use gauge::Gauge;
#[allow(unused_imports)]
pub use gauge::GaugeError;
#[allow(unused_imports)]
pub use gauge::GaugeParseError;

#[doc(hidden)]
mod slug {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Slug(String);

    #[doc = " Why a [`Slug`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct SlugError;

    impl SlugError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "Slug: value rejected by is_slug";
        }
    }
    impl core::fmt::Display for SlugError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str("Slug: value rejected by is_slug");
        }
    }
    impl core::error::Error for SlugError {}
    #[doc(hidden)]
    pub struct SlugItems;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl SlugItems {
            #[inline]
            fn check(value: &str) -> Result<(), SlugError> {
                return if SlugItems::is_valid(value) {
                    Ok(())
                }
                else {
                    Err(SlugError)
                };
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                super::is_slug(value)
            }
        }
        impl Slug {
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, SlugError> {
                return match SlugItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, SlugError> {
                return match SlugItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, SlugError>
            where
                F: FnOnce(&mut String),
            {
                let mut value = self.0;
                function(&mut value);
                return Self::try_make(value);
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> String {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Slug {
            #[must_use]
            #[inline(always)]
            pub const fn as_str(&self) -> &str {
                return self.0.as_str();
            }
            #[must_use]
            #[inline(always)]
            pub const fn as_bytes(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.as_str().len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.as_str().is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl typekin::facet::Typekin for Slug {
            type Raw = String;
            type Error = SlugError;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "Slug: value rejected by is_slug";
            const FAILURE_RESULT: &'static str =
                "Slug: operation result rejected by is_slug";
            const FAILURE_MAP: &'static str =
                "Slug: map result rejected by is_slug";
            const FAILURE_OVERFLOW: &'static str = "Slug: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Slug: division by zero";
            const FAILURE_SYNTAX: &'static str = "Slug: text not ";
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, SlugError> {
                let value = it;
                return match SlugItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl typekin::facet::Text for Slug {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl typekin::facet::TextString for Slug {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl typekin::facet::TextEdit for Slug {}
        impl core::ops::Add<&str> for Slug {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match self.map(|value| value.push_str(text)) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "Slug: text addition result rejected by is_slug"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Slug {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Slug {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Slug {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Slug {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Slug {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Slug")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Slug {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), state);
            }
        }
        impl PartialEq<str> for Slug {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for Slug {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
            }
        }
        impl From<Slug> for String {
            #[inline(always)]
            fn from(value: Slug) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for Slug {
            type Err = SlugError;
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, SlugError> {
                return match SlugItems::check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for Slug {
            type Error = SlugError;
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, SlugError> {
                return match SlugItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for Slug {
            type Error = SlugError;
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, SlugError> {
                return match SlugItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for Slug {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl typekin::proof::TextKin for Slug {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain::<Slug>::new(
                    typekin::proof::TextOwner::String,
                )
                .with_domain_dsl("domain = self::is_slug(_)")
                .with_declaration(15130790333964311067u64)
                .vouched()
            };
        }
    };
}
#[allow(unused_imports)]
pub use slug::Slug;
#[allow(unused_imports)]
pub use slug::SlugError;
const _: fn(Slug) -> String = Slug::into_inner;

#[doc(hidden)]
mod username {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Username(String);

    #[doc = " Why a [`Username`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum UsernameError {
        IsShort,
        IsAlphanumeric,
    }
    impl UsernameError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::IsShort { .. } => "Username: value rejected by is_short",
                Self::IsAlphanumeric { .. } => {
                    "Username: value rejected by is_alphanumeric"
                }
            };
        }
    }
    impl core::fmt::Display for UsernameError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::IsShort => {
                    formatter.write_str("Username: value rejected by is_short")
                }
                Self::IsAlphanumeric => formatter
                    .write_str("Username: value rejected by is_alphanumeric"),
            };
        }
    }
    impl core::error::Error for UsernameError {}
    #[doc(hidden)]
    pub struct UsernameItems;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl UsernameItems {
            #[inline]
            fn check(value: &str) -> Result<(), UsernameError> {
                if !super::is_short(value) {
                    return Err(UsernameError::IsShort);
                }
                if !super::is_alphanumeric(value) {
                    return Err(UsernameError::IsAlphanumeric);
                }
                return Ok(());
            }
        }
        impl Username {
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, UsernameError> {
                return match UsernameItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, UsernameError> {
                return match UsernameItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, UsernameError>
            where
                F: FnOnce(&mut String),
            {
                let mut value = self.0;
                function(&mut value);
                return Self::try_make(value);
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> String {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Username {
            #[must_use]
            #[inline(always)]
            pub const fn as_str(&self) -> &str {
                return self.0.as_str();
            }
            #[must_use]
            #[inline(always)]
            pub const fn as_bytes(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.as_str().len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.as_str().is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl typekin::facet::Typekin for Username {
            type Raw = String;
            type Error = UsernameError;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "Username: value rejected by is_short, is_alphanumeric";
            const FAILURE_RESULT: &'static str = "Username: operation result rejected by is_short, is_alphanumeric";
            const FAILURE_MAP: &'static str =
                "Username: map result rejected by is_short, is_alphanumeric";
            const FAILURE_OVERFLOW: &'static str =
                "Username: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Username: division by zero";
            const FAILURE_SYNTAX: &'static str = "Username: text not ";
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, UsernameError> {
                let value = it;
                return match UsernameItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl typekin::facet::Text for Username {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl typekin::facet::TextString for Username {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl typekin::facet::TextEdit for Username {}
        impl core::ops::Add<&str> for Username {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match self.map(|value| value.push_str(text)) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "Username: text addition result rejected by is_short, is_alphanumeric"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Username {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Username {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Username {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Username {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Username {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Username")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Username {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), state);
            }
        }
        impl PartialEq<str> for Username {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for Username {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
            }
        }
        impl From<Username> for String {
            #[inline(always)]
            fn from(value: Username) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for Username {
            type Err = UsernameError;
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, UsernameError> {
                return match UsernameItems::check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for Username {
            type Error = UsernameError;
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, UsernameError> {
                return match UsernameItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for Username {
            type Error = UsernameError;
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, UsernameError> {
                return match UsernameItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for Username {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl typekin::proof::TextKin for Username {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain::<Username>::new(
                    typekin::proof::TextOwner::String,
                )
                .with_domain_dsl(
                    "domain = self::is_short(_) & self::is_alphanumeric(_)",
                )
                .with_declaration(8510109815976066786u64)
                .vouched()
            };
        }
    };
}
#[allow(unused_imports)]
pub use username::Username;
#[allow(unused_imports)]
pub use username::UsernameError;
const _: fn(Username) -> String = Username::into_inner;

#[doc(hidden)]
mod step {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=100` ∩ `is_multiple_of_five`, storage = `#[repr(u32)]` enum"]
    pub struct Step(StepStorage);

    #[doc(hidden)]
    pub struct StepItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(u32)]
    enum StepStorage {
        V1 = 1,
        V2 = 2,
        V3 = 3,
        V4 = 4,
        V5 = 5,
        V6 = 6,
        V7 = 7,
        V8 = 8,
        V9 = 9,
        V10 = 10,
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
        V64 = 64,
        V65 = 65,
        V66 = 66,
        V67 = 67,
        V68 = 68,
        V69 = 69,
        V70 = 70,
        V71 = 71,
        V72 = 72,
        V73 = 73,
        V74 = 74,
        V75 = 75,
        V76 = 76,
        V77 = 77,
        V78 = 78,
        V79 = 79,
        V80 = 80,
        V81 = 81,
        V82 = 82,
        V83 = 83,
        V84 = 84,
        V85 = 85,
        V86 = 86,
        V87 = 87,
        V88 = 88,
        V89 = 89,
        V90 = 90,
        V91 = 91,
        V92 = 92,
        V93 = 93,
        V94 = 94,
        V95 = 95,
        V96 = 96,
        V97 = 97,
        V98 = 98,
        V99 = 99,
        V100 = 100,
    }
    impl StepStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u32) -> Option<Self> {
            if (1 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u32, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " Why a [`Step`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum StepError {
        Invalid(u32),
    }
    impl StepError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => {
                    "Step: value not in 1..=100 or rejected by is_multiple_of_five"
                }
            };
        }
    }
    impl core::fmt::Display for StepError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str(if!((*value>=1)&(*value<=100)){
                        "Step: value not in 1..=100: "
                    }else if!super::is_multiple_of_five(*value){
                        "Step: value rejected by is_multiple_of_five: "
                    }else {
                        "Step: value not in 1..=100 or rejected by is_multiple_of_five: "
                    })? ;
                    write!(formatter, "{}", value)
                }
            };
        }
    }
    impl core::error::Error for StepError {}
    impl StepError {
        #[doc = r" The name of the first function in the domain that"]
        #[doc = r" rejects the value; `None` where another check does. The"]
        #[doc = r" functions run again, so one that changes its answer can"]
        #[doc = r" hide the failure, but never blames another."]
        #[must_use]
        pub fn rejected_by(&self) -> Option<&'static str> {
            return match self {
                Self::Invalid(value) => {
                    if !((*value >= 1) & (*value <= 100)) {
                        None
                    }
                    else if !super::is_multiple_of_five(*value) {
                        Some("is_multiple_of_five")
                    }
                    else {
                        None
                    }
                }
            };
        }
    }
    #[doc = " Why text did not parse as a [`Step`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct StepParseError;

    impl StepParseError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "Step: text not a u32 or value not in 1..=100 or rejected by is_multiple_of_five";
        }
    }
    impl core::fmt::Display for StepParseError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str("Step: text not a u32 or value not in 1..=100 or rejected by is_multiple_of_five");
        }
    }
    impl core::error::Error for StepParseError {}
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_step_27ff7355cccb4770 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let value = match Step::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<Step as ::typekin::proof::IntKin> ::DOMAIN.declaration()==2882149098885695344u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Step: literal not in 1..=100 or rejected by is_multiple_of_five: ", ::core::stringify!($value)),),
                    };
                    value
                }
            }
        };
        ($value: expr) => {
            {
                const TYPEKIN_LIT_27FF7355CCCB4770: Step = {
                    #[allow(clippy::redundant_pattern)]let value = match Step::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<Step as ::typekin::proof::IntKin> ::DOMAIN.declaration()==2882149098885695344u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Step: literal not in 1..=100 or rejected by is_multiple_of_five: ", ::core::stringify!($value)),),
                    };
                    value
                };
                TYPEKIN_LIT_27FF7355CCCB4770
            }
        };
    }
    #[doc = " A compile-time checked [`Step`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_step_27ff7355cccb4770 as step;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Step, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Step {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for Step {
            type Rights =
                typekin::facet::Rights<false, false, true, true, true>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
            + typekin::facet::ApplyRem<W, Token>
        {
        }
        impl MathRhs<Step> for Step {}
        impl typekin::facet::MathSlots<Step, Token> for Step {
            type Add = typekin::facet::Override;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::Override;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        impl MathRhs<Step> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Step
        where
            T: typekin::facet::Math<Step, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::DefaultBody;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::DefaultBody;
            type Rem = typekin::facet::DefaultBody;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<Step> for Step {}
        impl typekin::facet::BitSlots<Step, Token> for Step {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Step> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Step
        where
            T: typekin::facet::Bit<Step, Token>,
        {
            type BitAnd = typekin::facet::DefaultBody;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Step {
            pub const BITS: u32 = u32::BITS;
        }
        impl Step {
            #[must_use]
            #[inline(always)]
            pub const fn count_ones(self) -> u32 {
                return Self::raw(self).count_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn count_zeros(self) -> u32 {
                return Self::raw(self).count_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_zeros(self) -> u32 {
                return Self::raw(self).leading_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_zeros(self) -> u32 {
                return Self::raw(self).trailing_zeros();
            }
            #[must_use]
            #[inline(always)]
            pub const fn leading_ones(self) -> u32 {
                return Self::raw(self).leading_ones();
            }
            #[must_use]
            #[inline(always)]
            pub const fn trailing_ones(self) -> u32 {
                return Self::raw(self).trailing_ones();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return StepItems::result_or_panic(Self::raw(self).isqrt());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_power_of_two(self) -> bool {
                return Self::raw(self).is_power_of_two();
            }
            #[must_use]
            #[inline(always)]
            pub const fn highest_one(self) -> Option<u32> {
                return Self::raw(self).highest_one();
            }
            #[must_use]
            #[inline(always)]
            pub const fn lowest_one(self) -> Option<u32> {
                return Self::raw(self).lowest_one();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog(
                self,
                base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog2(self) -> u32 {
                return Self::raw(self).ilog2();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn ilog10(self) -> u32 {
                return Self::raw(self).ilog10();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog(
                self,
                base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(base));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog2(self) -> Option<u32> {
                return Self::raw(self).checked_ilog2();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_ilog10(self) -> Option<u32> {
                return Self::raw(self).checked_ilog10();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).rotate_left(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).rotate_right(n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shl(Self::raw(right), n))
                } {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_funnel_shr(
                self,
                right: Self,
                n: u32,
            ) -> Option<Self> {
                return match if n >= u32::BITS {
                    None
                }
                else {
                    Some(Self::raw(self).funnel_shr(Self::raw(right), n))
                } {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u32>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return StepItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return StepItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return StepItems::result_or_panic(u32::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return StepItems::result_or_panic(u32::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return StepItems::result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return StepItems::result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return StepItems::result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return StepItems::result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                rhs: Self,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(rhs)))
                } {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                rhs: Self,
            ) -> Self {
                return StepItems::result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_multiple_of(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(rhs))
                {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
        }
        impl Step {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Step
            where
                T: typekin::facet::Make<Step, Token>,
            {
                return <T as typekin::facet::Make<Step, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Step, StepError>
            where
                T: typekin::facet::TryMake<Step, Token, Rejection = StepError>,
            {
                return <T as typekin::facet::TryMake<Step, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0 as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i8(self) -> i8 {
                return Self::raw(self) as i8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i64(self) -> i64 {
                return Self::raw(self) as i64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, StepError> {
                if (it >= 1) & (it <= 100) && super::is_multiple_of_five(it) {
                    if let Some(value) = StepStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(StepError::Invalid(it));
            }
        }
        impl StepItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return (value >= 1) & (value <= 100)
                    && super::is_multiple_of_five(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> Step {
                if (it >= 1) & (it <= 100) && super::is_multiple_of_five(it) {
                    if let Some(value) = StepStorage::store(it) {
                        return Step(value);
                    }
                }
                core::panic!(
                    "Step: value not in 1..=100 or rejected by is_multiple_of_five"
                )
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u32) -> Step {
                if (value >= 1) & (value <= 100)
                    && super::is_multiple_of_five(value)
                {
                    if let Some(value) = StepStorage::store(value) {
                        return Step(value);
                    }
                }
                core::panic!(
                    "Step: operation result not in 1..=100 or rejected by is_multiple_of_five"
                )
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u32) -> Option<Step> {
                if (value >= 1) & (value <= 100)
                    && super::is_multiple_of_five(value)
                {
                    if let Some(value) = StepStorage::store(value) {
                        return Some(Step(value));
                    }
                }
                return None;
            }
        }
        impl Step {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u32)
                    as u32;
            }
        }
        impl typekin::proof::IntKin for Step {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain =  typekin::proof::IntDomain::of_unsigned(u32::BITS).without_form("the domain of Step calls self::is_multiple_of_five, opaque to subdomain proofs").with_domain_dsl("1..=100 & self::is_multiple_of_five(_)").with_declaration(2882149098885695344u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Step {
            type Err = StepParseError;
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(StepParseError);
                    }
                };
                if (value >= 1) & (value <= 100)
                    && super::is_multiple_of_five(value)
                {
                    if let Some(value) = StepStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(StepParseError);
            }
        }
        impl From<Step> for usize {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for isize {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for u8 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for u16 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for u32 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for u64 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for u128 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for i8 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for i16 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for i32 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for i64 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for i128 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for f32 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Step> for f64 {
            #[inline(always)]
            fn from(value: Step) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Step {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Step").field(&(self.0 as u32)).finish();
            }
        }
        impl core::hash::Hash for Step {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u32), state);
            }
        }
        impl typekin::facet::AddRhs<Step, Token> for Step {
            type Output = Step;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Step,
            ) -> Self::Output {
                let lhs = Step::raw(self);
                let rhs = Step::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = StepItems::or_panic(value);
                return value;
            }
            type Value = Step;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Step,
            ) -> Option<Self::Value> {
                let lhs = Step::raw(self);
                let rhs = Step::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<Step, Token> for Step {
            type Output = Step;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Step,
            ) -> Self::Output {
                let lhs = Step::raw(self);
                let rhs = Step::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = StepItems::or_panic(value);
                return value;
            }
            type Value = Step;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: Step,
            ) -> Option<Self::Value> {
                let lhs = Step::raw(self);
                let rhs = Step::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => StepItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_rem(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitand(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_bitxor(self, rhs);
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Step {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for Step {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return typekin::facet::Shift::<Token>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for Step {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Step {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Step {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Step {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Step {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Step {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for Step
        where
            u32: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::facet::Seal<Step, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Step
        where
            u32: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl typekin::facet::Typekin for Step {
            type Raw = u32;
            type Error = StepError;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str =
                "Step: value not in 1..=100 or rejected by is_multiple_of_five";
            const FAILURE_RESULT: &'static str = "Step: operation result not in 1..=100 or rejected by is_multiple_of_five";
            const FAILURE_MAP: &'static str = "Step: map result not in 1..=100 or rejected by is_multiple_of_five";
            const FAILURE_OVERFLOW: &'static str = "Step: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Step: division by zero";
            const FAILURE_SYNTAX: &'static str = "Step: text not a u32";
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, StepError> {
                if (it >= 1) & (it <= 100) && super::is_multiple_of_five(it) {
                    if let Some(value) = StepStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(StepError::Invalid(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0 as u32;
            }
        }
        impl typekin::facet::TryIntoPrim for Step {
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
            }
            #[inline(always)]
            fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
        }
        impl typekin::facet::TypekinCore for Step {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
        impl typekin::facet::Aspects for Step {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Step {
            type Operations = typekin::facet::MathOps<
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use step::Step;
#[allow(unused_imports)]
pub use step::StepError;
#[allow(unused_imports)]
pub use step::StepParseError;
#[allow(unused_imports)]
pub use step::step;

fn interval(raw: u32) -> Result<IntervalMs, Box<dyn std::error::Error>> {
    // Every generated error is a `core::error::Error`.
    return Ok(IntervalMs::try_make(raw)?);
}

fn main() {
    // The enum carries the rejected raw value, in the size of `Result<_, u32>`.
    let rejected = IntervalMs::try_make(70000);
    assert_eq!(rejected.err(), Some(IntervalMsError::Invalid(70000)));
    assert_eq!(
        IntervalMsError::Invalid(70000).message(),
        "IntervalMs: value not in 200..=60000",
    );
    assert_eq!(
        IntervalMsError::Invalid(70000).to_string(),
        "IntervalMs: value not in 200..=60000: 70000",
    );

    // `noun` replaces `RetryLimit: value`.
    let limit = RetryLimit::try_make(50).unwrap_err();
    assert_eq!(limit.to_string(), "retry limit not in 1..=10: 50");

    // `FromStr` fails with a zero-sized error, as `()` does.
    let parsed = "soon".parse::<IntervalMs>();
    assert_eq!(parsed.err(), Some(IntervalMsParseError));
    assert_eq!(
        IntervalMsParseError.message(),
        "IntervalMs: text not a u32 or value not in 200..=60000",
    );

    // Under the `checked` overlay, a missing result is `Arithmetic`.
    let full = Gauge::try_make(1000).unwrap();
    assert_eq!((full + full).err(), Some(GaugeError::Invalid(2000)));
    let quotient = full / Gauge::try_make(0).unwrap();
    assert_eq!(quotient.err(), Some(GaugeError::Arithmetic));

    // Text errors are zero-sized too; the rejected candidate is dropped.
    let slug = Slug::try_from_str("kebab-case").unwrap();
    assert_eq!(slug.try_push('!').err(), Some(SlugError));

    // Several functions: the error has a variant for each.
    let name = Username::try_from_str("ada§").unwrap_err();
    assert_eq!(name, UsernameError::IsAlphanumeric);
    assert_eq!(
        name.to_string(),
        "Username: value rejected by is_alphanumeric",
    );

    // A numeric error finds the check that failed when it is asked.
    let step = Step::try_make(12).unwrap_err();
    assert_eq!(step.rejected_by(), Some("is_multiple_of_five"));
    assert_eq!(
        step.to_string(),
        "Step: value rejected by is_multiple_of_five: 12",
    );

    let error = interval(10).unwrap_err();
    println!("{error}");
}
