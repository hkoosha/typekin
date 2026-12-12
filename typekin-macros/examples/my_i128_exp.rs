#![allow(dead_code)]
#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(derive_const)]

#[doc(hidden)]
mod __my_u128 {
    #[repr(transparent)]
    #[derive(::core::marker::Copy)]
    #[derive_const(::core::clone::Clone)]
    #[derive_const(::core::cmp::PartialEq)]
    pub struct MyU128(i128);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<MyU128>() == size_of::<i128>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyU128>() == align_of::<i128>()) {
            core::panic!("invalid integral storage alignment");
        };
        const trait __Seal {
            fn conv_my_u128(self) -> i128;
        }
        const trait __Make: [const] __Seal {
            fn make(self) -> MyU128;

            fn try_make(self) -> Result<MyU128, i128>;
        }
        const trait __Math: [const] __Seal {}
        const trait __Bit: [const] __Seal {}
        const trait __Rel: [const] __Seal {}
        const impl __Seal for MyU128 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return Self::raw(self);
            }
        }
        const impl __Make for MyU128 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for i128 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Bit for i128 {}
        const impl __Make for i128 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Math for i128 {}
        const impl __Rel for i128 {}
        const impl __Seal for i16 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for i16 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for i32 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for i32 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for i64 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for i64 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for i8 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for i8 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for isize {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for isize {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for u16 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for u16 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for u32 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for u32 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for u64 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for u64 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for u8 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        const impl __Seal for usize {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl __Make for usize {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let __raw = <Self as __Seal>::conv_my_u128(self);
                return MyU128::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __AddRhs {
            type Output;
            fn add(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __SubRhs {
            type Output;
            fn sub(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __MulRhs {
            type Output;
            fn mul(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __DivRhs {
            type Output;
            fn div(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __RemRhs {
            type Output;
            fn rem(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: MyU128,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl MyU128 {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = i128::BITS;
        }
        impl MyU128 {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn abs(self) -> Self {
                let __it = Self::raw(self).abs();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn unsigned_abs(self) -> u128 {
                return Self::raw(self).unsigned_abs();
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u128 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            pub const fn signum(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).signum());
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
            pub const fn is_positive(self) -> bool {
                return Self::raw(self).is_positive();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_negative(self) -> bool {
                return Self::raw(self).is_negative();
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<i128>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<i128>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<i128>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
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
            pub const fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be(__value: Self) -> Self {
                return Self::_result_or_panic(i128::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(i128::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<i128>()]
            ) -> Self {
                return Self::_result_or_panic(i128::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<i128>()]
            ) -> Self {
                return Self::_result_or_panic(i128::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<i128>()]
            ) -> Self {
                return Self::_result_or_panic(i128::from_le_bytes(__bytes));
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
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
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
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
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
            pub const fn cast_unsigned(self) -> u128 {
                return Self::raw(self).cast_unsigned();
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Self::raw(self).checked_abs() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_abs(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_abs());
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_neg(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_neg(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_abs(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_abs(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_abs(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_abs());
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_abs(self) -> (Self, bool) {
                let (__value, __overflowed) = Self::raw(self).overflowing_abs();
                return (Self::_result_or_panic(__value), __overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: [const] __AddRhs + [const] core::marker::Destruct,
            {
                return <__T as __AddRhs>::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: [const] __SubRhs + [const] core::marker::Destruct,
            {
                return <__T as __SubRhs>::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: [const] __MulRhs + [const] core::marker::Destruct,
            {
                return <__T as __MulRhs>::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: [const] __DivRhs + [const] core::marker::Destruct,
            {
                return <__T as __DivRhs>::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: [const] __RemRhs + [const] core::marker::Destruct,
            {
                return <__T as __RemRhs>::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shl(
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
            pub const fn checked_shr(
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
            pub const fn checked_neg(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match __lhs.checked_neg() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl MyU128 {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn of<__T>(__it: __T) -> MyU128
            where
                __T: [const] __Make + [const] core::marker::Destruct,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn try_of<__T>(__it: __T) -> Result<MyU128, i128>
            where
                __T: [const] __Make + [const] core::marker::Destruct,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: i128) -> MyU128 {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i128 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[inline(always)]
            pub const fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, i128>
            where
                __F: [const] FnOnce(i128) -> i128
                    + [const] core::marker::Destruct,
            {
                let __value = __function(Self::raw(self));
                return Ok(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub const fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: [const] FnOnce(i128) -> i128
                    + [const] core::marker::Destruct,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as i128;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as i128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as i128;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as i128;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                let __s = __t as i128;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let __r = Self::raw(self);
                let __t = __r as u64;
                let __s = __t as i128;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let __r = Self::raw(self);
                let __t = __r as u128;
                let __s = __t as i128;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as i128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as i128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as i128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let __r = Self::raw(self);
                let __t = __r as i64;
                let __s = __t as i128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as i128 == __r
                    && __t < 170141183460469231731687303715884105728.0
                {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                let __r = Self::raw(self);
                let __t = __r as f64;
                return if __t as i128 == __r
                    && __t < 170141183460469231731687303715884105728.0
                {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: i128) -> Result<Self, i128> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: i128) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: i128) -> Result<Self, i128> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (true, i128::BITS);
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
            )> = Some((
                1u128,
                &[
                    (
                        0u128,
                        true,
                        170141183460469231731687303715884105728u128,
                        false,
                        170141183460469231731687303715884105727u128,
                    ),
                ],
            ));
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
            pub const fn within_read(__value: i128) -> Option<Self> {
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(__value: i128) -> Self {
                return Self(__value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: i128) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl MyU128 {}
        impl AsRef<i128> for MyU128 {
            #[inline(always)]
            fn as_ref(&self) -> &i128 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU128 {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <i128 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(__value));
            }
        }
        const impl Into<i128> for MyU128 {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        const impl TryInto<usize> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        const impl TryInto<isize> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        const impl TryInto<u8> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        const impl TryInto<u16> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        const impl TryInto<u32> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        const impl TryInto<u64> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        const impl TryInto<u128> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return Self::try_into_u128(self);
            }
        }
        const impl TryInto<i8> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        const impl TryInto<i16> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        const impl TryInto<i32> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        const impl TryInto<i64> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i64, Self::Error> {
                return Self::try_into_i64(self);
            }
        }
        const impl TryInto<f32> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        const impl TryInto<f64> for MyU128 {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f64, Self::Error> {
                return Self::try_into_f64(self);
            }
        }
        impl core::fmt::Debug for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("MyU128").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU128 {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        const impl Eq for MyU128 {}
        const impl Ord for MyU128 {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        const impl __AddRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_add(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __AddRhs>::add(*self, __rhs);
            }
        }
        const impl<__T> __AddRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs + __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_add(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __AddRhs>::add(*self, __rhs);
            }
        }
        const impl __SubRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_sub(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __SubRhs>::sub(*self, __rhs);
            }
        }
        const impl<__T> __SubRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs - __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_sub(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __SubRhs>::sub(*self, __rhs);
            }
        }
        const impl __MulRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_mul(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __MulRhs>::mul(*self, __rhs);
            }
        }
        const impl<__T> __MulRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs * __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_mul(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __MulRhs>::mul(*self, __rhs);
            }
        }
        const impl __DivRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_div(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __DivRhs>::div(*self, __rhs);
            }
        }
        const impl<__T> __DivRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs / __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_div(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __DivRhs>::div(*self, __rhs);
            }
        }
        const impl __RemRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_rem(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __RemRhs>::rem(*self, __rhs);
            }
        }
        const impl<__T> __RemRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs % __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_rem(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => MyU128::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __RemRhs>::rem(*self, __rhs);
            }
        }
        const impl __BitAndRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<MyU128> for MyU128 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        const impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs & __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        const impl __BitOrRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<MyU128> for MyU128 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        const impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs | __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        const impl __BitXorRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                __lhs: MyU128,
                __rhs: MyU128,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = MyU128::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<MyU128> for MyU128 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: MyU128,
            ) {
                *self = <MyU128 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        const impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                __lhs: MyU128,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyU128::raw(__lhs);
                let __rhs = __Seal::conv_my_u128(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = MyU128::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: i128,
            ) -> Self::Output {
                return <i128 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: i128,
            ) {
                *self = <i128 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        const impl core::ops::Shl<usize> for MyU128 {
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
        const impl core::ops::ShlAssign<usize> for MyU128 {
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
        const impl core::ops::Shr<usize> for MyU128 {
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
        const impl core::ops::ShrAssign<usize> for MyU128 {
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
        const impl core::ops::Neg for MyU128 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = -__lhs;
                return Self::_or_panic(__value);
            }
        }
        const impl core::ops::Not for MyU128 {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        const impl PartialEq<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &i128,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <i128 as __Seal>::conv_my_u128(*__rhs);
                return __lhs == __rhs;
            }
        }
        const impl PartialOrd<i128> for MyU128
        where
            i128: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &i128,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <i128 as __Seal>::conv_my_u128(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &i128,
            ) -> bool {
                return Self::raw(*self)
                    < <i128 as __Seal>::conv_my_u128(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &i128,
            ) -> bool {
                return Self::raw(*self)
                    <= <i128 as __Seal>::conv_my_u128(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &i128,
            ) -> bool {
                return Self::raw(*self)
                    > <i128 as __Seal>::conv_my_u128(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &i128,
            ) -> bool {
                return Self::raw(*self)
                    >= <i128 as __Seal>::conv_my_u128(*__rhs);
            }
        }
        const impl PartialOrd for MyU128 {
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
pub use __my_u128::MyU128;

fn main() {
    let lhs = 0b1101i128;
    let rhs = 0b0110i128;

    let lhs = MyU128::of(lhs);
    let rhs = MyU128::of(rhs);
    println!("{:?}", lhs + rhs);
}
