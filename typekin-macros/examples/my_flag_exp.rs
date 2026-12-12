#[doc(hidden)]
mod __my_flag {
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::Eq,
        ::core::cmp::PartialEq,
        ::core::cmp::Ord,
        ::core::cmp::PartialOrd,
        ::core::marker::Copy,
        ::core::hash::Hash,
        ::core::fmt::Debug,
    )]
    #[repr(u128)]
    pub enum MyFlag {
        Z = 0,
        A = 10,
        B,
        C = 40,
    }
    #[allow(unused_imports)]
    use super::*;
    #[derive(
        ::core::clone::Clone, ::core::cmp::PartialEq, ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub struct MyFlags(u128);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(clippy::unnecessary_cast)]
        const KNOWN: u128 = 0 as u128
            | MyFlag::Z as u128
            | MyFlag::A as u128
            | MyFlag::B as u128
            | MyFlag::C as u128;
        if !(size_of::<MyFlags>() == size_of::<u128>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyFlags>() == align_of::<u128>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_my_flags(self) -> u128;
        }
        trait __Make: __Seal {
            fn make(self) -> MyFlags;

            fn try_make(self) -> Result<MyFlags, u128>;
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for MyFlags {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return Self::raw(self);
            }
        }
        impl __Seal for MyFlag {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl __Bit for MyFlag {}
        impl __Make for MyFlag {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Make for MyFlags {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Seal for u128 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Bit for u128 {}
        impl __Make for u128 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Math for u128 {}
        impl __Rel for u128 {}
        impl __Seal for u16 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u16 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u32 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Seal for u64 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u64 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for u8 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        impl __Seal for usize {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl __Make for usize {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let __raw = <Self as __Seal>::conv_my_flags(self);
                return MyFlags::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: MyFlags,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl MyFlags {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u128::BITS;
        }
        impl MyFlags {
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<u128>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u128>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u128>()] {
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
                return Self::_result_or_panic(u128::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(u128::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<u128>()]
            ) -> Self {
                return Self::_result_or_panic(u128::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<u128>()]
            ) -> Self {
                return Self::_result_or_panic(u128::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<u128>()]
            ) -> Self {
                return Self::_result_or_panic(u128::from_le_bytes(__bytes));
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
            pub const fn cast_signed(self) -> i128 {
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
        }
        impl MyFlags {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> MyFlags
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<MyFlags, u128>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u128) -> MyFlags {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u128 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u128>
            where
                __F: FnOnce(u128) -> u128,
            {
                let __value = __function(Self::raw(self));
                return Ok(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u128) -> u128,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u128;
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
                let __s = __t as u128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                let __s = __t as u128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let __r = Self::raw(self);
                let __t = __r as u64;
                let __s = __t as u128;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u128;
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
                let __s = __t as u128;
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
                let __s = __t as u128;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let __r = Self::raw(self);
                let __t = __r as i64;
                let __s = __t as u128;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let __r = Self::raw(self);
                let __t = __r as i128;
                let __s = __t as u128;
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
                return if __t as u128 == __r && __t < f32::INFINITY {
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
                return if __t as u128 == __r
                    && __t < 340282366920938463463374607431768211456.0
                {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(__it: u128) -> Result<Self, u128> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u128) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u128) -> Result<Self, u128> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u128::BITS);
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
                        false,
                        0u128,
                        false,
                        340282366920938463463374607431768211455u128,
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
            pub const fn within_read(__value: u128) -> Option<Self> {
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(__value: u128) -> Self {
                return Self(__value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u128) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl MyFlags {
            #[must_use]
            #[inline(always)]
            pub const fn lo64(self) -> u64 {
                return self.qword0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi64(self) -> u64 {
                return self.qword1();
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte4(self) -> u8 {
                return (Self::raw(self) >> 8 * 4usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte5(self) -> u8 {
                return (Self::raw(self) >> 8 * 5usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte6(self) -> u8 {
                return (Self::raw(self) >> 8 * 6usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte7(self) -> u8 {
                return (Self::raw(self) >> 8 * 7usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte8(self) -> u8 {
                return (Self::raw(self) >> 8 * 8usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte9(self) -> u8 {
                return (Self::raw(self) >> 8 * 9usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte10(self) -> u8 {
                return (Self::raw(self) >> 8 * 10usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte11(self) -> u8 {
                return (Self::raw(self) >> 8 * 11usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte12(self) -> u8 {
                return (Self::raw(self) >> 8 * 12usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte13(self) -> u8 {
                return (Self::raw(self) >> 8 * 13usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte14(self) -> u8 {
                return (Self::raw(self) >> 8 * 14usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte15(self) -> u8 {
                return (Self::raw(self) >> 8 * 15usize & 0xFF as u128) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word2(self) -> u16 {
                return (Self::raw(self) >> 16 * 2usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word3(self) -> u16 {
                return (Self::raw(self) >> 16 * 3usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word4(self) -> u16 {
                return (Self::raw(self) >> 16 * 4usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word5(self) -> u16 {
                return (Self::raw(self) >> 16 * 5usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word6(self) -> u16 {
                return (Self::raw(self) >> 16 * 6usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word7(self) -> u16 {
                return (Self::raw(self) >> 16 * 7usize & 0xFFFF as u128)
                    as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword1(self) -> u32 {
                return (Self::raw(self) >> 32 * 1usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword2(self) -> u32 {
                return (Self::raw(self) >> 32 * 2usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword3(self) -> u32 {
                return (Self::raw(self) >> 32 * 3usize & 0xFFFFFFFF as u128)
                    as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn qword0(self) -> u64 {
                return (Self::raw(self) >> 64 * 0usize
                    & 0xFFFFFFFFFFFFFFFF as u128)
                    as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn qword1(self) -> u64 {
                return (Self::raw(self) >> 64 * 1usize
                    & 0xFFFFFFFFFFFFFFFF as u128)
                    as u64;
            }
        }
        impl AsRef<u128> for MyFlags {
            #[inline(always)]
            fn as_ref(&self) -> &u128 {
                return &self.0;
            }
        }
        impl Into<u128> for MyFlags {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl TryInto<usize> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        impl TryInto<isize> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<u32> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        impl TryInto<u64> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        impl TryInto<i8> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<i64> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i64, Self::Error> {
                return Self::try_into_i64(self);
            }
        }
        impl TryInto<i128> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i128, Self::Error> {
                return Self::try_into_i128(self);
            }
        }
        impl TryInto<f32> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl TryInto<f64> for MyFlags {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f64, Self::Error> {
                return Self::try_into_f64(self);
            }
        }
        impl core::fmt::Debug for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("MyFlags").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyFlags {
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
        impl Eq for MyFlags {}
        impl Ord for MyFlags {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_add(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs + __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_add(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_sub(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs - __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_sub(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_mul(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs * __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_mul(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_div(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs / __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_div(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_rem(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs % __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_rem(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => MyFlags::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl __BitAndRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs & __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: MyFlag,
            ) {
                *self = <MyFlag as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        impl __BitOrRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs | __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: MyFlag,
            ) {
                *self = <MyFlag as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        impl __BitXorRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                __lhs: MyFlags,
                __rhs: MyFlags,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = MyFlags::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: MyFlags,
            ) {
                *self = <MyFlags as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                __lhs: MyFlags,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyFlags::raw(__lhs);
                let __rhs = __Seal::conv_my_flags(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = MyFlags::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: u128,
            ) -> Self::Output {
                return <u128 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: MyFlag,
            ) {
                *self = <MyFlag as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: u128,
            ) {
                *self = <u128 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        impl core::ops::Shl<usize> for MyFlags {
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
        impl core::ops::ShlAssign<usize> for MyFlags {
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
        impl core::ops::Shr<usize> for MyFlags {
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
        impl core::ops::ShrAssign<usize> for MyFlags {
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
        impl core::fmt::Binary for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u128> for MyFlags
        where
            u128: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u128,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <u128 as __Seal>::conv_my_flags(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u128> for MyFlags
        where
            u128: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u128,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <u128 as __Seal>::conv_my_flags(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    < <u128 as __Seal>::conv_my_flags(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    <= <u128 as __Seal>::conv_my_flags(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    > <u128 as __Seal>::conv_my_flags(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u128,
            ) -> bool {
                return Self::raw(*self)
                    >= <u128 as __Seal>::conv_my_flags(*__rhs);
            }
        }
        impl PartialOrd for MyFlags {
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
        impl MyFlags {
            #[allow(non_upper_case_globals)]
            pub const Z: Self = Self::_or_panic(MyFlag::Z as u128);
            #[allow(non_upper_case_globals)]
            pub const A: Self = Self::_or_panic(MyFlag::A as u128);
            #[allow(non_upper_case_globals)]
            pub const B: Self = Self::_or_panic(MyFlag::B as u128);
            #[allow(non_upper_case_globals)]
            pub const C: Self = Self::_or_panic(MyFlag::C as u128);
            #[must_use]
            #[inline(always)]
            pub const fn bits(self) -> u128 {
                return MyFlags::raw(self);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(__bits: u128) -> Self {
                return Self::_or_panic(__bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> Self {
                return Self::from_bits_retain(0);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> Self {
                return Self::from_bits_retain(KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_named() -> Self {
                return Self::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_known() -> Self {
                return Self::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> Self {
                return Self::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn known_bits(self) -> u128 {
                return self.bits() & KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn unknown_bits(self) -> u128 {
                return self.bits() & !KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_known_bits(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_unknown_bits(self) -> Self {
                return Self::from_bits_retain(self.unknown_bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_unknown_bits(self) -> bool {
                return self.unknown_bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(__bits: u128) -> Option<Self> {
                return if __bits & !KNOWN != 0 {
                    None
                }
                else {
                    Some(Self::from_bits_retain(__bits))
                };
            }
            #[inline(always)]
            pub const fn try_as_known_bits_only(self) -> Result<Self, Self> {
                return if self.contains_unknown_bits() {
                    Err(self)
                }
                else {
                    Ok(self)
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(__bits: u128) -> Self {
                return Self::from_bits_retain(__bits & KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn truncated_into_known_bits(self) -> Self {
                return self.truncated();
            }
            #[inline(always)]
            pub const fn truncate_into_known_bits(&mut self) {
                self.truncate();
            }
            #[must_use]
            #[inline(always)]
            pub fn from_name(__name: &str) -> Option<Self> {
                return match MyFlag::from_name(__name) {
                    Some(__flag) => Some(__flag.into_value()),
                    None => None,
                };
            }
            #[inline(always)]
            pub const fn into_flag(self) -> Result<MyFlag, Self> {
                let __items = MyFlag::items();
                let __max = __items.len();
                let mut __i = 0;
                while __i < __max {
                    let __flag = __items[__i];
                    if __flag.raw() == self.bits() {
                        return Ok(__flag);
                    }
                    __i += 1;
                }
                return Err(self);
            }
            #[inline(always)]
            pub fn iter_known_flags(self) -> impl Iterator<Item = MyFlag> {
                return __IterFlags {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter(self) -> impl Iterator<Item = Self> {
                return __IterValues {
                    source: self.bits(),
                    remaining: self.bits(),
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter_names(
                self
            ) -> impl Iterator<Item = (&'static str, Self)> {
                return self
                    .iter_known_flags()
                    .map(|__flag| (__flag.name(), __flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, Self)> {
                return MyFlag::iter()
                    .map(|__flag| (__flag.name(), __flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_equal_names(
                self
            ) -> impl Iterator<Item = &'static str> {
                return MyFlag::iter()
                    .filter(move |__flag| {
                        return __flag.raw() == self.bits();
                    })
                    .map(|__flag| __flag.name());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                return self.bits() == 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_all(self) -> bool {
                return self.bits() & KNOWN == KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_exactly_all_known_bits(self) -> bool {
                return self.bits() == KNOWN;
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersects(
                self,
                __that: Self,
            ) -> bool {
                return self.bits() & __that.bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub fn contains<__T>(
                self,
                __that: __T,
            ) -> bool
            where
                __T: Into<Self>,
            {
                return self.contains_all(__that.into());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_all(
                self,
                __that: Self,
            ) -> bool {
                return self.bits() & __that.bits() == __that.bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_any(
                self,
                __that: Self,
            ) -> bool {
                return self.intersects(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn truncated(self) -> Self {
                return Self::from_bits_retain(self.known_bits());
            }
            #[inline(always)]
            pub const fn truncate(&mut self) {
                *self = self.truncated();
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() | __that.bits());
            }
            #[inline(always)]
            pub const fn insert(
                &mut self,
                __that: Self,
            ) {
                *self = self.inserted(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn removed(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & !__that.bits());
            }
            #[inline(always)]
            pub const fn remove(
                &mut self,
                __that: Self,
            ) {
                *self = self.removed(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn toggled(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() ^ __that.bits());
            }
            #[inline(always)]
            pub const fn toggle(
                &mut self,
                __that: Self,
            ) {
                *self = self.toggled(__that);
            }
            #[inline(always)]
            pub const fn set(
                &mut self,
                __that: Self,
                __value: bool,
            ) {
                if __value {
                    self.insert(__that);
                }
                else {
                    self.remove(__that);
                }
            }
            #[inline(always)]
            pub const fn clear(&mut self) {
                *self = Self::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn with(
                self,
                __that: Self,
            ) -> Self {
                return self.inserted(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn without(
                self,
                __that: Self,
            ) -> Self {
                return self.removed(__that);
            }
            #[inline(always)]
            pub const fn unset(
                &mut self,
                __that: Self,
            ) {
                self.remove(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersection(
                self,
                __that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & __that.bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn union(
                self,
                __that: Self,
            ) -> Self {
                return self.inserted(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn difference(
                self,
                __that: Self,
            ) -> Self {
                return self.removed(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn symmetric_difference(
                self,
                __that: Self,
            ) -> Self {
                return self.toggled(__that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn complemented(self) -> Self {
                return Self::from_bits_retain(!self.bits() & KNOWN);
            }
            #[inline(always)]
            pub const fn complement(&mut self) {
                *self = self.complemented();
            }
        }
        impl From<MyFlag> for MyFlags {
            #[inline(always)]
            fn from(__flag: MyFlag) -> Self {
                return __flag.into_value();
            }
        }
        impl core::ops::Not for MyFlags {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.complemented();
            }
        }
        impl MyFlag {
            #[must_use]
            #[inline(always)]
            pub const fn name(self) -> &'static str {
                return match self {
                    MyFlag::Z => "Z",
                    MyFlag::A => "A",
                    MyFlag::B => "B",
                    MyFlag::C => "C",
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn items() -> &'static [Self] {
                const ITEMS: &'static [MyFlag] = &[
                    MyFlag::Z,
                    MyFlag::A,
                    MyFlag::B,
                    MyFlag::C,
                ];
                return ITEMS;
            }
            #[must_use]
            #[inline(always)]
            pub fn from_name(__name: &str) -> Option<Self> {
                return match __name {
                    "Z" => Some(MyFlag::Z),
                    "A" => Some(MyFlag::A),
                    "B" => Some(MyFlag::B),
                    "C" => Some(MyFlag::C),
                    _ => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u128 {
                return self as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_value(self) -> MyFlags {
                return MyFlags::from_bits_retain(self.raw());
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> MyFlags {
                return MyFlags::from_bits_retain(KNOWN);
            }
            #[inline(always)]
            pub fn iter() -> impl Iterator<Item = Self> {
                return __IterItems { index: 0 };
            }
            #[inline(always)]
            pub fn iter_values() -> impl Iterator<Item = MyFlags> {
                return __IterValues {
                    source: KNOWN,
                    remaining: KNOWN,
                    index: 0,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                __that: Self,
            ) -> MyFlags {
                return self.into_value().inserted(__that.into_value());
            }
        }
        impl MyFlag {
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(__bits: u128) -> MyFlags {
                return MyFlags::from_bits_retain(__bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> MyFlags {
                return MyFlags::empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_named() -> MyFlags {
                return MyFlags::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_known() -> MyFlags {
                return MyFlags::all();
            }
            #[must_use]
            #[inline(always)]
            pub const fn all_unknown() -> MyFlags {
                return MyFlags::from_bits_retain(!KNOWN);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(__bits: u128) -> Option<MyFlags> {
                return MyFlags::from_bits(__bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(__bits: u128) -> MyFlags {
                return MyFlags::from_bits_truncate(__bits);
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, MyFlags)> {
                return MyFlags::iter_defined_names();
            }
        }
        impl core::fmt::Display for MyFlag {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.name(), __f);
            }
        }
        impl<__T> core::ops::BitAnd<__T> for MyFlag
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = __FlagSeal::conv_my_flag(__rhs);
                return self
                    .into_value()
                    .intersection(MyFlags::from_bits_retain(__rhs));
            }
        }
        impl<__T> core::ops::BitOr<__T> for MyFlag
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = __FlagSeal::conv_my_flag(__rhs);
                return self
                    .into_value()
                    .union(MyFlags::from_bits_retain(__rhs));
            }
        }
        impl<__T> core::ops::BitXor<__T> for MyFlag
        where
            __T: __FlagBit + __FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = __FlagSeal::conv_my_flag(__rhs);
                return self
                    .into_value()
                    .symmetric_difference(MyFlags::from_bits_retain(__rhs));
            }
        }
        impl core::ops::Shl<usize> for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return self.into_value() << __rhs;
            }
        }
        impl core::ops::Shr<usize> for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return self.into_value() >> __rhs;
            }
        }
        impl PartialEq<MyFlags> for MyFlag {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &MyFlags,
            ) -> bool {
                return self.raw() == __rhs.raw();
            }
        }
        impl PartialOrd<MyFlags> for MyFlag {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &MyFlags,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&__rhs.raw());
            }
        }
        impl core::ops::Not for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        struct __IterItems {
            index: usize,
        }
        impl Iterator for __IterItems {
            type Item = MyFlag;
            fn next(&mut self) -> Option<Self::Item> {
                let __items = MyFlag::items();
                if self.index < __items.len() {
                    let __next = __items[self.index];
                    self.index += 1;
                    return Some(__next);
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let __left = MyFlag::items().len() - self.index;
                return (__left, Some(__left));
            }
        }
        struct __IterFlags {
            source: u128,
            remaining: u128,
            index: usize,
        }
        impl Iterator for __IterFlags {
            type Item = MyFlag;
            fn next(&mut self) -> Option<Self::Item> {
                let __items = MyFlag::items();
                while self.index < __items.len() && self.remaining != 0 {
                    let __flag = __items[self.index];
                    let __bits = __flag.raw();
                    self.index += 1;
                    if self.source & __bits == __bits
                        && self.remaining & __bits != 0
                    {
                        self.remaining &= !__bits;
                        return Some(__flag);
                    }
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                return (0, Some(self.remaining.count_ones() as usize));
            }
        }
        struct __IterValues {
            source: u128,
            remaining: u128,
            index: usize,
        }
        impl Iterator for __IterValues {
            type Item = MyFlags;
            fn next(&mut self) -> Option<Self::Item> {
                let __items = MyFlag::items();
                while self.index < __items.len() && self.remaining != 0 {
                    let __flag = __items[self.index];
                    let __bits = __flag.raw();
                    self.index += 1;
                    if self.source & __bits == __bits
                        && self.remaining & __bits != 0
                    {
                        self.remaining &= !__bits;
                        return Some(__flag.into_value());
                    }
                }
                if self.remaining != 0 {
                    let __unknown = self.remaining;
                    self.remaining = 0;
                    return Some(<Self::Item>::from_bits_retain(__unknown));
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let __most = self.remaining.count_ones() as usize;
                let __least = if __most == 0 { 0 } else { 1 };
                return (__least, Some(__most));
            }
        }
        trait __FlagSeal {
            fn conv_my_flag(self) -> u128;
        }
        trait __FlagBit: __FlagSeal {}
        impl __FlagSeal for MyFlag {
            #[inline(always)]
            fn conv_my_flag(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl __FlagBit for MyFlag {}
        impl __FlagSeal for MyFlags {
            #[inline(always)]
            fn conv_my_flag(self) -> u128 {
                return MyFlags::raw(self);
            }
        }
        impl __FlagBit for MyFlags {}
        impl core::fmt::Display for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __source = self.bits();
                let mut __remaining = __source;
                let mut __first = true;
                let __items = MyFlag::items();
                let mut __index = 0;
                while __index < __items.len() {
                    let __flag = __items[__index];
                    let __bits = __flag.raw();
                    __index += 1;
                    if __source & __bits == __bits && __remaining & __bits != 0
                    {
                        if !__first {
                            __formatter.write_str(" | ")?;
                        }
                        __formatter.write_str(__flag.name())?;
                        __first = false;
                        __remaining &= !__bits;
                    }
                }
                if __remaining != 0 {
                    if !__first {
                        __formatter.write_str(" | ")?;
                    }
                    return core::fmt::Write::write_fmt(
                        __formatter,
                        format_args!(
                            "0x{:x}",
                            __remaining as ::core::primitive::u128,
                        ),
                    );
                }
                return Ok(());
            }
        }
        impl core::str::FromStr for MyFlag {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(__source.trim()).ok_or(());
            }
        }
        impl core::str::FromStr for MyFlags {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __source = __source.trim();
                let mut __bits: u128 = 0;
                if !__source.is_empty() {
                    for __part in __source.split('|') {
                        let __part = __part.trim();
                        if __part.is_empty() {
                            return Err(());
                        }
                        let __value =
                            if let Some(__hex) = __part.strip_prefix("0x") {
                                if __hex.is_empty() {
                                    return Err(());
                                }
                                match <u128>::from_str_radix(__hex, 16) {
                                    Ok(__value) => __value as u128,
                                    Err(_) => {
                                        return Err(());
                                    }
                                }
                            }
                            else {
                                match MyFlag::from_name(__part) {
                                    Some(__flag) => __flag.raw(),
                                    None => {
                                        return Err(());
                                    }
                                }
                            };
                        __bits |= __value;
                    }
                }
                return Ok(Self(__bits));
            }
        }
    };
}
#[allow(unused_imports)]
pub use __my_flag::MyFlag;
#[allow(unused_imports)]
pub use __my_flag::MyFlags;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod __typekin_marker_tree_for_MyFlag {
    #[allow(unused_imports)]
    use super::*;
    trait MarkerTreeRoot {}
    #[allow(private_bounds)]
    pub trait FlagState:
        MarkerTreeRoot
        + Clone
        + Copy
        + core::fmt::Debug
        + Default
        + PartialEq
        + Eq
        + core::hash::Hash
        + PartialOrd
        + Ord
    {
    }
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::default::Default,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Enabled;

    impl MarkerTreeRoot for Enabled {}
    impl FlagState for Enabled {}
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::default::Default,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Disabled;

    impl MarkerTreeRoot for Disabled {}
    impl FlagState for Disabled {}
}
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyFlag::Disabled;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyFlag::Enabled;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyFlag::FlagState;

const A_BITS: u128 = MyFlag::A.into_value().bits();

fn main() {
    let lhs = MyFlag::A;
    let rhs = MyFlag::B.into_value();

    assert_eq!(lhs.to_string(), "A");
    assert_eq!(A_BITS, 10);
    assert_eq!(lhs.into_value().to_string(), "A");
    assert_eq!(
        "A | 0x1".parse::<MyFlags>().unwrap().bits(),
        MyFlag::B.raw(),
    );
    println!("{:?}", (lhs & rhs) == (lhs & rhs));
    println!("{}", rhs & lhs);
    println!("{}", lhs & rhs);
    println!("{}", lhs);

    for x in MyFlag::items() {
        println!("{}", x.name());
    }

    let v: MyFlags = MyFlag::C & MyFlag::B;
    println!("auto-conv: {:?}", v);
}
