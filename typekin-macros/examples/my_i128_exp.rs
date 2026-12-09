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
        const trait Seal {
            fn conv_my_u128(self) -> i128;
        }
        const trait Make: [const] Seal {
            fn make(self) -> MyU128;

            fn try_make(self) -> Result<MyU128, i128>;
        }
        const trait Math: [const] Seal {}
        const trait Bit: [const] Seal {}
        const trait Rel: [const] Seal {}
        const impl Seal for MyU128 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return Self::raw(self);
            }
        }
        const impl Make for MyU128 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for i128 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Bit for i128 {}
        const impl Make for i128 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Math for i128 {}
        const impl Rel for i128 {}
        const impl Seal for i16 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for i16 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for i32 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for i32 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for i64 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for i64 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for i8 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for i8 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for isize {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for isize {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for u16 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for u16 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for u32 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for u32 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for u64 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for u64 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for u8 {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for u8 {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        const impl Seal for usize {
            #[inline(always)]
            fn conv_my_u128(self) -> i128 {
                return self as i128;
            }
        }
        const impl Make for usize {
            #[inline(always)]
            fn make(self) -> MyU128 {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU128, i128> {
                let raw = <Self as Seal>::conv_my_u128(self);
                return MyU128::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait AddRhs {
            type Output;
            fn add(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: MyU128,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait SubRhs {
            type Output;
            fn sub(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: MyU128,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait MulRhs {
            type Output;
            fn mul(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: MyU128,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait DivRhs {
            type Output;
            fn div(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: MyU128,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait RemRhs {
            type Output;
            fn rem(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: MyU128,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyU128,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyU128,
                rhs: Self,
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
                let it = Self::raw(self).abs();
                return Self::_result_or_panic(it);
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
                rhs: Self,
            ) -> u128 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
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
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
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
                return Self::_result_or_panic(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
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
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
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
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(i128::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(i128::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<i128>()]) -> Self {
                return Self::_result_or_panic(i128::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<i128>()]) -> Self {
                return Self::_result_or_panic(i128::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<i128>()]) -> Self {
                return Self::_result_or_panic(i128::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_sub(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_mul(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_saturating_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).saturating_div(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).saturating_pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_sub(Self::raw(rhs)),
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
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_div_euclid(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_wrapping_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match if Self::raw(rhs) == 0 {
                    None
                }
                else {
                    Some(Self::raw(self).wrapping_rem_euclid(Self::raw(rhs)))
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn wrapping_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).wrapping_pow(exp),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_add(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_add(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_sub(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_sub(Self::raw(rhs)),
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
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_mul(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_div_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).strict_rem_euclid(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shl(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_shr(rhs));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn strict_pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).strict_pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_add(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_add(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_sub(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_sub(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_mul(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_mul(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_div(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_div_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_div_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_rem_euclid(
                self,
                rhs: Self,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    Self::raw(self).overflowing_rem_euclid(Self::raw(rhs));
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shl(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shl(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_shr(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shr(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            pub const fn overflowing_pow(
                self,
                exp: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_pow(exp);
                return (Self::_result_or_panic(value), overflowed);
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(value) => Self::_make(value),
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
                let (value, overflowed) = Self::raw(self).overflowing_abs();
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: [const] AddRhs + [const] core::marker::Destruct,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: [const] SubRhs + [const] core::marker::Destruct,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: [const] MulRhs + [const] core::marker::Destruct,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: [const] DivRhs + [const] core::marker::Destruct,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: [const] RemRhs + [const] core::marker::Destruct,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shl(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shl(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shr(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shr(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_neg() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl MyU128 {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn of<T>(it: T) -> MyU128
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn try_of<T>(it: T) -> Result<MyU128, i128>
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: i128) -> MyU128 {
                return Self::_or_panic(it);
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
                let it = Self::raw(self);
                return it as i128;
            }
            #[inline(always)]
            pub const fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, i128>
            where
                F: [const] FnOnce(i128) -> i128
                    + [const] core::marker::Destruct,
            {
                let value = function(Self::raw(self));
                return Ok(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub const fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: [const] FnOnce(i128) -> i128
                    + [const] core::marker::Destruct,
            {
                let value = function(Self::raw(self));
                return Self(value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as i128;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as i128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as i128;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as i128;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as i128;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as i128;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                let s = t as i128;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as i128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as i128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as i128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                let s = t as i128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as i128 == r
                    && t < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                let r = Self::raw(self);
                let t = r as f64;
                return if t as i128 == r
                    && t < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: i128) -> Result<Self, i128> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: i128) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: i128) -> Result<Self, i128> {
                return Ok(Self::_or_panic(it));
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: i128) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(value: i128) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: i128) -> Option<Self> {
                return Some(Self(value));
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i128 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(value));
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU128").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU128 {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        const impl Eq for MyU128 {}
        const impl Ord for MyU128 {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        const impl AddRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs + rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_add(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU128::_make(value),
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
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as AddRhs>::add(*self, rhs);
            }
        }
        const impl<T> AddRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs + rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_add(
                lhs: MyU128,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU128::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as AddRhs>::add(*self, rhs);
            }
        }
        const impl SubRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs - rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU128::_make(value),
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
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as SubRhs>::sub(*self, rhs);
            }
        }
        const impl<T> SubRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs - rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU128,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU128::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as SubRhs>::sub(*self, rhs);
            }
        }
        const impl MulRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs * rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU128::_make(value),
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
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as MulRhs>::mul(*self, rhs);
            }
        }
        const impl<T> MulRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs * rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU128,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU128::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as MulRhs>::mul(*self, rhs);
            }
        }
        const impl DivRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs / rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_div(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU128::_make(value),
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
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as DivRhs>::div(*self, rhs);
            }
        }
        const impl<T> DivRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs / rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_div(
                lhs: MyU128,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU128::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as DivRhs>::div(*self, rhs);
            }
        }
        const impl RemRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs % rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU128::_make(value),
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
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<MyU128> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as RemRhs>::rem(*self, rhs);
            }
        }
        const impl<T> RemRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs % rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
            type Value = MyU128;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU128,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU128::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as RemRhs>::rem(*self, rhs);
            }
        }
        const impl BitAndRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs & rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<MyU128> for MyU128 {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        const impl<T> BitAndRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs & rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitand(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        const impl BitOrRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs | rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<MyU128> for MyU128 {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        const impl<T> BitOrRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs | rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitor(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        const impl BitXorRhs for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                lhs: MyU128,
                rhs: MyU128,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = MyU128::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<MyU128> for MyU128 {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyU128,
            ) -> Self::Output {
                return <MyU128 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<MyU128> for MyU128 {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyU128,
            ) {
                *self = <MyU128 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        const impl<T> BitXorRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                lhs: MyU128,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU128::raw(lhs);
                let rhs = Seal::conv_my_u128(rhs);
                let value = lhs ^ rhs;
                let value = MyU128::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU128;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: i128,
            ) -> Self::Output {
                return <i128 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: i128,
            ) {
                *self = <i128 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        const impl core::ops::Shl<usize> for MyU128 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::ShlAssign<usize> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        const impl core::ops::Shr<usize> for MyU128 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::ShrAssign<usize> for MyU128 {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        const impl core::ops::Neg for MyU128 {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::Not for MyU128 {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU128 {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        const impl PartialEq<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &i128,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <i128 as Seal>::conv_my_u128(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialOrd<i128> for MyU128
        where
            i128: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &i128,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <i128 as Seal>::conv_my_u128(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &i128,
            ) -> bool {
                return Self::raw(*self) < <i128 as Seal>::conv_my_u128(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &i128,
            ) -> bool {
                return Self::raw(*self) <= <i128 as Seal>::conv_my_u128(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &i128,
            ) -> bool {
                return Self::raw(*self) > <i128 as Seal>::conv_my_u128(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &i128,
            ) -> bool {
                return Self::raw(*self) >= <i128 as Seal>::conv_my_u128(*rhs);
            }
        }
        const impl PartialOrd for MyU128 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Self,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Self::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) < Self::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) <= Self::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) > Self::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Self,
            ) -> bool {
                return Self::raw(*self) >= Self::raw(*rhs);
            }
        }
        const impl PartialEq<MyU128> for i128 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &MyU128,
            ) -> bool {
                return *self == MyU128::raw(*rhs);
            }
        }
        const impl PartialOrd<MyU128> for i128 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &MyU128,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = MyU128::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &MyU128,
            ) -> bool {
                return *self < MyU128::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &MyU128,
            ) -> bool {
                return *self <= MyU128::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &MyU128,
            ) -> bool {
                return *self > MyU128::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &MyU128,
            ) -> bool {
                return *self >= MyU128::raw(*rhs);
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
