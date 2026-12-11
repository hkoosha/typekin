#![feature(const_cmp)]
#![feature(const_trait_impl)]
#![feature(const_ops)]
#![feature(const_convert)]
#![feature(const_clone)]
#![feature(const_destruct)]
#![feature(derive_const)]
#![feature(step_trait)]

#[doc(hidden)]
mod __my_u32_without_rt {
    #[repr(transparent)]
    #[derive(::core::marker::Copy)]
    #[derive_const(::core::clone::Clone)]
    #[derive_const(::core::cmp::PartialEq)]
    pub struct MyU32WithoutRt(u32);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        {
            let __typekin_callback = MyFriend::my_conv;
            {
                const fn __typekin_assert_const_fn<I, O, F>(_: F)
                where
                    F: [const] FnOnce(I) -> O + Copy,
                {
                }
                __typekin_assert_const_fn::<MyFriend, u32, _>(
                    __typekin_callback,
                );
            }
        }
        if !(size_of::<MyU32WithoutRt>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyU32WithoutRt>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        const trait Seal {
            fn conv_my_u32_without_rt(self) -> u32;
        }
        const trait Make: [const] Seal {
            fn make(self) -> MyU32WithoutRt;

            fn try_make(self) -> Result<MyU32WithoutRt, u32>;
        }
        const trait Math: [const] Seal {}
        const trait Bit: [const] Seal {}
        const trait Rel: [const] Seal {}
        const impl Seal for MyU32WithoutRt {
            #[inline(always)]
            fn conv_my_u32_without_rt(self) -> u32 {
                return Self::raw(self);
            }
        }
        const impl Make for MyU32WithoutRt {
            #[inline(always)]
            fn make(self) -> MyU32WithoutRt {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU32WithoutRt, u32> {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_try_make(raw);
            }
        }
        const impl Seal for u16 {
            #[inline(always)]
            fn conv_my_u32_without_rt(self) -> u32 {
                return self as u32;
            }
        }
        const impl Make for u16 {
            #[inline(always)]
            fn make(self) -> MyU32WithoutRt {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU32WithoutRt, u32> {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_try_make(raw);
            }
        }
        const impl Seal for u32 {
            #[inline(always)]
            fn conv_my_u32_without_rt(self) -> u32 {
                return self as u32;
            }
        }
        const impl Bit for u32 {}
        const impl Make for u32 {
            #[inline(always)]
            fn make(self) -> MyU32WithoutRt {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU32WithoutRt, u32> {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_try_make(raw);
            }
        }
        const impl Math for u32 {}
        const impl Rel for u32 {}
        const impl Seal for u8 {
            #[inline(always)]
            fn conv_my_u32_without_rt(self) -> u32 {
                return self as u32;
            }
        }
        const impl Make for u8 {
            #[inline(always)]
            fn make(self) -> MyU32WithoutRt {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU32WithoutRt, u32> {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_try_make(raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl Seal for usize {
            #[inline(always)]
            fn conv_my_u32_without_rt(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl Make for usize {
            #[inline(always)]
            fn make(self) -> MyU32WithoutRt {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyU32WithoutRt, u32> {
                let raw = <Self as Seal>::conv_my_u32_without_rt(self);
                return MyU32WithoutRt::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait AddRhs {
            type Output;
            fn add(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait SubRhs {
            type Output;
            fn sub(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait MulRhs {
            type Output;
            fn mul(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait DivRhs {
            type Output;
            fn div(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait RemRhs {
            type Output;
            fn rem(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyU32WithoutRt,
                rhs: Self,
            ) -> Self::Output;
        }
        impl MyU32WithoutRt {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl MyU32WithoutRt {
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
                return Self::_result_or_panic(u32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(bytes));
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
            #[track_caller]
            pub const fn funnel_shl(
                self,
                right: Self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).funnel_shl(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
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
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
                    Self::raw(self).funnel_shr(Self::raw(right), n),
                );
            }
            #[must_use]
            #[inline(always)]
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
                return Self::_result_or_panic(
                    Self::raw(self).next_power_of_two(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
                    Self::raw(self).div_ceil(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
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
                    Some(value) => Self::_make(value),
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
                return Self::_result_or_panic(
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_add(
                self,
                rhs: Self,
                carry: bool,
            ) -> (Self, bool) {
                let (value, carry) =
                    Self::raw(self).carrying_add(Self::raw(rhs), carry);
                return (Self::_result_or_panic(value), carry);
            }
            #[must_use]
            #[inline(always)]
            pub fn borrowing_sub(
                self,
                rhs: Self,
                borrow: bool,
            ) -> (Self, bool) {
                let (value, borrow) =
                    Self::raw(self).borrowing_sub(Self::raw(rhs), borrow);
                return (Self::_result_or_panic(value), borrow);
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul(
                self,
                rhs: Self,
                carry: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self)
                    .carrying_mul(Self::raw(rhs), Self::raw(carry));
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn carrying_mul_add(
                self,
                rhs: Self,
                carry: Self,
                add: Self,
            ) -> (Self, Self) {
                let (low, high) = Self::raw(self).carrying_mul_add(
                    Self::raw(rhs),
                    Self::raw(carry),
                    Self::raw(add),
                );
                return (
                    Self::_result_or_panic(low),
                    Self::_result_or_panic(high),
                );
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
        }
        impl MyU32WithoutRt {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn of<T>(it: T) -> MyU32WithoutRt
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn try_of<T>(it: T) -> Result<MyU32WithoutRt, u32>
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> MyU32WithoutRt {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let it = Self::raw(self);
                return it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let it = Self::raw(self);
                return it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let it = Self::raw(self);
                return it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let it = Self::raw(self);
                return it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let it = Self::raw(self);
                return it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let it = Self::raw(self);
                return it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub const fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u32>
            where
                F: [const] FnOnce(u32) -> u32 + [const] core::marker::Destruct,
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
                F: [const] FnOnce(u32) -> u32 + [const] core::marker::Destruct,
            {
                let value = function(Self::raw(self));
                return Self(value);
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
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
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
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(value: u32) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl MyU32WithoutRt {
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
        impl AsRef<u32> for MyU32WithoutRt {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyU32WithoutRt {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(value));
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        const impl Into<usize> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        const impl Into<isize> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        const impl Into<u32> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        const impl Into<u64> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        const impl Into<u128> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        const impl Into<i64> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        const impl Into<i128> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        const impl Into<f64> for MyU32WithoutRt {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        const impl TryInto<usize> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl TryInto<isize> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        const impl TryInto<u8> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        const impl TryInto<u16> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        const impl TryInto<i8> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        const impl TryInto<i16> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        const impl TryInto<i32> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        const impl TryInto<f32> for MyU32WithoutRt {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        const impl core::iter::Step for MyU32WithoutRt {
            #[inline(always)]
            fn steps_between(
                start: &Self,
                end: &Self,
            ) -> (usize, Option<usize>) {
                return <u32 as core::iter::Step>::steps_between(
                    &start.0,
                    &end.0,
                );
            }
            #[inline(always)]
            fn forward_checked(
                start: Self,
                count: usize,
            ) -> Option<Self> {
                return match <u32 as core::iter::Step>::forward_checked(
                    start.0,
                    count,
                ) {
                    Some(value) => Some(Self::_or_panic(value)),
                    None => None,
                };
            }
            #[inline(always)]
            fn forward_overflowing(
                start: Self,
                count: usize,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    <u32 as core::iter::Step>::forward_overflowing(
                        start.0,
                        count,
                    );
                return (Self::_or_panic(value), overflowed);
            }
            #[inline(always)]
            #[track_caller]
            fn forward(
                start: Self,
                count: usize,
            ) -> Self {
                let value = <u32 as core::iter::Step>::forward(start.0, count);
                return Self::_or_panic(value);
            }
            #[inline(always)]
            fn backward_checked(
                start: Self,
                count: usize,
            ) -> Option<Self> {
                return match <u32 as core::iter::Step>::backward_checked(
                    start.0,
                    count,
                ) {
                    Some(value) => Some(Self::_or_panic(value)),
                    None => None,
                };
            }
            #[inline(always)]
            fn backward_overflowing(
                start: Self,
                count: usize,
            ) -> (Self, bool) {
                let (value, overflowed) =
                    <u32 as core::iter::Step>::backward_overflowing(
                        start.0,
                        count,
                    );
                return (Self::_or_panic(value), overflowed);
            }
            #[inline(always)]
            #[track_caller]
            fn backward(
                start: Self,
                count: usize,
            ) -> Self {
                let value = <u32 as core::iter::Step>::backward(start.0, count);
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Debug for MyU32WithoutRt {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyU32WithoutRt").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyU32WithoutRt {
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
        const impl Eq for MyU32WithoutRt {}
        const impl Ord for MyU32WithoutRt {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        const impl AddRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs + rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_add(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as AddRhs>::add(*self, rhs);
            }
        }
        const impl<T> AddRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs + rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_add(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as AddRhs>::add(*self, rhs);
            }
        }
        const impl SubRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs - rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as SubRhs>::sub(*self, rhs);
            }
        }
        const impl<T> SubRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs - rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_sub(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as SubRhs>::sub(*self, rhs);
            }
        }
        const impl MulRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs * rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as MulRhs>::mul(*self, rhs);
            }
        }
        const impl<T> MulRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs * rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_mul(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as MulRhs>::mul(*self, rhs);
            }
        }
        const impl DivRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs / rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_div(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as DivRhs>::div(*self, rhs);
            }
        }
        const impl<T> DivRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs / rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_div(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as DivRhs>::div(*self, rhs);
            }
        }
        const impl RemRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs % rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as RemRhs>::rem(*self, rhs);
            }
        }
        const impl<T> RemRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs % rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
            type Value = MyU32WithoutRt;
            #[inline(always)]
            fn checked_rem(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyU32WithoutRt::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as RemRhs>::rem(*self, rhs);
            }
        }
        const impl BitAndRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitand(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs & rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as BitAndRhs>::bitand(*self, rhs);
            }
        }
        const impl<T> BitAndRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitand(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs & rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        const impl BitOrRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitor(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs | rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as BitOrRhs>::bitor(*self, rhs);
            }
        }
        const impl<T> BitOrRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitor(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs | rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        const impl BitXorRhs for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitxor(
                lhs: MyU32WithoutRt,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = MyU32WithoutRt::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<MyU32WithoutRt> for MyU32WithoutRt {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyU32WithoutRt,
            ) -> Self::Output {
                return <MyU32WithoutRt as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<MyU32WithoutRt> for MyU32WithoutRt {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyU32WithoutRt,
            ) {
                *self = <MyU32WithoutRt as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        const impl<T> BitXorRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitxor(
                lhs: MyU32WithoutRt,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyU32WithoutRt::raw(lhs);
                let rhs = Seal::conv_my_u32_without_rt(rhs);
                let value = lhs ^ rhs;
                let value = MyU32WithoutRt::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyU32WithoutRt;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        const impl core::ops::Shl<usize> for MyU32WithoutRt {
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
        const impl core::ops::ShlAssign<usize> for MyU32WithoutRt {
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
        const impl core::ops::Shr<usize> for MyU32WithoutRt {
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
        const impl core::ops::ShrAssign<usize> for MyU32WithoutRt {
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
        const impl core::ops::Not for MyU32WithoutRt {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for MyU32WithoutRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyU32WithoutRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyU32WithoutRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyU32WithoutRt {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        const impl PartialEq<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_my_u32_without_rt(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialOrd<u32> for MyU32WithoutRt
        where
            u32: [const] Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_my_u32_without_rt(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as Seal>::conv_my_u32_without_rt(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as Seal>::conv_my_u32_without_rt(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as Seal>::conv_my_u32_without_rt(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as Seal>::conv_my_u32_without_rt(*rhs);
            }
        }
        const impl PartialOrd for MyU32WithoutRt {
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
        const impl PartialEq<MyU32WithoutRt> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &MyU32WithoutRt,
            ) -> bool {
                return *self == MyU32WithoutRt::raw(*rhs);
            }
        }
        const impl PartialOrd<MyU32WithoutRt> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &MyU32WithoutRt,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = MyU32WithoutRt::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &MyU32WithoutRt,
            ) -> bool {
                return *self < MyU32WithoutRt::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &MyU32WithoutRt,
            ) -> bool {
                return *self <= MyU32WithoutRt::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &MyU32WithoutRt,
            ) -> bool {
                return *self > MyU32WithoutRt::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &MyU32WithoutRt,
            ) -> bool {
                return *self >= MyU32WithoutRt::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __my_u32_without_rt::MyU32WithoutRt;

#[derive(Copy)]
#[derive_const(Clone)]
pub struct MyFriend(u32);

impl MyFriend {
    const fn my_conv(self) -> u32 {
        return self.0 * 2;
    }
}

fn main() {
    let lhs = 0b1101u32;
    let rhs = 0b0110u32;

    let lhs = MyU32::of(lhs);
    let rhs = MyU32::of(rhs);

    let range = (MyU32::make(1)..MyU32::make(4))
        .map(MyU32::raw)
        .collect::<Vec<_>>();
    assert_eq!(
        range,
        [
            1,
            2,
            3
        ]
    );

    println!("{:?}", lhs + rhs);
}
