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
mod __reading {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=4_000_000_000`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `NonZeroU32`: it holds `!raw`, not the value, so the bit pattern 0 is invalid, and every read assumes `0..=4000000000` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u32` across FFI and build it with `try_make`. `storage = default` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct Reading(core::num::NonZeroU32);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_reading_357230987c50cc04 {
        (const $value: expr) => {
            const {
                match Reading::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_357230987c50cc04();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Reading: literal not in ..=4_000_000_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_357230987C50CC04: Reading =
                match Reading::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_357230987c50cc04();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Reading: literal not in ..=4_000_000_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_357230987C50CC04
        }};
    }
    #[doc = " Builds a [`Reading`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `reading!(value)` uses a `const` item, checked by `cargo check`; `reading!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_reading_357230987c50cc04 as reading;
    impl Reading {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_357230987c50cc04(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Reading>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Reading>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_reading(self) -> u32;
        }
        trait __Make: __Seal {
            fn make(self) -> Reading;

            fn try_make(self) -> Result<Reading, u32>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Reading {
            #[inline(always)]
            fn conv_reading(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl __Make for Reading {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Reading {
                let __raw = <Self as __Seal>::conv_reading(self);
                return Reading::_or_panic(__raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Reading, u32> {
                let __raw = <Self as __Seal>::conv_reading(self);
                return Reading::_try_make(__raw);
            }
        }
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_reading(self) -> u32 {
                return self as u32;
            }
        }
        impl __Bit for u32 {}
        impl __Math for u32 {}
        impl __Rel for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Reading,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Reading,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Reading {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl Reading {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            pub const fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(__bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).saturating_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_neg(self) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_neg()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).wrapping_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_proven(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).strict_shr(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_proven(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shl(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shr(__rhs as u32)
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some(!__lhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl Reading {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Reading
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Reading, u32>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let __raw = {
                        let __raw: u32 = self.0.get();
                        !__raw
                    };
                    #[allow(unused_comparisons)]
                    let __held = (0 <= __raw) & (__raw <= 4000000000);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u32>
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return if __value <= 4_000_000_000 {
                    Ok(Self({
                        let __value = {
                            let __raw: u32 = __value;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return if __value <= 4_000_000_000 {
                    Self({
                        let __value = {
                            let __raw: u32 = __value;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("Reading: map result not in ..=4_000_000_000")
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as u32 == __r && __t < 4294967296.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "..=4_000_000_000";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let __value = {
                    let __raw: u32 = u32::MIN;
                    !__raw
                };
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("Reading: value outside the stored range")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(__value) }
            });
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let __value = {
                    let __raw: u32 = 4000000000;
                    !__raw
                };
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("Reading: value outside the stored range")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(__value) }
            });
            #[doc = " `__raw` clamped into the domain `..=4_000_000_000`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u32) -> Self {
                let __raw = if __raw > 4000000000 {
                    4000000000
                }
                else {
                    __raw
                };
                debug_assert!(
                    (__raw <= (4_000_000_000)),
                    "typekin clamp violated",
                );
                return Self({
                    let __value = {
                        let __raw: u32 = __raw;
                        !__raw
                    };
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Reading: value outside the stored range")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `..=4_000_000_000`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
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
                let __raw = __rounded as u32;
                let __raw = if __raw > 4000000000 {
                    4000000000
                }
                else {
                    __raw
                };
                debug_assert!(
                    (__raw <= (4_000_000_000)),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let __value = {
                        let __raw: u32 = __raw;
                        !__raw
                    };
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Reading: value outside the stored range")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                return if __it <= 4_000_000_000 {
                    Ok(Self({
                        let __value = {
                            let __raw: u32 = __it;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u32) -> Self {
                return if __it <= 4_000_000_000 {
                    Self({
                        let __value = {
                            let __raw: u32 = __it;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("Reading: value not in ..=4_000_000_000")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(__it: u32) -> Result<Self, u32> {
                return if __it <= 4_000_000_000 {
                    Ok(Self({
                        let __value = {
                            let __raw: u32 = __it;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u32) -> Self {
                debug_assert!(
                    (__raw <= (4_000_000_000)),
                    "typekin closure proof violated",
                );
                return Self({
                    let __value = {
                        let __raw: u32 = __raw;
                        !__raw
                    };
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Reading: value outside the stored range")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4000000000u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u32) -> Option<Self> {
                return if __value <= 4_000_000_000 {
                    Some(Self({
                        let __value = {
                            let __raw: u32 = __value;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u32) -> Self {
                return if __value <= 4_000_000_000 {
                    Self({
                        let __value = {
                            let __raw: u32 = __value;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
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
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                return if __value <= 4_000_000_000 {
                    Some(Self({
                        let __value = {
                            let __raw: u32 = __value;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u32) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Reading {
            #[must_use]
            #[inline(always)]
            pub const fn lo16(self) -> u16 {
                return self.word0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi16(self) -> u16 {
                return self.word1();
            }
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
        impl core::str::FromStr for Reading {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if __value <= 4_000_000_000 {
                    Ok(Self({
                        let __value = {
                            let __raw: u32 = __value;
                            !__raw
                        };
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "Reading: value outside the stored range"
                            )
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for Reading {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for Reading {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u32> for Reading {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Reading {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Reading {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i64> for Reading {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Reading {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f64> for Reading {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<i8> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<f32> for Reading {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Reading")
                    .field(&{
                        let __raw = {
                            let __raw: u32 = self.0.get();
                            !__raw
                        };
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __raw) & (__raw <= 4000000000);
                        debug_assert!(
                            __held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(__held) };
                        __raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for Reading {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let __raw = {
                            let __raw: u32 = self.0.get();
                            !__raw
                        };
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __raw) & (__raw <= 4000000000);
                        debug_assert!(
                            __held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(__held) };
                        __raw
                    },
                    __state,
                );
            }
        }
        impl Eq for Reading {}
        impl Ord for Reading {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Reading> for Reading {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs + __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for Reading {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Reading> for Reading {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs - __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for Reading {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Reading> for Reading {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs * __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for Reading {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Reading::_proven(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Reading> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs / __rhs;
                let __value = Reading::_proven(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Reading::_proven(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Reading> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs % __rhs;
                let __value = Reading::_proven(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Reading {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Reading::_proven(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Reading> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs & __rhs;
                let __value = Reading::_proven(__value);
                return __value;
            }
            type Value = Reading;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Reading::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Reading> for Reading {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs | __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for Reading {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Reading,
                __rhs: Reading,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = Reading::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Reading> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Reading,
            ) -> Self::Output {
                return <Reading as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Reading> for Reading {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Reading,
            ) {
                *self = <Reading as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Reading,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Reading::_or_panic(__value);
                return __value;
            }
            type Value = Reading;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Reading,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Reading::raw(__lhs);
                let __rhs = __Seal::conv_reading(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Reading::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for Reading {
            type Output = Reading;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for Reading {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Reading {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for Reading {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for Reading {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_proven(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for Reading {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_proven(__value);
            }
        }
        impl core::ops::Not for Reading {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Reading {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u32> for Reading
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_reading(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u32> for Reading
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_reading(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as __Seal>::conv_reading(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as __Seal>::conv_reading(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as __Seal>::conv_reading(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as __Seal>::conv_reading(*__rhs);
            }
        }
        impl PartialOrd for Reading {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*__rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __reading::Reading;
#[allow(unused_imports)]
pub use __reading::reading;

#[doc(hidden)]
mod __sample {
    #[repr(transparent)]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=4_000_000_000`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `pattern_type!(u32 is 0..=4000000000)`: only the bit patterns of `0..=4000000000` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u32` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Sample(pattern_type!(::core::primitive::u32 is 0..=4000000000));

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_sample_2e08014ffea26be8 {
        (const $value: expr) => {
            const {
                match Sample::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_2e08014ffea26be8();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Sample: literal not in ..=4_000_000_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_2E08014FFEA26BE8: Sample =
                match Sample::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_2e08014ffea26be8();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Sample: literal not in ..=4_000_000_000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_2E08014FFEA26BE8
        }};
    }
    #[doc = " Builds a [`Sample`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `sample!(value)` uses a `const` item, checked by `cargo check`; `sample!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_sample_2e08014ffea26be8 as sample;
    impl Copy for Sample {}
    #[allow(clippy::expl_impl_clone_on_copy)]
    impl Clone for Sample {
        #[inline(always)]
        fn clone(&self) -> Self {
            return Self(self.0);
        }
    }
    impl Sample {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_2e08014ffea26be8(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Sample>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Sample>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_sample(self) -> u32;
        }
        trait __Make: __Seal {
            fn make(self) -> Sample;

            fn try_make(self) -> Result<Sample, u32>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Sample {
            #[inline(always)]
            fn conv_sample(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl __Make for Sample {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Sample {
                let __raw = <Self as __Seal>::conv_sample(self);
                return Sample::_or_panic(__raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Sample, u32> {
                let __raw = <Self as __Seal>::conv_sample(self);
                return Sample::_try_make(__raw);
            }
        }
        impl __Rel for Sample {}
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_sample(self) -> u32 {
                return self as u32;
            }
        }
        impl __Bit for u32 {}
        impl __Math for u32 {}
        impl __Rel for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Sample,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Sample,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Sample {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl Sample {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u32 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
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
                __base: Self,
            ) -> u32 {
                return Self::raw(self).ilog(Self::raw(__base));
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
                __base: Self,
            ) -> Option<u32> {
                return Self::raw(self).checked_ilog(Self::raw(__base));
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
            pub const fn rotate_left(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_left(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_left(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                __n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rotate_right(__n),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rotate_right(
                self,
                __n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(__n)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(__bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).saturating_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_saturating_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).saturating_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_add(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_add(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_sub(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_sub(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_neg(self) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_neg()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_mul(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(
                    Self::raw(self).wrapping_mul(Self::raw(__rhs)),
                ) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shl(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shl(__rhs)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).wrapping_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_pow(__exp)) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_proven(Self::raw(self).strict_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_mul(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).strict_rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shl(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shl(__rhs),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).strict_shr(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_pow(__exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_add(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_sub(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_mul(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_proven(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shl(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shl(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_proven(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_pow(
                self,
                __exp: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_pow(__exp);
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_multiple_of(
                self,
                __rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_power_of_two(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_ceil(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_ceil(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(__rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).div_ceil(Self::raw(__rhs)))
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_multiple_of(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).next_multiple_of(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next_multiple_of(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_next_multiple_of(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_add(
                self,
                __rhs: Self,
                __carry: bool,
            ) -> (Self, bool) {
                let (__value, __carry) =
                    Self::raw(self).carrying_add(Self::raw(__rhs), __carry);
                return (Self::_result_or_panic(__value), __carry);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn borrowing_sub(
                self,
                __rhs: Self,
                __borrow: bool,
            ) -> (Self, bool) {
                let (__value, __borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(__rhs), __borrow);
                return (Self::_result_or_panic(__value), __borrow);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul(
                self,
                __rhs: Self,
                __carry: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self)
                    .carrying_mul(Self::raw(__rhs), Self::raw(__carry));
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn carrying_mul_add(
                self,
                __rhs: Self,
                __carry: Self,
                __add: Self,
            ) -> (Self, Self) {
                let (__low, __high) = Self::raw(self).carrying_mul_add(
                    Self::raw(__rhs),
                    Self::raw(__carry),
                    Self::raw(__add),
                );
                return (
                    Self::_result_or_panic(__low),
                    Self::_result_or_panic(__high),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shl(__rhs as u32)
                } {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match if __rhs > u32::MAX as usize {
                    None
                }
                else {
                    __lhs.checked_shr(__rhs as u32)
                } {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some(!__lhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl Sample {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Sample
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Sample, u32>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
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
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u32>
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return if __value <= 4_000_000_000 {
                    Ok(Self({
                        let __value: u32 = __value;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
                        }
                    }))
                }
                else {
                    Err(__value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u32) -> u32,
            {
                let __value = __function(Self::raw(self));
                return if __value <= 4_000_000_000 {
                    Self({
                        let __value: u32 = __value;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
                        }
                    })
                }
                else {
                    core::panic!("Sample: map result not in ..=4_000_000_000")
                };
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                return Ok(Self::raw(self) as i64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u32;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as u32;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as u32 == __r && __t < 4294967296.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "..=4_000_000_000";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let __value: u32 = u32::MIN;
                #[allow(unused_comparisons)]
                let __held = (0 <= __value) & (__value <= 4000000000);
                if cfg!(debug_assertions) && !__held {
                    core::panic!("Sample: value outside the stored range")
                }
                unsafe {
                    core::mem::transmute::<
                        u32,
                        pattern_type!(::core::primitive::u32 is 0..=4000000000),
                    >(__value)
                }
            });
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let __value: u32 = 4000000000;
                #[allow(unused_comparisons)]
                let __held = (0 <= __value) & (__value <= 4000000000);
                if cfg!(debug_assertions) && !__held {
                    core::panic!("Sample: value outside the stored range")
                }
                unsafe {
                    core::mem::transmute::<
                        u32,
                        pattern_type!(::core::primitive::u32 is 0..=4000000000),
                    >(__value)
                }
            });
            #[doc = " `__raw` clamped into the domain `..=4_000_000_000`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u32) -> Self {
                let __raw = if __raw > 4000000000 {
                    4000000000
                }
                else {
                    __raw
                };
                debug_assert!(
                    (__raw <= (4_000_000_000)),
                    "typekin clamp violated",
                );
                return Self({
                    let __value: u32 = __raw;
                    #[allow(unused_comparisons)]
                    let __held = (0 <= __value) & (__value <= 4000000000);
                    if cfg!(debug_assertions) && !__held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute::<
                            u32,
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        >(__value)
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `..=4_000_000_000`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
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
                let __raw = __rounded as u32;
                let __raw = if __raw > 4000000000 {
                    4000000000
                }
                else {
                    __raw
                };
                debug_assert!(
                    (__raw <= (4_000_000_000)),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let __value: u32 = __raw;
                    #[allow(unused_comparisons)]
                    let __held = (0 <= __value) & (__value <= 4000000000);
                    if cfg!(debug_assertions) && !__held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute::<
                            u32,
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        >(__value)
                    }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                return if __it <= 4_000_000_000 {
                    Ok(Self({
                        let __value: u32 = __it;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
                        }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u32) -> Self {
                return if __it <= 4_000_000_000 {
                    Self({
                        let __value: u32 = __it;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
                        }
                    })
                }
                else {
                    core::panic!("Sample: value not in ..=4_000_000_000")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(__it: u32) -> Result<Self, u32> {
                return if __it <= 4_000_000_000 {
                    Ok(Self({
                        let __value: u32 = __it;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
                        }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u32) -> Self {
                debug_assert!(
                    (__raw <= (4_000_000_000)),
                    "typekin closure proof violated",
                );
                return Self({
                    let __value: u32 = __raw;
                    #[allow(unused_comparisons)]
                    let __held = (0 <= __value) & (__value <= 4000000000);
                    if cfg!(debug_assertions) && !__held {
                        core::panic!("Sample: value outside the stored range")
                    }
                    unsafe {
                        core::mem::transmute::<
                            u32,
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                        >(__value)
                    }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
            #[doc = r" The values this type can hold, for typekin's proofs:"]
            #[doc = r" `Some((modulus, pieces))`, each piece"]
            #[doc = r" `(residue, lo_negative, lo, hi_negative, hi)` holding"]
            #[doc = r" `lo, lo + modulus, …, hi` (ends in sign and magnitude,"]
            #[doc = r" zero never negative), sorted by `(residue, lo)`. `None`"]
            #[doc = r" where the values have no such form; `WITHIN_NO_FORM`"]
            #[doc = r" says why. Per pointer width where they differ."]
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4000000000u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u32) -> Option<Self> {
                return if __value <= 4_000_000_000 {
                    Some(Self({
                        let __value: u32 = __value;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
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
            pub(self) const fn _result_or_panic(__value: u32) -> Self {
                return if __value <= 4_000_000_000 {
                    Self({
                        let __value: u32 = __value;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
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
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                return if __value <= 4_000_000_000 {
                    Some(Self({
                        let __value: u32 = __value;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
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
            pub(self) const fn _make_proven(__value: u32) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Sample {
            #[must_use]
            #[inline(always)]
            pub const fn lo16(self) -> u16 {
                return self.word0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi16(self) -> u16 {
                return self.word1();
            }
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
        impl core::str::FromStr for Sample {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if __value <= 4_000_000_000 {
                    Ok(Self({
                        let __value: u32 = __value;
                        #[allow(unused_comparisons)]
                        let __held = (0 <= __value) & (__value <= 4000000000);
                        if cfg!(debug_assertions) && !__held {
                            core::panic!(
                                "Sample: value outside the stored range"
                            )
                        }
                        unsafe {
                            core::mem::transmute::<
                                u32,
                                pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            >(__value)
                        }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for Sample {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for Sample {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u32> for Sample {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Sample {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Sample {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i64> for Sample {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Sample {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f64> for Sample {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<i8> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<f32> for Sample {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("Sample").field(&unsafe {
                    core::mem::transmute:: < pattern_type!(::core::primitive::u32 is 0..=4000000000), u32>(self.0)
                }).finish();
            }
        }
        impl core::hash::Hash for Sample {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &unsafe {
                        core::mem::transmute::<
                            pattern_type!(::core::primitive::u32 is 0..=4000000000),
                            u32,
                        >(self.0)
                    },
                    __state,
                );
            }
        }
        impl Eq for Sample {}
        impl Ord for Sample {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Sample> for Sample {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs + __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for Sample {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Sample> for Sample {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs - __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for Sample {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Sample> for Sample {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs * __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for Sample {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Sample::_proven(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Sample> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs / __rhs;
                let __value = Sample::_proven(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Sample::_proven(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Sample> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs % __rhs;
                let __value = Sample::_proven(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Sample {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Sample::_proven(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Sample> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs & __rhs;
                let __value = Sample::_proven(__value);
                return __value;
            }
            type Value = Sample;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Sample::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Sample> for Sample {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs | __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for Sample {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Sample,
                __rhs: Sample,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = Sample::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Sample> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Sample,
            ) -> Self::Output {
                return <Sample as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Sample> for Sample {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Sample,
            ) {
                *self = <Sample as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Sample,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Sample::_or_panic(__value);
                return __value;
            }
            type Value = Sample;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Sample,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Sample::raw(__lhs);
                let __rhs = __Seal::conv_sample(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Sample::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for Sample {
            type Output = Sample;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for Sample {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <u32 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Sample {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShlAssign<usize> for Sample {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Shr<usize> for Sample {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_proven(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for Sample {
            #[doc = " Cannot fail validation: every result lies in the domain `..=4_000_000_000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_proven(__value);
            }
        }
        impl core::ops::Not for Sample {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Sample {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<Sample> for Sample
        where
            Sample: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &Sample,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <Sample as __Seal>::conv_sample(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialEq<u32> for Sample
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_sample(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<Sample> for Sample
        where
            Sample: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &Sample,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <Sample as __Seal>::conv_sample(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &Sample,
            ) -> bool {
                return Self::raw(*self)
                    < <Sample as __Seal>::conv_sample(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &Sample,
            ) -> bool {
                return Self::raw(*self)
                    <= <Sample as __Seal>::conv_sample(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &Sample,
            ) -> bool {
                return Self::raw(*self)
                    > <Sample as __Seal>::conv_sample(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &Sample,
            ) -> bool {
                return Self::raw(*self)
                    >= <Sample as __Seal>::conv_sample(*__rhs);
            }
        }
        impl PartialOrd<u32> for Sample
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u32 as __Seal>::conv_sample(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self) < <u32 as __Seal>::conv_sample(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as __Seal>::conv_sample(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self) > <u32 as __Seal>::conv_sample(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as __Seal>::conv_sample(*__rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __sample::Sample;
#[allow(unused_imports)]
pub use __sample::sample;

fn main() {
    let reading = Reading::try_make(7).unwrap();
    let sample = Sample::try_make(7).unwrap();

    // `raw()` decodes: the stored bits are `!7`, which only `transmute`
    // or FFI would see.
    println!("{} {}", reading.raw(), sample.raw());

    // 4 bytes each; a plain `u32` wrapper takes 8 in an `Option`.
    println!("{}", size_of::<Option<Reading>>());
    // Pattern storage has a niche per excluded value: still 4 bytes.
    println!("{}", size_of::<Option<Option<Sample>>>());
}
