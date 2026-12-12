//! Two domains: `domain` is what other types see, `refine` what this type
//! accepts. Validation, proofs, and storage follow `refine`; `Within`
//! targets, `into_*` conversions, `prove`, and the "Cannot fail validation"
//! doc lines follow `domain`, so narrowing `refine` never breaks them.

#[doc(hidden)]
mod __volume {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=63` (the published domain is `..=100`). An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `0..=63`: only the bit patterns of `0..=63` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Volume(__VolumeStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __VolumeStorage {
        V0 = 0,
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
    }
    impl __VolumeStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (0 <= __raw) & (__raw <= 63) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_volume_1869cced74f175d0 {
        (const $value: expr) => {
            const {
                match Volume::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_1869cced74f175d0();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Volume: literal not in ..=63: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_1869CCED74F175D0: Volume =
                match Volume::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_1869cced74f175d0();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Volume: literal not in ..=63: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_1869CCED74F175D0
        }};
    }
    #[doc = " Builds a [`Volume`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `volume!(value)` uses a `const` item, checked by `cargo check`; `volume!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_volume_1869cced74f175d0 as volume;
    impl Volume {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_1869cced74f175d0(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Volume>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Volume>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_volume(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> Volume;

            fn try_make(self) -> Result<Volume, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Volume {
            #[inline(always)]
            fn conv_volume(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for Volume {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Volume {
                let __raw = <Self as __Seal>::conv_volume(self);
                return Volume::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Volume, u8> {
                let __raw = <Self as __Seal>::conv_volume(self);
                return Volume::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_volume(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Volume {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl Volume {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).wrapping_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            pub const fn cast_signed(self) -> i8 {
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
        impl Volume {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Volume
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Volume, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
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
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Volume: map result not in ..=63")
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "..=63";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __VolumeStorage::__typekin_store(u8::MIN) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __VolumeStorage::__typekin_store(63) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `..=63`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw > 63 { 63 } else { __raw };
                debug_assert!((__raw <= (63)), "typekin clamp violated",);
                return Self(match __VolumeStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `..=63`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = __rounded as u8;
                let __raw = if __raw > 63 { 63 } else { __raw };
                debug_assert!((__raw <= (63)), "typekin clamp violated",);
                return Some(Self(
                    match __VolumeStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Volume: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if __it <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Volume: value not in ..=63")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u8) -> Self {
                debug_assert!(
                    (__raw <= (63)),
                    "typekin closure proof violated",
                );
                return Self(match __VolumeStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 100u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = __value <= 100;
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if __value <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                if __value <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Volume: operation result not in ..=63")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if __value <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u8) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Volume {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Volume {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if __value <= 63 {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for Volume {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Volume {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Volume {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Volume {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Volume {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Volume {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Volume {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Volume {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Volume {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Volume {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Volume {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Volume {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Volume {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Volume {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Volume")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Volume {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for Volume {}
        impl Ord for Volume {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Volume> for Volume {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs + __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for Volume {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Volume> for Volume {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs - __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for Volume {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Volume> for Volume {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs * __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for Volume {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs / __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs % __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs & __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Volume> for Volume {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs | __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for Volume {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Volume::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Volume> for Volume {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Volume::_or_panic(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for Volume {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Volume {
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
        impl core::ops::ShlAssign<usize> for Volume {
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
        impl core::ops::Shr<usize> for Volume {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
        impl core::ops::ShrAssign<usize> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
        impl core::ops::Not for Volume {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for Volume
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_volume(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for Volume
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_volume(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as __Seal>::conv_volume(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as __Seal>::conv_volume(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as __Seal>::conv_volume(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as __Seal>::conv_volume(*__rhs);
            }
        }
        impl PartialOrd for Volume {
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
pub use __volume::Volume;
#[allow(unused_imports)]
pub use __volume::volume;

#[doc(hidden)]
mod __level {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=1000` (the published domain is `..=1000`). An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `NonZeroU16`: the bit pattern 0 is invalid, and every read assumes `1..=1000` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct Level(core::num::NonZeroU16);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_level_066c6de0ed7f342e {
        (const $value: expr) => {
            const {
                match Level::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_066c6de0ed7f342e();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Level: literal not in 1..=1000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_066C6DE0ED7F342E: Level =
                match Level::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_066c6de0ed7f342e();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Level: literal not in 1..=1000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_066C6DE0ED7F342E
        }};
    }
    #[doc = " Builds a [`Level`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `level!(value)` uses a `const` item, checked by `cargo check`; `level!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_level_066c6de0ed7f342e as level;
    impl Level {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_066c6de0ed7f342e(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Level>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Level>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_level(self) -> u16;
        }
        trait __Make: __Seal {
            fn make(self) -> Level;

            fn try_make(self) -> Result<Level, u16>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Level {
            #[inline(always)]
            fn conv_level(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl __Make for Level {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Level {
                let __raw = <Self as __Seal>::conv_level(self);
                return Level::_or_panic(__raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Level, u16> {
                let __raw = <Self as __Seal>::conv_level(self);
                return Level::_try_make(__raw);
            }
        }
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_level(self) -> u16 {
                return self as u16;
            }
        }
        impl __Bit for u16 {}
        impl __Math for u16 {}
        impl __Rel for u16 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Level,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Level,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Level {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u16::BITS;
        }
        impl Level {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u16 {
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=1000` at every pointer width (proven by typekin at expansion)."]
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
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
                return Self::_result_or_panic(u16::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<u16>()]
            ) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<u16>()]
            ) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<u16>()]
            ) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(__bytes));
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=1000` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=1000` at every pointer width (proven by typekin at expansion)."]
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=1000` at every pointer width (proven by typekin at expansion)."]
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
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
            pub const fn cast_signed(self) -> i16 {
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
                    Some(__value) => Self::_make(__value),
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
        impl Level {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Level
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Level, u16>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let __raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let __held = (1 <= __raw) & (__raw <= 1000);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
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
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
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
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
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
            ) -> Result<Self, u16>
            where
                __F: FnOnce(u16) -> u16,
            {
                let __value = __function(Self::raw(self));
                return if (__value >= 1) & (__value <= 1000) {
                    Ok(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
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
                __F: FnOnce(u16) -> u16,
            {
                let __value = __function(Self::raw(self));
                return if (__value >= 1) & (__value <= 1000) {
                    Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("Level: map result not in 1..=1000")
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as u16;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u16;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=1000";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let __value = 1;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("Level: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(__value) }
            });
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let __value = 1000;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("Level: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(__value) }
            });
            #[doc = " `__raw` clamped into the domain `1..=1000`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u16) -> Self {
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 1000 {
                    1000
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (1000))),
                    "typekin clamp violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Level: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..=1000`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = __rounded as u16;
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 1000 {
                    1000
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (1000))),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Level: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(__it: u16) -> Result<Self, u16> {
                return if (__it >= 1) & (__it <= 1000) {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u16) -> Self {
                return if (__it >= 1) & (__it <= 1000) {
                    Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("Level: value not in 1..=1000")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(__it: u16) -> Result<Self, u16> {
                return if (__it >= 1) & (__it <= 1000) {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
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
            pub(self) const fn _proven(__raw: u16) -> Self {
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (1000))),
                    "typekin closure proof violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Level: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 1000u128)]));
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
            pub const fn within_read(__value: u16) -> Option<Self> {
                return if (__value >= 1) & (__value <= 1000) {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u16) -> Self {
                return if (__value >= 1) & (__value <= 1000) {
                    Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("Level: operation result not in 1..=1000")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u16) -> Option<Self> {
                return if (__value >= 1) & (__value <= 1000) {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u16) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Level {
            #[must_use]
            #[inline(always)]
            pub const fn lo8(self) -> u8 {
                return self.byte0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi8(self) -> u8 {
                return self.byte1();
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl AsRef<u16> for Level {
            #[doc = " Borrows out of `NonZero` storage by a pointer cast (typekin's `unsafe_code = allow`); once typekin's `rust-version` reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this becomes that safe conversion."]
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return {
                    let __non_zero: &core::num::NonZeroU16 = &self.0;
                    let __raw = unsafe {
                        &*core::ptr::from_ref(__non_zero).cast::<u16>()
                    };
                    debug_assert!(
                        *__raw == __non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    __raw
                };
            }
        }
        impl core::str::FromStr for Level {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u16 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if (__value >= 1) & (__value <= 1000) {
                    Ok(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Level: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl Into<usize> for Level {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Level {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u16> for Level {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Level {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Level {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Level {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i16> for Level {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Level {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Level {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Level {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Level {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Level {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<u8> for Level {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<i8> for Level {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl core::fmt::Debug for Level {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Level")
                    .field(&{
                        let __raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let __held = (1 <= __raw) & (__raw <= 1000);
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
        impl core::hash::Hash for Level {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let __raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let __held = (1 <= __raw) & (__raw <= 1000);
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
        impl Eq for Level {}
        impl Ord for Level {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs + __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs - __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs * __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs / __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs % __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs & __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs | __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Level,
                __rhs: Level,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Level,
                __rhs: Level,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = Level::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Level> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Level,
            ) -> Self::Output {
                return <Level as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Level> for Level {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Level,
            ) {
                *self = <Level as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Level,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Level::_or_panic(__value);
                return __value;
            }
            type Value = Level;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Level,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Level::raw(__lhs);
                let __rhs = __Seal::conv_level(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Level::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u16> for Level {
            type Output = Level;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u16,
            ) -> Self::Output {
                return <u16 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u16> for Level {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u16,
            ) {
                *self = <u16 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Level {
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
        impl core::ops::ShlAssign<usize> for Level {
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
        impl core::ops::Shr<usize> for Level {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for Level {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Not for Level {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Level {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Level {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Level {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Level {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u16> for Level
        where
            u16: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u16,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u16 as __Seal>::conv_level(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u16> for Level
        where
            u16: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u16 as __Seal>::conv_level(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as __Seal>::conv_level(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as __Seal>::conv_level(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as __Seal>::conv_level(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as __Seal>::conv_level(*__rhs);
            }
        }
        impl PartialOrd for Level {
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
pub use __level::Level;
#[allow(unused_imports)]
pub use __level::level;

#[doc(hidden)]
mod __prime {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `2..=100`, accepted by `is_prime`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `2..=100`: only the bit patterns of `2..=100` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Prime(__PrimeStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __PrimeStorage {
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
    impl __PrimeStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (2 <= __raw) & (__raw <= 100) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_prime_6e325d3318cb8165 {
        (const $value: expr) => {
            const {
                match Prime::try_make($value){
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_6e325d3318cb8165();
                        __value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Prime: literal not in 2..=100 or rejected by is_prime: ", ::core::stringify!($value)),),
                }
            }
        };
        ($value: expr) => {
            {
                const __TYPEKIN_LIT_6E325D3318CB8165: Prime = match Prime::try_make($value){
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_6e325d3318cb8165();
                        __value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("Prime: literal not in 2..=100 or rejected by is_prime: ", ::core::stringify!($value)),),
                };
                __TYPEKIN_LIT_6E325D3318CB8165
            }
        };
    }
    #[doc = " Builds a [`Prime`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `prime!(value)` uses a `const` item, checked by `cargo check`; `prime!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_prime_6e325d3318cb8165 as prime;
    impl Prime {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_6e325d3318cb8165(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Prime>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Prime>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_prime(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> Prime;

            fn try_make(self) -> Result<Prime, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Prime {
            #[inline(always)]
            fn conv_prime(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for Prime {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Prime {
                let __raw = <Self as __Seal>::conv_prime(self);
                return Prime::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Prime, u8> {
                let __raw = <Self as __Seal>::conv_prime(self);
                return Prime::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_prime(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Prime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Prime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Prime {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl Prime {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).isqrt());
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
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_neg());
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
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
            pub const fn cast_signed(self) -> i8 {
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
                    Some(__value) => Self::_make(__value),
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
        impl Prime {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Prime
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Prime, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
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
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if (__value >= 2) & (__value <= 100) && is_prime(__value) {
                    if let Some(__value) =
                        __PrimeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if (__value >= 2) & (__value <= 100) && is_prime(__value) {
                    if let Some(__value) =
                        __PrimeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "Prime: map result not in 2..=100 or rejected by is_prime"
                )
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 2) & (__it <= 100) && is_prime(__it) {
                    if let Some(__value) = __PrimeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if (__it >= 2) & (__it <= 100) && is_prime(__it) {
                    if let Some(__value) = __PrimeStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "Prime: value not in 2..=100 or rejected by is_prime"
                )
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 2) & (__it <= 100) && is_prime(__it) {
                    if let Some(__value) = __PrimeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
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
            )> = Some((1u128, &[(0u128, false, 2u128, false, 100u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = (__value >= 2) & (__value <= 100);
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if (__value >= 2) & (__value <= 100) && is_prime(__value) {
                    if let Some(__value) =
                        __PrimeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                if (__value >= 2) & (__value <= 100) && is_prime(__value) {
                    if let Some(__value) =
                        __PrimeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "Prime: operation result not in 2..=100 or rejected by is_prime"
                )
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if (__value >= 2) & (__value <= 100) && is_prime(__value) {
                    if let Some(__value) =
                        __PrimeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Prime {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Prime {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if (__value >= 2) & (__value <= 100) && is_prime(__value) {
                    if let Some(__value) =
                        __PrimeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for Prime {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Prime {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Prime {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Prime {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Prime {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Prime {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Prime {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Prime {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Prime {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Prime {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Prime {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Prime {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Prime {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Prime {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Prime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Prime")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Prime {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for Prime {}
        impl Ord for Prime {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs + __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs - __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs * __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs / __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs % __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs & __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs | __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Prime,
                __rhs: Prime,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = Prime::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Prime> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Prime,
            ) -> Self::Output {
                return <Prime as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Prime> for Prime {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Prime,
            ) {
                *self = <Prime as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Prime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Prime::_or_panic(__value);
                return __value;
            }
            type Value = Prime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Prime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Prime::raw(__lhs);
                let __rhs = __Seal::conv_prime(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Prime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for Prime {
            type Output = Prime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for Prime {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Prime {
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
        impl core::ops::ShlAssign<usize> for Prime {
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
        impl core::ops::Shr<usize> for Prime {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for Prime {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Not for Prime {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Prime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Prime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Prime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Prime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for Prime
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_prime(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for Prime
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_prime(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as __Seal>::conv_prime(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as __Seal>::conv_prime(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as __Seal>::conv_prime(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as __Seal>::conv_prime(*__rhs);
            }
        }
        impl PartialOrd for Prime {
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
pub use __prime::Prime;
#[allow(unused_imports)]
pub use __prime::prime;
#[doc(hidden)]
mod __small_prime {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=50`, accepted by `is_prime` (the published domain is `2..=100`). An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `0..=50`: only the bit patterns of `0..=50` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct SmallPrime(__SmallPrimeStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __SmallPrimeStorage {
        V0 = 0,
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
    }
    impl __SmallPrimeStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (0 <= __raw) & (__raw <= 50) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_small_prime_52b451a5476d1dbc {
        (const $value: expr) => {
            const {
                match SmallPrime::try_make($value){
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_52b451a5476d1dbc();
                        __value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("SmallPrime: literal not in ..=50 or rejected by is_prime: ", ::core::stringify!($value)),),
                }
            }
        };
        ($value: expr) => {
            {
                const __TYPEKIN_LIT_52B451A5476D1DBC: SmallPrime = match SmallPrime::try_make($value){
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_52b451a5476d1dbc();
                        __value
                    }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("SmallPrime: literal not in ..=50 or rejected by is_prime: ", ::core::stringify!($value)),),
                };
                __TYPEKIN_LIT_52B451A5476D1DBC
            }
        };
    }
    #[doc = " Builds a [`SmallPrime`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `small_prime!(value)` uses a `const` item, checked by `cargo check`; `small_prime!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_small_prime_52b451a5476d1dbc as small_prime;
    impl SmallPrime {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_52b451a5476d1dbc(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<SmallPrime>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<SmallPrime>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        type __TypekinWithinValue = (bool, u128);
        type __TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type __TypekinWithinForm<'a> = (u128, &'a [__TypekinWithinPiece]);
        enum __TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        const __TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        const fn __typekin_within_subset(
            __source: __TypekinWithinForm,
            __target: __TypekinWithinForm,
            __min: __TypekinWithinValue,
            __max: __TypekinWithinValue,
        ) -> __TypekinWithin {
            if let Some(__it) = __typekin_within_outside(__source, __min, __max)
            {
                return __TypekinWithin::Range(__it.0, __it.1);
            }
            let (__source_modulus, __source_pieces) = __source;
            let (__target_modulus, __target_pieces) = __target;
            let __divisor =
                __typekin_within_gcd(__source_modulus, __target_modulus);
            let __step = match (__source_modulus / __divisor)
                .checked_mul(__target_modulus)
            {
                Some(__it) => __it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            let __progressions = __step / __source_modulus;
            let __walks = match __progressions
                .checked_mul(__source_pieces.len() as u128)
            {
                Some(__it) => __it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            let __steps =
                match __walks.checked_mul(__target_pieces.len() as u128 + 1) {
                    Some(__it) => __it,
                    None => {
                        return __TypekinWithin::Budget(u128::MAX);
                    }
                };
            if __steps > __TYPEKIN_WITHIN_BUDGET {
                return __TypekinWithin::Budget(__steps);
            }
            let mut __least = None;
            let mut __index = 0;
            while __index < __source_pieces.len() {
                let (_, __lo_negative, __lo, __hi_negative, __hi) =
                    __source_pieces[__index];
                let mut __offset = 0;
                while __offset < __progressions {
                    if let Some(__point) = __typekin_within_walk(
                        (__lo_negative, __lo),
                        __offset * __source_modulus,
                        (__hi_negative, __hi),
                        __step,
                        __target,
                    ) {
                        __least = __typekin_within_least(__least, __point);
                    }
                    __offset += 1;
                }
                __index += 1;
            }
            return match __least {
                Some(__it) => __TypekinWithin::Domain(__it.0, __it.1),
                None => __TypekinWithin::Proven,
            };
        }
        const fn __typekin_within_outside(
            __form: __TypekinWithinForm,
            __min: __TypekinWithinValue,
            __max: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            let (__modulus, __pieces) = __form;
            let mut __least = None;
            let mut __index = 0;
            while __index < __pieces.len() {
                let (_, __lo_negative, __lo, __hi_negative, __hi) =
                    __pieces[__index];
                let (__lo, __hi) =
                    ((__lo_negative, __lo), (__hi_negative, __hi));
                if __typekin_within_less(__lo, __min) {
                    __least = __typekin_within_least(__least, __lo);
                }
                else if __typekin_within_less(__max, __hi) {
                    let __past =
                        match __typekin_within_after(__lo, __max, __modulus) {
                            Some(__it) => __it,
                            None => __hi,
                        };
                    __least = __typekin_within_least(__least, __past);
                }
                __index += 1;
            }
            return __least;
        }
        const fn __typekin_within_after(
            __start: __TypekinWithinValue,
            __bound: __TypekinWithinValue,
            __step: u128,
        ) -> Option<__TypekinWithinValue> {
            if __typekin_within_less(__bound, __start) {
                return Some(__start);
            }
            return match __typekin_within_gap(__start, __bound) {
                Some(__gap) => __typekin_within_jump(__start, __gap, __step),
                None => None,
            };
        }
        const fn __typekin_within_jump(
            __start: __TypekinWithinValue,
            __gap: u128,
            __step: u128,
        ) -> Option<__TypekinWithinValue> {
            let __jumps = match (__gap / __step).checked_add(1) {
                Some(__it) => __it,
                None => return None,
            };
            return match __jumps.checked_mul(__step) {
                Some(__jump) => __typekin_within_add(__start, __jump),
                None => None,
            };
        }
        const fn __typekin_within_least(
            __least: Option<__TypekinWithinValue>,
            __value: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            return match __least {
                Some(__it) if !__typekin_within_less(__value, __it) => {
                    Some(__it)
                }
                _ => Some(__value),
            };
        }
        const fn __typekin_within_walk(
            __lo: __TypekinWithinValue,
            __offset: u128,
            __end: __TypekinWithinValue,
            __step: u128,
            __target: __TypekinWithinForm,
        ) -> Option<__TypekinWithinValue> {
            let mut __point = match __typekin_within_add(__lo, __offset) {
                Some(__it) => __it,
                None => return None,
            };
            if __typekin_within_less(__end, __point) {
                return None;
            }
            let (__target_modulus, __pieces) = __target;
            let __residue = __typekin_within_residue(__point, __target_modulus);
            let mut __index = 0;
            while __index < __pieces.len() && __pieces[__index].0 < __residue {
                __index += 1;
            }
            loop {
                while __index < __pieces.len()
                    && __pieces[__index].0 == __residue
                    && __typekin_within_less(
                        (__pieces[__index].3, __pieces[__index].4),
                        __point,
                    )
                {
                    __index += 1;
                }
                if __index == __pieces.len()
                    || __pieces[__index].0 != __residue
                    || __typekin_within_less(
                        __point,
                        (__pieces[__index].1, __pieces[__index].2),
                    )
                {
                    return Some(__point);
                }
                let __gap = match __typekin_within_gap(
                    __point,
                    (__pieces[__index].3, __pieces[__index].4),
                ) {
                    Some(__it) => __it,
                    None => {
                        return Some(__point);
                    }
                };
                __point = match __typekin_within_jump(__point, __gap, __step) {
                    Some(__it) => __it,
                    None => {
                        return None;
                    }
                };
                if __typekin_within_less(__end, __point) {
                    return None;
                }
            }
        }
        const fn __typekin_within_less(
            __left: __TypekinWithinValue,
            __right: __TypekinWithinValue,
        ) -> bool {
            return match (__left.0, __right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => __left.1 < __right.1,
                (true, true) => __left.1 > __right.1,
            };
        }
        const fn __typekin_within_add(
            __value: __TypekinWithinValue,
            __delta: u128,
        ) -> Option<__TypekinWithinValue> {
            if !__value.0 {
                return match __value.1.checked_add(__delta) {
                    Some(__it) => Some((false, __it)),
                    None => None,
                };
            }
            if __delta >= __value.1 {
                return Some((false, __delta - __value.1));
            }
            return Some((true, __value.1 - __delta));
        }
        const fn __typekin_within_gap(
            __lo: __TypekinWithinValue,
            __hi: __TypekinWithinValue,
        ) -> Option<u128> {
            return match (__lo.0, __hi.0) {
                (false, false) => __hi.1.checked_sub(__lo.1),
                (true, true) => __lo.1.checked_sub(__hi.1),
                (true, false) => __lo.1.checked_add(__hi.1),
                (false, true) => None,
            };
        }
        const fn __typekin_within_residue(
            __value: __TypekinWithinValue,
            __modulus: u128,
        ) -> u128 {
            let __rest = __value.1 % __modulus;
            if __value.0 && __rest != 0 {
                return __modulus - __rest;
            }
            return __rest;
        }
        const fn __typekin_within_gcd(
            __left: u128,
            __right: u128,
        ) -> u128 {
            let (mut __left, mut __right) = (__left, __right);
            while __right != 0 {
                let __rest = __left % __right;
                __left = __right;
                __right = __rest;
            }
            return __left;
        }
        struct __TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl __TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                __text: &str,
            ) {
                let __bytes = __text.as_bytes();
                let mut __index = 0;
                while __index < __bytes.len() {
                    let __lead = __bytes[__index];
                    let __width = if __lead < 0x80 {
                        1
                    }
                    else if __lead >= 0xf0 {
                        4
                    }
                    else if __lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + __width > self.bytes.len() {
                        return;
                    }
                    let mut __offset = 0;
                    while __offset < __width {
                        self.bytes[self.len] = __bytes[__index + __offset];
                        self.len += 1;
                        __offset += 1;
                    }
                    __index += __width;
                }
            }
            const fn push_value(
                &mut self,
                __value: __TypekinWithinValue,
            ) {
                if __value.0 {
                    self.push("-");
                }
                let mut __digits = [0u8; 39];
                let mut __count = 0;
                let mut __rest = __value.1;
                loop {
                    __digits[__count] = b'0' + (__rest % 10) as u8;
                    __count += 1;
                    __rest /= 10;
                    if __rest == 0 {
                        break;
                    }
                }
                while __count > 0 && self.len < self.bytes.len() {
                    __count -= 1;
                    self.bytes[self.len] = __digits[__count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (__text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(__text) {
                    Ok(__it) => __it,
                    Err(_) => "",
                };
            }
        }
        const fn __typekin_within_refute(
            __head: &str,
            __value: __TypekinWithinValue,
        ) -> ! {
            let mut __text = __TypekinWithinText::new();
            __text.push(__head);
            __text.push_value(__value);
            core::panic!("{}", __text.as_str());
        }
        const fn __typekin_within_explain(
            __head: &str,
            __reason: &str,
        ) -> ! {
            let mut __text = __TypekinWithinText::new();
            __text.push(__head);
            __text.push(__reason);
            core::panic!("{}", __text.as_str());
        }
        const _: () = <SmallPrime>::__TYPEKIN_REFINE_PROOF;
        trait __Seal {
            fn conv_small_prime(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> SmallPrime;

            fn try_make(self) -> Result<SmallPrime, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for SmallPrime {
            #[inline(always)]
            fn conv_small_prime(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> SmallPrime {
                let __raw = <Self as __Seal>::conv_small_prime(self);
                return SmallPrime::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<SmallPrime, u8> {
                let __raw = <Self as __Seal>::conv_small_prime(self);
                return SmallPrime::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_small_prime(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: SmallPrime,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl SmallPrime {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl SmallPrime {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).rem_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).isqrt());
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
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_div_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_rem_euclid(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self)
                    .checked_rem_euclid(Self::raw(__rhs))
                {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                __rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__rhs))) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(__rhs)),
                );
            }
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
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(__rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_wrapping_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).wrapping_shr(__rhs)) {
                    Some(__value) => Self::_make(__value),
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_neg());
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(__rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                __rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_shr(__rhs),
                );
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                __rhs: Self,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(__rhs));
                return (Self::_result_or_panic(__value), __overflowed);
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                __rhs: u32,
            ) -> (Self, bool) {
                let (__value, __overflowed) =
                    Self::raw(self).overflowing_shr(__rhs);
                return (Self::_result_or_panic(__value), __overflowed);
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
            pub const fn cast_signed(self) -> i8 {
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
                    Some(__value) => Self::_make(__value),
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
        impl SmallPrime {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> SmallPrime
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<SmallPrime, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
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
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value <= 50 && is_prime(__value) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value <= 50 && is_prime(__value) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "SmallPrime: map result not in ..=50 or rejected by is_prime"
                )
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 50 && is_prime(__it) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if __it <= 50 && is_prime(__it) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "SmallPrime: value not in ..=50 or rejected by is_prime"
                )
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 50 && is_prime(__it) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc(hidden)]
            const __TYPEKIN_REFINE_PROOF: () = {
                let __pieces: &[(bool, u128, u128)] = &[(false, 0u128, 2u128)];
                let __step = 1u128 as u8;
                let mut __piece = 0usize;
                while __piece < __pieces.len() {
                    let (__negative, __magnitude, __members) =
                        __pieces[__piece];
                    let mut __value = if __negative {
                        (0 as u8).wrapping_sub(__magnitude as u8)
                    }
                    else {
                        __magnitude as u8
                    };
                    let mut __member = 0u128;
                    while __member < __members {
                        if is_prime(__value) {
                            __typekin_within_refute(
                                "SmallPrime: refine not within domain: value not in 2..=100 accepted by is_prime: ",
                                (false, __value as u128),
                            );
                        }
                        __value = __value.wrapping_add(__step);
                        __member += 1;
                    }
                    __piece += 1;
                }
            };
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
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
            )> = Some((1u128, &[(0u128, false, 2u128, false, 100u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = (__value >= 2) & (__value <= 100);
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if __value <= 50 && is_prime(__value) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                if __value <= 50 && is_prime(__value) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!(
                    "SmallPrime: operation result not in ..=50 or rejected by is_prime"
                )
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if __value <= 50 && is_prime(__value) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl SmallPrime {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for SmallPrime {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if __value <= 50 && is_prime(__value) {
                    if let Some(__value) =
                        __SmallPrimeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for SmallPrime {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for SmallPrime {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for SmallPrime {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for SmallPrime {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for SmallPrime {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for SmallPrime {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for SmallPrime {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for SmallPrime {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for SmallPrime {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for SmallPrime {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for SmallPrime {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for SmallPrime {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for SmallPrime {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for SmallPrime {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for SmallPrime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("SmallPrime")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for SmallPrime {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for SmallPrime {}
        impl Ord for SmallPrime {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs + __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs - __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs * __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs / __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs % __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs & __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs | __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: SmallPrime,
                __rhs: SmallPrime,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = SmallPrime::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<SmallPrime> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: SmallPrime,
            ) -> Self::Output {
                return <SmallPrime as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<SmallPrime> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: SmallPrime,
            ) {
                *self = <SmallPrime as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = SmallPrime::_or_panic(__value);
                return __value;
            }
            type Value = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: SmallPrime,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = SmallPrime::raw(__lhs);
                let __rhs = __Seal::conv_small_prime(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => SmallPrime::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for SmallPrime {
            type Output = SmallPrime;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for SmallPrime {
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
        impl core::ops::ShlAssign<usize> for SmallPrime {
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
        impl core::ops::Shr<usize> for SmallPrime {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::ops::ShrAssign<usize> for SmallPrime {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        impl core::ops::Not for SmallPrime {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for SmallPrime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for SmallPrime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for SmallPrime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for SmallPrime {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for SmallPrime
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_small_prime(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for SmallPrime
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_small_prime(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    < <u8 as __Seal>::conv_small_prime(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as __Seal>::conv_small_prime(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    > <u8 as __Seal>::conv_small_prime(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as __Seal>::conv_small_prime(*__rhs);
            }
        }
        impl PartialOrd for SmallPrime {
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
pub use __small_prime::SmallPrime;
#[allow(unused_imports)]
pub use __small_prime::small_prime;

const fn is_prime(raw: u8) -> bool {
    if raw < 2 {
        return false;
    }
    let mut divisor = 2;
    while divisor <= raw / divisor {
        if raw.is_multiple_of(divisor) {
            return false;
        }
        divisor += 1;
    }
    return true;
}

#[doc(hidden)]
mod __percent {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=100`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `0..=100`: only the bit patterns of `0..=100` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Percent(__PercentStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __PercentStorage {
        V0 = 0,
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
    impl __PercentStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (0 <= __raw) & (__raw <= 100) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_percent_6fb2e49ce6302edf {
        (const $value: expr) => {
            const {
                match Percent::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_6fb2e49ce6302edf();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_6FB2E49CE6302EDF: Percent =
                match Percent::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_6fb2e49ce6302edf();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_6FB2E49CE6302EDF
        }};
    }
    #[doc = " Builds a [`Percent`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `percent!(value)` uses a `const` item, checked by `cargo check`; `percent!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_percent_6fb2e49ce6302edf as percent;
    impl Percent {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_6fb2e49ce6302edf(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Percent>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Percent>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        type __TypekinWithinValue = (bool, u128);
        type __TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type __TypekinWithinForm<'a> = (u128, &'a [__TypekinWithinPiece]);
        enum __TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        const __TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        const fn __typekin_within_subset(
            __source: __TypekinWithinForm,
            __target: __TypekinWithinForm,
            __min: __TypekinWithinValue,
            __max: __TypekinWithinValue,
        ) -> __TypekinWithin {
            if let Some(__it) = __typekin_within_outside(__source, __min, __max)
            {
                return __TypekinWithin::Range(__it.0, __it.1);
            }
            let (__source_modulus, __source_pieces) = __source;
            let (__target_modulus, __target_pieces) = __target;
            let __divisor =
                __typekin_within_gcd(__source_modulus, __target_modulus);
            let __step = match (__source_modulus / __divisor)
                .checked_mul(__target_modulus)
            {
                Some(__it) => __it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            let __progressions = __step / __source_modulus;
            let __walks = match __progressions
                .checked_mul(__source_pieces.len() as u128)
            {
                Some(__it) => __it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            let __steps =
                match __walks.checked_mul(__target_pieces.len() as u128 + 1) {
                    Some(__it) => __it,
                    None => {
                        return __TypekinWithin::Budget(u128::MAX);
                    }
                };
            if __steps > __TYPEKIN_WITHIN_BUDGET {
                return __TypekinWithin::Budget(__steps);
            }
            let mut __least = None;
            let mut __index = 0;
            while __index < __source_pieces.len() {
                let (_, __lo_negative, __lo, __hi_negative, __hi) =
                    __source_pieces[__index];
                let mut __offset = 0;
                while __offset < __progressions {
                    if let Some(__point) = __typekin_within_walk(
                        (__lo_negative, __lo),
                        __offset * __source_modulus,
                        (__hi_negative, __hi),
                        __step,
                        __target,
                    ) {
                        __least = __typekin_within_least(__least, __point);
                    }
                    __offset += 1;
                }
                __index += 1;
            }
            return match __least {
                Some(__it) => __TypekinWithin::Domain(__it.0, __it.1),
                None => __TypekinWithin::Proven,
            };
        }
        const fn __typekin_within_outside(
            __form: __TypekinWithinForm,
            __min: __TypekinWithinValue,
            __max: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            let (__modulus, __pieces) = __form;
            let mut __least = None;
            let mut __index = 0;
            while __index < __pieces.len() {
                let (_, __lo_negative, __lo, __hi_negative, __hi) =
                    __pieces[__index];
                let (__lo, __hi) =
                    ((__lo_negative, __lo), (__hi_negative, __hi));
                if __typekin_within_less(__lo, __min) {
                    __least = __typekin_within_least(__least, __lo);
                }
                else if __typekin_within_less(__max, __hi) {
                    let __past =
                        match __typekin_within_after(__lo, __max, __modulus) {
                            Some(__it) => __it,
                            None => __hi,
                        };
                    __least = __typekin_within_least(__least, __past);
                }
                __index += 1;
            }
            return __least;
        }
        const fn __typekin_within_after(
            __start: __TypekinWithinValue,
            __bound: __TypekinWithinValue,
            __step: u128,
        ) -> Option<__TypekinWithinValue> {
            if __typekin_within_less(__bound, __start) {
                return Some(__start);
            }
            return match __typekin_within_gap(__start, __bound) {
                Some(__gap) => __typekin_within_jump(__start, __gap, __step),
                None => None,
            };
        }
        const fn __typekin_within_jump(
            __start: __TypekinWithinValue,
            __gap: u128,
            __step: u128,
        ) -> Option<__TypekinWithinValue> {
            let __jumps = match (__gap / __step).checked_add(1) {
                Some(__it) => __it,
                None => return None,
            };
            return match __jumps.checked_mul(__step) {
                Some(__jump) => __typekin_within_add(__start, __jump),
                None => None,
            };
        }
        const fn __typekin_within_least(
            __least: Option<__TypekinWithinValue>,
            __value: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            return match __least {
                Some(__it) if !__typekin_within_less(__value, __it) => {
                    Some(__it)
                }
                _ => Some(__value),
            };
        }
        const fn __typekin_within_walk(
            __lo: __TypekinWithinValue,
            __offset: u128,
            __end: __TypekinWithinValue,
            __step: u128,
            __target: __TypekinWithinForm,
        ) -> Option<__TypekinWithinValue> {
            let mut __point = match __typekin_within_add(__lo, __offset) {
                Some(__it) => __it,
                None => return None,
            };
            if __typekin_within_less(__end, __point) {
                return None;
            }
            let (__target_modulus, __pieces) = __target;
            let __residue = __typekin_within_residue(__point, __target_modulus);
            let mut __index = 0;
            while __index < __pieces.len() && __pieces[__index].0 < __residue {
                __index += 1;
            }
            loop {
                while __index < __pieces.len()
                    && __pieces[__index].0 == __residue
                    && __typekin_within_less(
                        (__pieces[__index].3, __pieces[__index].4),
                        __point,
                    )
                {
                    __index += 1;
                }
                if __index == __pieces.len()
                    || __pieces[__index].0 != __residue
                    || __typekin_within_less(
                        __point,
                        (__pieces[__index].1, __pieces[__index].2),
                    )
                {
                    return Some(__point);
                }
                let __gap = match __typekin_within_gap(
                    __point,
                    (__pieces[__index].3, __pieces[__index].4),
                ) {
                    Some(__it) => __it,
                    None => {
                        return Some(__point);
                    }
                };
                __point = match __typekin_within_jump(__point, __gap, __step) {
                    Some(__it) => __it,
                    None => {
                        return None;
                    }
                };
                if __typekin_within_less(__end, __point) {
                    return None;
                }
            }
        }
        const fn __typekin_within_less(
            __left: __TypekinWithinValue,
            __right: __TypekinWithinValue,
        ) -> bool {
            return match (__left.0, __right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => __left.1 < __right.1,
                (true, true) => __left.1 > __right.1,
            };
        }
        const fn __typekin_within_add(
            __value: __TypekinWithinValue,
            __delta: u128,
        ) -> Option<__TypekinWithinValue> {
            if !__value.0 {
                return match __value.1.checked_add(__delta) {
                    Some(__it) => Some((false, __it)),
                    None => None,
                };
            }
            if __delta >= __value.1 {
                return Some((false, __delta - __value.1));
            }
            return Some((true, __value.1 - __delta));
        }
        const fn __typekin_within_gap(
            __lo: __TypekinWithinValue,
            __hi: __TypekinWithinValue,
        ) -> Option<u128> {
            return match (__lo.0, __hi.0) {
                (false, false) => __hi.1.checked_sub(__lo.1),
                (true, true) => __lo.1.checked_sub(__hi.1),
                (true, false) => __lo.1.checked_add(__hi.1),
                (false, true) => None,
            };
        }
        const fn __typekin_within_residue(
            __value: __TypekinWithinValue,
            __modulus: u128,
        ) -> u128 {
            let __rest = __value.1 % __modulus;
            if __value.0 && __rest != 0 {
                return __modulus - __rest;
            }
            return __rest;
        }
        const fn __typekin_within_gcd(
            __left: u128,
            __right: u128,
        ) -> u128 {
            let (mut __left, mut __right) = (__left, __right);
            while __right != 0 {
                let __rest = __left % __right;
                __left = __right;
                __right = __rest;
            }
            return __left;
        }
        struct __TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl __TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                __text: &str,
            ) {
                let __bytes = __text.as_bytes();
                let mut __index = 0;
                while __index < __bytes.len() {
                    let __lead = __bytes[__index];
                    let __width = if __lead < 0x80 {
                        1
                    }
                    else if __lead >= 0xf0 {
                        4
                    }
                    else if __lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + __width > self.bytes.len() {
                        return;
                    }
                    let mut __offset = 0;
                    while __offset < __width {
                        self.bytes[self.len] = __bytes[__index + __offset];
                        self.len += 1;
                        __offset += 1;
                    }
                    __index += __width;
                }
            }
            const fn push_value(
                &mut self,
                __value: __TypekinWithinValue,
            ) {
                if __value.0 {
                    self.push("-");
                }
                let mut __digits = [0u8; 39];
                let mut __count = 0;
                let mut __rest = __value.1;
                loop {
                    __digits[__count] = b'0' + (__rest % 10) as u8;
                    __count += 1;
                    __rest /= 10;
                    if __rest == 0 {
                        break;
                    }
                }
                while __count > 0 && self.len < self.bytes.len() {
                    __count -= 1;
                    self.bytes[self.len] = __digits[__count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (__text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(__text) {
                    Ok(__it) => __it,
                    Err(_) => "",
                };
            }
        }
        const fn __typekin_within_refute(
            __head: &str,
            __value: __TypekinWithinValue,
        ) -> ! {
            let mut __text = __TypekinWithinText::new();
            __text.push(__head);
            __text.push_value(__value);
            core::panic!("{}", __text.as_str());
        }
        const fn __typekin_within_explain(
            __head: &str,
            __reason: &str,
        ) -> ! {
            let mut __text = __TypekinWithinText::new();
            __text.push(__head);
            __text.push(__reason);
            core::panic!("{}", __text.as_str());
        }
        const _: () = <Percent>::__TYPEKIN_WITHIN_PROOF_0;
        const _: () = <Percent>::__TYPEKIN_WITHIN_PROOF_1;
        trait __Seal {
            fn conv_percent(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> Percent;

            fn try_make(self) -> Result<Percent, u8>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Percent {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for Percent {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let __raw = <Self as __Seal>::conv_percent(self);
                return Percent::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Percent, u8> {
                let __raw = <Self as __Seal>::conv_percent(self);
                return Percent::_try_make(__raw);
            }
        }
        impl __Seal for Prime {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return <Prime>::raw(self) as u8;
            }
        }
        impl __Make for Prime {
            #[doc = " Cannot fail validation: every value of `Prime` lies in the domain of `Percent` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let __raw = <Self as __Seal>::conv_percent(self);
                return Percent::_within(__raw);
            }
            #[doc = " Cannot fail validation: every value of `Prime` lies in the domain of `Percent` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Percent, u8> {
                let __raw = <Self as __Seal>::conv_percent(self);
                return Ok(Percent::_within(__raw));
            }
        }
        impl __Seal for Volume {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return <Volume>::raw(self) as u8;
            }
        }
        impl __Make for Volume {
            #[doc = " Cannot fail validation: every value of `Volume` lies in the domain of `Percent` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent {
                let __raw = <Self as __Seal>::conv_percent(self);
                return Percent::_within(__raw);
            }
            #[doc = " Cannot fail validation: every value of `Volume` lies in the domain of `Percent` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Percent, u8> {
                let __raw = <Self as __Seal>::conv_percent(self);
                return Ok(Percent::_within(__raw));
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: Percent,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                __lhs: Percent,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Percent {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl Percent {
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u8 {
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
                return Self::_result_or_panic(u8::from_be(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(__value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            pub const fn checked_pow(
                self,
                __exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(__exp) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_shr(
                self,
                __rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).wrapping_shr(__rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            pub const fn cast_signed(self) -> i8 {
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
        impl Percent {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Percent
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Percent, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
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
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if __value <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Percent: map result not in ..=100")
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "..=100";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __PercentStorage::__typekin_store(u8::MIN) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __PercentStorage::__typekin_store(100) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `..=100`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw > 100 { 100 } else { __raw };
                debug_assert!((__raw <= (100)), "typekin clamp violated",);
                return Self(match __PercentStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `..=100`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = __rounded as u8;
                let __raw = if __raw > 100 { 100 } else { __raw };
                debug_assert!((__raw <= (100)), "typekin clamp violated",);
                return Some(Self(
                    match __PercentStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Percent: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if __it <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Percent: value not in ..=100")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u8) -> Self {
                debug_assert!(
                    (__raw <= (100)),
                    "typekin closure proof violated",
                );
                return Self(match __PercentStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc = r" Builds a value from a `Within` friend, whose every value"]
            #[doc = r" lies in the domain (proven at compile time); debug builds"]
            #[doc = r" still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _within(__raw: u8) -> Self {
                debug_assert!(
                    (__raw <= (100)),
                    "typekin within proof violated",
                );
                return Self(match __PercentStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc(hidden)]
            const __TYPEKIN_WITHIN_PROOF_0: () = {
                if let Some(__table) = <Prime>::WITHIN_TABLE {
                    let __signed: bool = <Prime>::WITHIN_RAW.0;
                    let mut __index = 0usize;
                    while __index < 256 {
                        if __table[__index] {
                            let __raw: i16 = if __signed {
                                __index as i16 - 128
                            }
                            else {
                                __index as i16
                            };
                            let __counterexample =
                                (__raw < 0, __raw.unsigned_abs() as u128);
                            if __raw < 0 || __raw > 255 {
                                __typekin_within_refute(
                                    "Prime not within Percent: value outside u8: ",
                                    __counterexample,
                                );
                            }
                            let __value = __raw as u8;
                            if !(__value <= 100) {
                                __typekin_within_refute(
                                    "Prime not within Percent: value not in ..=100: ",
                                    __counterexample,
                                );
                            }
                        }
                        __index += 1;
                    }
                }
                else {
                    match <Prime>::WITHIN_FORM {
                        Some(__source) => {
                            match __typekin_within_subset(
                                __source,
                                (
                                    1u128,
                                    &[(0u128, false, 0u128, false, 100u128)],
                                ),
                                (false, 0u128),
                                (false, u8::MAX as u128),
                            ) {
                                __TypekinWithin::Proven => {}
                                __TypekinWithin::Range(
                                    __negative,
                                    __magnitude,
                                ) => __typekin_within_refute(
                                    "Prime not within Percent: value outside u8: ",
                                    (__negative, __magnitude),
                                ),
                                __TypekinWithin::Domain(
                                    __negative,
                                    __magnitude,
                                ) => __typekin_within_refute(
                                    "Prime not within Percent: value not in ..=100: ",
                                    (__negative, __magnitude),
                                ),
                                __TypekinWithin::Budget(__needed) => {
                                    __typekin_within_refute(
                                        "cannot prove Prime within Percent: steps above the subdomain proof budget of 65536: ",
                                        (false, __needed),
                                    )
                                }
                            }
                        }
                        None => __typekin_within_explain(
                            "cannot prove Prime within Percent: ",
                            <Prime>::WITHIN_NO_FORM,
                        ),
                    }
                }
            };
            #[doc(hidden)]
            const __TYPEKIN_WITHIN_PROOF_1: () = {
                if let Some(__table) = <Volume>::WITHIN_TABLE {
                    let __signed: bool = <Volume>::WITHIN_RAW.0;
                    let mut __index = 0usize;
                    while __index < 256 {
                        if __table[__index] {
                            let __raw: i16 = if __signed {
                                __index as i16 - 128
                            }
                            else {
                                __index as i16
                            };
                            let __counterexample =
                                (__raw < 0, __raw.unsigned_abs() as u128);
                            if __raw < 0 || __raw > 255 {
                                __typekin_within_refute(
                                    "Volume not within Percent: value outside u8: ",
                                    __counterexample,
                                );
                            }
                            let __value = __raw as u8;
                            if !(__value <= 100) {
                                __typekin_within_refute(
                                    "Volume not within Percent: value not in ..=100: ",
                                    __counterexample,
                                );
                            }
                        }
                        __index += 1;
                    }
                }
                else {
                    match <Volume>::WITHIN_FORM {
                        Some(__source) => {
                            match __typekin_within_subset(
                                __source,
                                (
                                    1u128,
                                    &[(0u128, false, 0u128, false, 100u128)],
                                ),
                                (false, 0u128),
                                (false, u8::MAX as u128),
                            ) {
                                __TypekinWithin::Proven => {}
                                __TypekinWithin::Range(
                                    __negative,
                                    __magnitude,
                                ) => __typekin_within_refute(
                                    "Volume not within Percent: value outside u8: ",
                                    (__negative, __magnitude),
                                ),
                                __TypekinWithin::Domain(
                                    __negative,
                                    __magnitude,
                                ) => __typekin_within_refute(
                                    "Volume not within Percent: value not in ..=100: ",
                                    (__negative, __magnitude),
                                ),
                                __TypekinWithin::Budget(__needed) => {
                                    __typekin_within_refute(
                                        "cannot prove Volume within Percent: steps above the subdomain proof budget of 65536: ",
                                        (false, __needed),
                                    )
                                }
                            }
                        }
                        None => __typekin_within_explain(
                            "cannot prove Volume within Percent: ",
                            <Volume>::WITHIN_NO_FORM,
                        ),
                    }
                }
            };
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 100u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = __value <= 100;
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if __value <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: u8) -> Self {
                if __value <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__value)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Percent: operation result not in ..=100")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if __value <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u8) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Percent {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Percent {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if __value <= 100 {
                    if let Some(__value) =
                        __PercentStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for Percent {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Percent {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Percent {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Percent {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Percent {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Percent {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Percent {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Percent {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Percent {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Percent {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Percent {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Percent {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Percent {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Percent {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Percent")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Percent {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for Percent {}
        impl Ord for Percent {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs + __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs - __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs * __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Percent::_proven(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs / __rhs;
                let __value = Percent::_proven(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Percent::_proven(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs % __rhs;
                let __value = Percent::_proven(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = Percent::_proven(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs & __rhs;
                let __value = Percent::_proven(__value);
                return __value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match Some(__lhs & __rhs) {
                    Some(__value) => Percent::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs | __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match Some(__lhs | __rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Percent,
                __rhs: Percent,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = Percent::raw(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: Percent,
            ) -> Self::Output {
                return <Percent as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: Percent,
            ) {
                *self = <Percent as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                __lhs: Percent,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = Percent::_or_panic(__value);
                return __value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                __lhs: Percent,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Percent::raw(__lhs);
                let __rhs = __Seal::conv_percent(__rhs);
                return match Some(__lhs ^ __rhs) {
                    Some(__value) => Percent::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for Percent {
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
        impl core::ops::ShlAssign<usize> for Percent {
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
        impl core::ops::Shr<usize> for Percent {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
        impl core::ops::ShrAssign<usize> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
        impl core::ops::Not for Percent {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for Percent
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_percent(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for Percent
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u8 as __Seal>::conv_percent(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as __Seal>::conv_percent(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as __Seal>::conv_percent(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as __Seal>::conv_percent(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as __Seal>::conv_percent(*__rhs);
            }
        }
        impl PartialOrd for Percent {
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
pub use __percent::Percent;
#[allow(unused_imports)]
pub use __percent::percent;

fn main() {
    // The catch: `..=100` admits 64, `refine` does not.
    assert_eq!(Volume::try_make(64).map(Volume::raw), Err(64));

    // `|` stays inside `..=63`: proven, so not validated.
    let quiet = Volume::try_make(42).unwrap();
    let loud = Volume::try_make(21).unwrap();
    let mixed = quiet | loud;

    let one = Level::try_make(1).unwrap();
    let two = Level::try_make(2).unwrap();
    // `one & two` is 0, outside `1..=1000`: it would panic with
    // "Level: value not in 1..=1000".
    assert_eq!(one.checked_bitand(two), None);

    // 4 lies in `domain` but `is_prime` rejects it: the message names both.
    assert_eq!(Prime::try_make(4).map(Prime::raw), Err(4));
    let seven = Prime::try_make(7).unwrap();
    // `Prime::of(4)` would panic with
    // "Prime: value not in 2..=100 or rejected by is_prime".
    assert_eq!(SmallPrime::try_make(53).map(SmallPrime::raw), Err(53));

    println!("{}", Percent::of(mixed).raw());
    println!("{}", Percent::of(seven).raw());
    assert_eq!(size_of::<Option<Level>>(), 2);
}
