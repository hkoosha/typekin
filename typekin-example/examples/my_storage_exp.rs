// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Storage that gives `Option` a niche where the domain leaves one.
//! `storage = niche` stores the value in `NonZero` with an excluded value
//! moved onto 0 (here `!raw`, since `u32::MAX` is excluded): stable, one
//! instruction per read and write. `storage = pattern` (with
//! `with = nightly`) stores a nightly pattern type over the domain's hull:
//! free reads, every value past the hull a niche, but it needs
//! `#![feature(pattern_types)]` here, in the crate that declares the type.

#![feature(pattern_types)]

use core::mem::size_of;

#[doc(hidden)]
mod reading {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[doc = "\n\ndomain = `..=4000000000`, storage = `NonZeroU32` (`!raw`)"]
    pub struct Reading(core::num::NonZeroU32);

    #[doc(hidden)]
    pub struct ReadingItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_reading_357230987c50cc04 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Reading::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Reading as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 3851194062834027524u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Reading: literal not in ..=4_000_000_000: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_357230987C50CC04: Reading = {
                #[allow(clippy::redundant_pattern)]
                let value = match Reading::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Reading as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 3851194062834027524u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Reading: literal not in ..=4_000_000_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_357230987C50CC04
        }};
    }
    #[doc = " A compile-time checked [`Reading`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_reading_357230987c50cc04 as reading;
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
        typekin::facet::assert_layout::<Reading, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Reading {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u32)> for Reading {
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
        impl MathRhs<Reading> for Reading {}
        impl typekin::facet::MathSlots<Reading, Token> for Reading {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        impl MathRhs<Reading> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Reading
        where
            T: typekin::facet::Math<Reading, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<Reading> for Reading {}
        impl typekin::facet::BitSlots<Reading, Token> for Reading {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Reading> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Reading
        where
            T: typekin::facet::Bit<Reading, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Reading {
            pub const BITS: u32 = u32::BITS;
        }
        impl Reading {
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
                return ReadingItems::proven(Self::raw(self).isqrt());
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return ReadingItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return ReadingItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return ReadingItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return ReadingItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return ReadingItems::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => ReadingItems::make_proven(value),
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return ReadingItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return ReadingItems::result_or_panic(u32::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return ReadingItems::result_or_panic(u32::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return ReadingItems::result_or_panic(u32::from_ne_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return ReadingItems::result_or_panic(u32::from_be_bytes(
                    bytes,
                ));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return ReadingItems::result_or_panic(u32::from_le_bytes(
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
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ReadingItems::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ReadingItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => ReadingItems::make_proven(value),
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
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::proven(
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
                    Some(value) => ReadingItems::make_proven(value),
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
                return ReadingItems::result_or_panic(Self::raw(self).pow(exp));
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
                return ReadingItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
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
                return ReadingItems::result_or_panic(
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
                    Some(value) => ReadingItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Reading {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Reading
            where
                T: typekin::facet::Make<Reading, Token>,
            {
                return <T as typekin::facet::Make<Reading, Token>>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Reading, u32>
            where
                T: typekin::facet::TryMake<Reading, Token, Rejection = u32>,
            {
                return<T as typekin::facet::TryMake<Reading, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = {
                        let raw: u32 = self.0.get();
                        !raw
                    };
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 4000000000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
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
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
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
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as u32 == r && t < 4294967296.0 {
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
                let raw = if raw > 4000000000 { 4000000000 } else { raw };
                debug_assert!(
                    self::ReadingItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value = {
                        let raw: u32 = raw;
                        !raw
                    };
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Reading: value outside the stored range")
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
                let raw = if raw > 4000000000 { 4000000000 } else { raw };
                debug_assert!(
                    self::ReadingItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value = {
                        let raw: u32 = raw;
                        !raw
                    };
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Reading: value outside the stored range")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return if it <= 4_000_000_000 {
                    Ok(Self({
                        let value = {
                            let raw: u32 = it;
                            !raw
                        };
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
        }
        impl ReadingItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value <= 4_000_000_000;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> Reading {
                return if it <= 4_000_000_000 {
                    Reading({
                        let value = {
                            let raw: u32 = it;
                            !raw
                        };
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Reading: value not in ..=4_000_000_000")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u32) -> Reading {
                debug_assert!(
                    self::ReadingItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Reading({
                    let value = {
                        let raw: u32 = raw;
                        !raw
                    };
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Reading: value outside the stored range")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u32) -> Reading {
                return if value <= 4_000_000_000 {
                    Reading({
                        let value = {
                            let raw: u32 = value;
                            !raw
                        };
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!(
                        "Reading: operation result not in ..=4_000_000_000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u32) -> Option<Reading> {
                return if value <= 4_000_000_000 {
                    Some(Reading({
                        let value = {
                            let raw: u32 = value;
                            !raw
                        };
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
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
            pub(self) const fn make_proven(value: u32) -> Option<Reading> {
                return Some(ReadingItems::proven(value));
            }
        }
        impl Reading {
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
        impl typekin::proof::IntKin for Reading {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u32::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 4000000000),
                    ]))
                    .with_extremes(
                        Self({
                            let value = {
                                let raw: u32 = u32::MIN;
                                !raw
                            };
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "Reading: value outside the stored range"
                                )
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = {
                                let raw: u32 = 4000000000;
                                !raw
                            };
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "Reading: value outside the stored range"
                                )
                            }
                            unsafe {
                                core::num::NonZeroU32::new_unchecked(value)
                            }
                        }),
                    )
                    .with_domain_dsl("..=4_000_000_000")
                    .with_declaration(3851194062834027524u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Reading {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 4_000_000_000 {
                    Ok(Self({
                        let value = {
                            let raw: u32 = value;
                            !raw
                        };
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Reading> for usize {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<Reading> for isize {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Reading> for u32 {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Reading> for u64 {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Reading> for u128 {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Reading> for i64 {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Reading> for i128 {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Reading> for f64 {
            #[inline(always)]
            fn from(value: Reading) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Reading> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<Reading> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Reading> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Reading> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Reading> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Reading> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Reading> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Reading> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Reading) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Reading")
                    .field(&{
                        let raw = {
                            let raw: u32 = self.0.get();
                            !raw
                        };
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 4000000000);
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
        impl core::hash::Hash for Reading {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = {
                            let raw: u32 = self.0.get();
                            !raw
                        };
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 4000000000);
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
        impl Ord for Reading {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return Ord::cmp(&Self::raw(*self), &Self::raw(*that));
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Reading {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Reading {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Reading, Token> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Reading,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                let value = lhs - rhs;
                let value = ReadingItems::or_panic(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Reading,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u32, Token> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                let value = lhs - rhs;
                let value = ReadingItems::or_panic(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Reading {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Reading {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Reading {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Reading {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Reading, Token> for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Reading,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                let value = lhs / rhs;
                let value = ReadingItems::proven(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Reading,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u32, Token> for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = ReadingItems::proven(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Reading {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Reading {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl typekin::facet::RemRhs<Reading, Token> for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Reading,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                let value = lhs % rhs;
                let value = ReadingItems::proven(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Reading,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u32, Token> for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = ReadingItems::proven(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Reading {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Reading {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl typekin::facet::BitAndRhs<Reading, Token> for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Reading,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                let value = lhs & rhs;
                let value = ReadingItems::proven(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Reading,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs = Reading::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u32, Token> for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                let value = lhs & rhs;
                let value = ReadingItems::proven(value);
                return value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Reading::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Reading {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Reading {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Reading {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Reading {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Reading {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Reading {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Reading {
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
        impl core::ops::ShlAssign<u32> for Reading {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Reading {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return ReadingItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Reading {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Reading {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for Reading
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
                    <u32 as typekin::facet::Seal<Reading, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Reading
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
        impl PartialOrd for Reading {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                return <Self as typekin::facet::Compare<Token>>::compare(
                    self,
                    rhs,
                );
            }
        }
        impl typekin::facet::Typekin for Reading {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str =
                "Reading: value not in ..=4_000_000_000";
            const FAILURE_RESULT: &'static str =
                "Reading: operation result not in ..=4_000_000_000";
            const FAILURE_MAP: &'static str =
                "Reading: map result not in ..=4_000_000_000";
            const FAILURE_OVERFLOW: &'static str =
                "Reading: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Reading: division by zero";
            const FAILURE_SYNTAX: &'static str = "Reading: text not a u32";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return if it <= 4_000_000_000 {
                    Ok(Self({
                        let value = {
                            let raw: u32 = it;
                            !raw
                        };
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return {
                    let raw = {
                        let raw: u32 = self.0.get();
                        !raw
                    };
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 4000000000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::CoreBits for Reading {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return ReadingItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return ReadingItems::proven(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Reading {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ReadingItems::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return ReadingItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return ReadingItems::proven(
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
                    Some(value) => ReadingItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Reading {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                true,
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
        impl typekin::facet::Aspects for Reading {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Reading {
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
                false,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use reading::Reading;
#[allow(unused_imports)]
pub use reading::reading;

#[doc(hidden)]
mod sample {
    #[repr(transparent)]
    #[doc = "\n\ndomain = `..=4000000000`, storage = `pattern_type!(u32 is 0..=4000000000)`"]
    pub struct Sample(pattern_type!(::core::primitive::u32 is 0..=4000000000));

    #[doc(hidden)]
    pub struct SampleItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_sample_2e08014ffea26be8 {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Sample::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Sample as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 3316902568644471784u64
                            );
                            value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Sample: literal not in ..=4_000_000_000: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_2E08014FFEA26BE8: Sample = {
                #[allow(clippy::redundant_pattern)]
                let value = match Sample::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Sample as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 3316902568644471784u64
                        );
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Sample: literal not in ..=4_000_000_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                value
            };
            TYPEKIN_LIT_2E08014FFEA26BE8
        }};
    }
    #[doc = " A compile-time checked [`Sample`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_sample_2e08014ffea26be8 as sample;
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
    impl Copy for Sample {}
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
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl Clone for Sample {
        #[inline(always)]
        fn clone(&self) -> Self {
            return Self(self.0);
        }
    }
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
        typekin::facet::assert_layout::<Sample, u32>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Sample {
            type Rights =
                typekin::facet::Rights<true, true, false, false, true>;
        }
        impl typekin::facet::Grant<(Token, u32)> for Sample {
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
        impl MathRhs<Sample> for Sample {}
        impl typekin::facet::MathSlots<Sample, Token> for Sample {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        impl MathRhs<Sample> for u32 {}
        impl<T> typekin::facet::MathSlots<T, Token> for Sample
        where
            T: typekin::facet::Math<Sample, Token>,
        {
            type Add = typekin::facet::DefaultBody;
            type Sub = typekin::facet::Override;
            type Mul = typekin::facet::DefaultBody;
            type Div = typekin::facet::Override;
            type Rem = typekin::facet::Override;
        }
        trait BitRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyBitAnd<W, Token>
            + typekin::facet::ApplyBitOr<W, Token>
            + typekin::facet::ApplyBitXor<W, Token>
        {
        }
        impl BitRhs<Sample> for Sample {}
        impl typekin::facet::BitSlots<Sample, Token> for Sample {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl BitRhs<Sample> for u32 {}
        impl<T> typekin::facet::BitSlots<T, Token> for Sample
        where
            T: typekin::facet::Bit<Sample, Token>,
        {
            type BitAnd = typekin::facet::Override;
            type BitOr = typekin::facet::DefaultBody;
            type BitXor = typekin::facet::DefaultBody;
        }
        impl Sample {
            pub const BITS: u32 = u32::BITS;
        }
        impl Sample {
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
                return SampleItems::proven(Self::raw(self).isqrt());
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return SampleItems::result_or_panic(
                    Self::raw(self).swap_bytes(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return SampleItems::result_or_panic(
                    Self::raw(self).reverse_bits(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return SampleItems::result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return SampleItems::result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return SampleItems::proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => SampleItems::make_proven(value),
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return SampleItems::result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return SampleItems::result_or_panic(u32::from_be(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return SampleItems::result_or_panic(u32::from_le(Self::raw(
                    value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return SampleItems::result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return SampleItems::result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return SampleItems::result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return SampleItems::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return SampleItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => SampleItems::make_proven(value),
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
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::proven(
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
                    Some(value) => SampleItems::make_proven(value),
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
                return SampleItems::result_or_panic(Self::raw(self).pow(exp));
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
                return SampleItems::result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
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
                return SampleItems::result_or_panic(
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
                    Some(value) => SampleItems::make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Sample {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Sample
            where
                T: typekin::facet::Make<Sample, Token>,
            {
                return <T as typekin::facet::Make<Sample, Token>>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Sample, u32>
            where
                T: typekin::facet::TryMake<Sample, Token, Rejection = u32>,
            {
                return <T as typekin::facet::TryMake<Sample, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return unsafe {
                    core::mem::transmute::<
                        pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        u32,
                    >(self.0)
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as u32 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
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
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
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
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as u32 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as u32 == r && t < 4294967296.0 {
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
                let raw = if raw > 4000000000 { 4000000000 } else { raw };
                debug_assert!(
                    self::SampleItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value: u32 = raw;
                    #[allow(unused_comparisons)]
                    let held = (0 <= value) & (value <= 4000000000);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute::<
                            u32,
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        >(value)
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
                let raw = rounded as u32;
                let raw = if raw > 4000000000 { 4000000000 } else { raw };
                debug_assert!(
                    self::SampleItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value: u32 = raw;
                    #[allow(unused_comparisons)]
                    let held = (0 <= value) & (value <= 4000000000);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute::<
                            u32,
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        >(value)
                    }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return if it <= 4_000_000_000 {
                    Ok(Self({
                        let value: u32 = it;
                        #[allow(unused_comparisons)]
                        let held = (0 <= value) & (value <= 4000000000);
                        if cfg!(debug_assertions) && !held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(value)
                        }
                    }))
                }
                else {
                    Err(it)
                };
            }
        }
        impl SampleItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u32) -> bool {
                return value <= 4_000_000_000;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u32) -> Sample {
                return if it <= 4_000_000_000 {
                    Sample({
                        let value: u32 = it;
                        #[allow(unused_comparisons)]
                        let held = (0 <= value) & (value <= 4000000000);
                        if cfg!(debug_assertions) && !held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(value)
                        }
                    })
                }
                else {
                    core::panic!("Sample: value not in ..=4_000_000_000")
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u32) -> Sample {
                debug_assert!(
                    self::SampleItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Sample({
                    let value: u32 = raw;
                    #[allow(unused_comparisons)]
                    let held = (0 <= value) & (value <= 4000000000);
                    if cfg!(debug_assertions) && !held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute::<
                            u32,
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        >(value)
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn result_or_panic(value: u32) -> Sample {
                return if value <= 4_000_000_000 {
                    Sample({
                        let value: u32 = value;
                        #[allow(unused_comparisons)]
                        let held = (0 <= value) & (value <= 4000000000);
                        if cfg!(debug_assertions) && !held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(value)
                        }
                    })
                }
                else {
                    core::panic!(
                        "Sample: operation result not in ..=4_000_000_000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make(value: u32) -> Option<Sample> {
                return if value <= 4_000_000_000 {
                    Some(Sample({
                        let value: u32 = value;
                        #[allow(unused_comparisons)]
                        let held = (0 <= value) & (value <= 4000000000);
                        if cfg!(debug_assertions) && !held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(value)
                        }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: u32) -> Option<Sample> {
                return Some(SampleItems::proven(value));
            }
        }
        impl Sample {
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
        impl typekin::proof::IntKin for Sample {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain =  typekin::proof::IntDomain::of_unsigned(u32::BITS).with_form(typekin::proof::IntForm::new(&[typekin::proof::IntPiece::new(0, 4000000000)])).with_extremes(Self({
                    let value: u32 =  u32::MIN;
                    #[allow(unused_comparisons)]
                    let held = (0<=value)&(value<=4000000000);
                    if cfg!(debug_assertions)&& !held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute:: < u32, pattern_type!(::core::primitive::u32 is 0..=4000000000)>(value)
                    }
                }), Self({
                    let value: u32 = 4000000000;
                    #[allow(unused_comparisons)]
                    let held = (0<=value)&(value<=4000000000);
                    if cfg!(debug_assertions)&& !held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute:: < u32, pattern_type!(::core::primitive::u32 is 0..=4000000000)>(value)
                    }
                })).with_domain_dsl("..=4_000_000_000").with_declaration(3316902568644471784u64);
                unsafe { domain.vouched() }
            };
        }
        impl core::str::FromStr for Sample {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 4_000_000_000 {
                    Ok(Self({
                        let value: u32 = value;
                        #[allow(unused_comparisons)]
                        let held = (0 <= value) & (value <= 4000000000);
                        if cfg!(debug_assertions) && !held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(value)
                        }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Sample> for usize {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<Sample> for isize {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Sample> for u32 {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Sample> for u64 {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Sample> for u128 {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Sample> for i64 {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Sample> for i128 {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Sample> for f64 {
            #[inline(always)]
            fn from(value: Sample) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Sample> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<Sample> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<Sample> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Sample> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Sample> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<Sample> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<Sample> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<Sample> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Sample) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl core::fmt::Debug for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Sample").field(&unsafe {
                    core::mem::transmute:: < pattern_type!(::core::primitive::u32 is 0..=4000000000), u32>(self.0)
                }).finish();
            }
        }
        impl core::hash::Hash for Sample {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &unsafe {
                        core::mem::transmute::<
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            u32,
                        >(self.0)
                    },
                    state,
                );
            }
        }
        impl Eq for Sample {}
        impl Ord for Sample {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return Ord::cmp(&Self::raw(*self), &Self::raw(*that));
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Sample {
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
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Sample {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Sample, Token> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Sample,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                let value = lhs - rhs;
                let value = SampleItems::or_panic(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Sample,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::SubRhs<u32, Token> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                let value = lhs - rhs;
                let value = SampleItems::or_panic(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_sub(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Sample {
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
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Sample {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Sample {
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
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Sample {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Sample, Token> for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Sample,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                let value = lhs / rhs;
                let value = SampleItems::proven(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Sample,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::DivRhs<u32, Token> for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                let value = lhs / rhs;
                let value = SampleItems::proven(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_div(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Sample {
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
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Sample {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl typekin::facet::RemRhs<Sample, Token> for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Sample,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                let value = lhs % rhs;
                let value = SampleItems::proven(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: Sample,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::RemRhs<u32, Token> for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                let value = lhs % rhs;
                let value = SampleItems::proven(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                return match lhs.checked_rem(rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Rem<T> for Sample {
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
        impl<T: MathRhs<Self>> core::ops::RemAssign<T> for Sample {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self % rhs;
            }
        }
        impl typekin::facet::BitAndRhs<Sample, Token> for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Sample,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                let value = lhs & rhs;
                let value = SampleItems::proven(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: Sample,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs = Sample::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::BitAndRhs<u32, Token> for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                let value = lhs & rhs;
                let value = SampleItems::proven(value);
                return value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                self,
                rhs: u32,
            ) -> Option<Self::Value> {
                let lhs = Sample::raw(self);
                let rhs =
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        rhs,
                    );
                return match Some(lhs & rhs) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitAnd<T> for Sample {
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
        impl<T: BitRhs<Self>> core::ops::BitAndAssign<T> for Sample {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitOr<T> for Sample {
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
        impl<T: BitRhs<Self>> core::ops::BitOrAssign<T> for Sample {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T: BitRhs<Self>> core::ops::BitXor<T> for Sample {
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
        impl<T: BitRhs<Self>> core::ops::BitXorAssign<T> for Sample {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Sample {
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
        impl core::ops::ShlAssign<u32> for Sample {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Sample {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return SampleItems::proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Sample {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Sample {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return typekin::facet::Unary::<Token>::not(self);
            }
        }
        impl core::fmt::Binary for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<Sample> for Sample
        where
            Sample: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Sample,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <Sample as typekin::facet::Seal<Sample, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialEq<u32> for Sample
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
                    <u32 as typekin::facet::Seal<Sample, Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<Sample> for Sample
        where
            Sample: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Sample,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
            }
        }
        impl PartialOrd<u32> for Sample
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
        impl typekin::facet::Typekin for Sample {
            type Raw = u32;
            type Error = u32;
            type Conversions = typekin::facet::conversions::U32;
            const FAILURE_VALUE: &'static str =
                "Sample: value not in ..=4_000_000_000";
            const FAILURE_RESULT: &'static str =
                "Sample: operation result not in ..=4_000_000_000";
            const FAILURE_MAP: &'static str =
                "Sample: map result not in ..=4_000_000_000";
            const FAILURE_OVERFLOW: &'static str =
                "Sample: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Sample: division by zero";
            const FAILURE_SYNTAX: &'static str = "Sample: text not a u32";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return if it <= 4_000_000_000 {
                    Ok(Self({
                        let value: u32 = it;
                        #[allow(unused_comparisons)]
                        let held = (0 <= value) & (value <= 4000000000);
                        if cfg!(debug_assertions) && !held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(value)
                        }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return unsafe {
                    core::mem::transmute::<
                        pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        u32,
                    >(self.0)
                };
            }
        }
        impl typekin::facet::CoreBits for Sample {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn isqrt(self) -> Self {
                return SampleItems::proven(Self::raw(self).isqrt());
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return SampleItems::proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::CoreMath for Sample {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return SampleItems::proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return SampleItems::proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return SampleItems::proven(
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
                    Some(value) => SampleItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl typekin::facet::TypekinCore for Sample {
            type Operations = typekin::facet::CoreOps<
                true,
                true,
                true,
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
        impl typekin::facet::Aspects for Sample {
            type Arith = typekin::facet::Primitive;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::TypekinMath<Token> for Sample {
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
                false,
                false,
                true,
            >;
        }
    };
}
#[allow(unused_imports)]
pub use sample::Sample;
#[allow(unused_imports)]
pub use sample::sample;

fn main() {
    let reading = Reading::try_make(7).unwrap();
    let sample = Sample::try_make(7).unwrap();

    // `raw()` decodes: the stored bits are `!7`, which only `transmute`
    // or FFI would see.
    println!("{} {}", reading.raw(), sample.raw());

    // 4 bytes each; a plain `u32`-backed type takes 8 in an `Option`.
    println!("{}", size_of::<Option<Reading>>());
    // Pattern storage has a niche per excluded value: still 4 bytes.
    println!("{}", size_of::<Option<Option<Sample>>>());
}
