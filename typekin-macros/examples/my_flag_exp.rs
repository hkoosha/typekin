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
        if !(size_of::<MyFlags>() == size_of::<u128>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyFlags>() == align_of::<u128>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_my_flags(self) -> u128;
        }
        trait Make: Seal {
            fn make(self) -> MyFlags;

            fn try_make(self) -> Result<MyFlags, u128>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for MyFlags {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return Self::raw(self);
            }
        }
        impl Seal for MyFlag {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl Bit for MyFlag {}
        impl Make for MyFlag {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Make for MyFlags {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Seal for u128 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl Bit for u128 {}
        impl Make for u128 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Math for u128 {}
        impl Rel for u128 {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl Make for u16 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Seal for u32 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl Make for u32 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Seal for u64 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl Make for u64 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        impl Seal for usize {
            #[inline(always)]
            fn conv_my_flags(self) -> u128 {
                return self as u128;
            }
        }
        impl Make for usize {
            #[inline(always)]
            fn make(self) -> MyFlags {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyFlags, u128> {
                let raw = <Self as Seal>::conv_my_flags(self);
                return MyFlags::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: MyFlags,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: MyFlags,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: MyFlags,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: MyFlags,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: MyFlags,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyFlags,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyFlags,
                rhs: Self,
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
                rhs: Self,
            ) -> u128 {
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
                return Self::_result_or_panic(u128::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u128::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u128>()]) -> Self {
                return Self::_result_or_panic(u128::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u128>()]) -> Self {
                return Self::_result_or_panic(u128::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u128>()]) -> Self {
                return Self::_result_or_panic(u128::from_le_bytes(bytes));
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
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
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
            pub fn checked_shr(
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
        impl MyFlags {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> MyFlags
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<MyFlags, u128>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u128) -> MyFlags {
                return Self::_or_panic(it);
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
                let it = Self::raw(self);
                return it as u128;
            }
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u128>
            where
                F: FnOnce(u128) -> u128,
            {
                let value = function(Self::raw(self));
                return Ok(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u128) -> u128,
            {
                let value = function(Self::raw(self));
                return Self(value);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as u128;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let r = Self::raw(self);
                let t = r as i128;
                let s = t as u128;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as u128 == r && t < f32::INFINITY {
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
                return if t as u128 == r
                    && t < 340282366920938463463374607431768211456.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_make(it: u128) -> Result<Self, u128> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u128) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u128) -> Result<Self, u128> {
                return Ok(Self::_or_panic(it));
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
            pub const fn within_read(value: u128) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(value: u128) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u128) -> Option<Self> {
                return Some(Self(value));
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyFlags").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyFlags {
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
        impl Eq for MyFlags {}
        impl Ord for MyFlags {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs + rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_add(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs + rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_add(
                lhs: MyFlags,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: u128,
            ) -> Self::Output {
                return <u128 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as AddRhs>::add(*self, rhs);
            }
        }
        impl SubRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs - rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_sub(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs - rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_sub(
                lhs: MyFlags,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: u128,
            ) -> Self::Output {
                return <u128 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as SubRhs>::sub(*self, rhs);
            }
        }
        impl MulRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs * rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_mul(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs * rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_mul(
                lhs: MyFlags,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: u128,
            ) -> Self::Output {
                return <u128 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as MulRhs>::mul(*self, rhs);
            }
        }
        impl DivRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs / rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_div(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs / rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_div(
                lhs: MyFlags,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: u128,
            ) -> Self::Output {
                return <u128 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as DivRhs>::div(*self, rhs);
            }
        }
        impl RemRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs % rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_rem(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<MyFlags> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as RemRhs>::rem(*self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs % rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
            type Value = MyFlags;
            #[inline(always)]
            fn checked_rem(
                lhs: MyFlags,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyFlags::_make(value),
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
                rhs: u128,
            ) -> Self::Output {
                return <u128 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u128> for MyFlags {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as RemRhs>::rem(*self, rhs);
            }
        }
        impl BitAndRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs & rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs & rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u128,
            ) -> Self::Output {
                return <u128 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyFlag,
            ) {
                *self = <MyFlag as BitAndRhs>::bitand(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl BitOrRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs | rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs | rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u128,
            ) -> Self::Output {
                return <u128 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyFlag,
            ) {
                *self = <MyFlag as BitOrRhs>::bitor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl BitXorRhs for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                lhs: MyFlags,
                rhs: MyFlags,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = MyFlags::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyFlags> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyFlags,
            ) -> Self::Output {
                return <MyFlags as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyFlags> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyFlags,
            ) {
                *self = <MyFlags as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                lhs: MyFlags,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyFlags::raw(lhs);
                let rhs = Seal::conv_my_flags(rhs);
                let value = lhs ^ rhs;
                let value = MyFlags::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<MyFlag> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyFlag,
            ) -> Self::Output {
                return <MyFlag as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u128> for MyFlags {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u128,
            ) -> Self::Output {
                return <u128 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<MyFlag> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyFlag,
            ) {
                *self = <MyFlag as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u128> for MyFlags {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u128,
            ) {
                *self = <u128 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<usize> for MyFlags {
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
        impl core::ops::ShlAssign<usize> for MyFlags {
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
        impl core::ops::Shr<usize> for MyFlags {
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
        impl core::ops::ShrAssign<usize> for MyFlags {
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
        impl core::fmt::Binary for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyFlags {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u128> for MyFlags
        where
            u128: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u128,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u128 as Seal>::conv_my_flags(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u128> for MyFlags
        where
            u128: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u128,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u128 as Seal>::conv_my_flags(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self) < <u128 as Seal>::conv_my_flags(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self) <= <u128 as Seal>::conv_my_flags(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self) > <u128 as Seal>::conv_my_flags(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u128,
            ) -> bool {
                return Self::raw(*self) >= <u128 as Seal>::conv_my_flags(*rhs);
            }
        }
        impl PartialOrd for MyFlags {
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
        impl PartialEq<MyFlags> for u128 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return *self == MyFlags::raw(*rhs);
            }
        }
        impl PartialOrd<MyFlags> for u128 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &MyFlags,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = MyFlags::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return *self < MyFlags::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return *self <= MyFlags::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return *self > MyFlags::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return *self >= MyFlags::raw(*rhs);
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
            pub const fn from_bits_retain(bits: u128) -> Self {
                return Self::_or_panic(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn empty() -> Self {
                return Self::from_bits_retain(0);
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> Self {
                return MyFlag::all();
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
                return Self::from_bits_retain(!Self::all().bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn known_bits(self) -> u128 {
                return self.bits() & Self::all().bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn unknown_bits(self) -> u128 {
                return self.bits() & !Self::all().bits();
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
                return self.unknown_bits() != Self::empty().bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u128) -> Option<Self> {
                let value = Self::from_bits_retain(bits);
                return if value.contains_unknown_bits() {
                    None
                }
                else {
                    Some(value)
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
            pub const fn from_bits_truncate(bits: u128) -> Self {
                return Self::from_bits_retain(bits).truncated();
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
            pub fn from_name(name: &str) -> Option<Self> {
                return match MyFlag::from_name(name) {
                    Some(flag) => Some(flag.into_value()),
                    None => None,
                };
            }
            #[inline(always)]
            pub const fn into_flag(self) -> Result<MyFlag, Self> {
                let items = MyFlag::items();
                let max = items.len();
                let mut i = 0;
                while i < max {
                    let flag = items[i];
                    if flag.into_value().bits() == self.bits() {
                        return Ok(flag);
                    }
                    i += 1;
                }
                return Err(self);
            }
            #[inline(always)]
            pub fn iter_known_flags(self) -> impl Iterator<Item = MyFlag> {
                return IterFlags {
                    value: self,
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter(self) -> impl Iterator<Item = Self> {
                return IterValues {
                    value: self,
                    index: 0,
                };
            }
            #[inline(always)]
            pub fn iter_names(
                self
            ) -> impl Iterator<Item = (&'static str, Self)> {
                return self
                    .iter_known_flags()
                    .map(|flag| (flag.name(), flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_defined_names()
            -> impl Iterator<Item = (&'static str, Self)> {
                return MyFlag::iter()
                    .map(|flag| (flag.name(), flag.into_value()));
            }
            #[inline(always)]
            pub fn iter_equal_names(
                self
            ) -> impl Iterator<Item = &'static str> {
                return MyFlag::iter()
                    .filter(move |flag| flag.into_value() == self)
                    .map(|flag| flag.name());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(self) -> bool {
                return self.bits() == 0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_all(self) -> bool {
                return self.contains_all(Self::all());
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_exactly_all_known_bits(self) -> bool {
                return self.bits() == Self::all().bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersects(
                self,
                that: Self,
            ) -> bool {
                return self.bits() & that.bits() != 0;
            }
            #[must_use]
            #[inline(always)]
            pub fn contains<T>(
                self,
                that: T,
            ) -> bool
            where
                T: Into<Self>,
            {
                return self.contains_all(that.into());
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_all(
                self,
                that: Self,
            ) -> bool {
                return self.bits() & that.bits() == that.bits();
            }
            #[must_use]
            #[inline(always)]
            pub const fn contains_any(
                self,
                that: Self,
            ) -> bool {
                return self.intersects(that);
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
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() | that.bits());
            }
            #[inline(always)]
            pub const fn insert(
                &mut self,
                that: Self,
            ) {
                *self = self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn removed(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & !that.bits());
            }
            #[inline(always)]
            pub const fn remove(
                &mut self,
                that: Self,
            ) {
                *self = self.removed(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn toggled(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() ^ that.bits());
            }
            #[inline(always)]
            pub const fn toggle(
                &mut self,
                that: Self,
            ) {
                *self = self.toggled(that);
            }
            #[inline(always)]
            pub const fn set(
                &mut self,
                that: Self,
                value: bool,
            ) {
                if value {
                    self.insert(that);
                }
                else {
                    self.remove(that);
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
                that: Self,
            ) -> Self {
                return self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn without(
                self,
                that: Self,
            ) -> Self {
                return self.removed(that);
            }
            #[inline(always)]
            pub const fn unset(
                &mut self,
                that: Self,
            ) {
                self.remove(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn intersection(
                self,
                that: Self,
            ) -> Self {
                return Self::from_bits_retain(self.bits() & that.bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn union(
                self,
                that: Self,
            ) -> Self {
                return self.inserted(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn difference(
                self,
                that: Self,
            ) -> Self {
                return self.removed(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn symmetric_difference(
                self,
                that: Self,
            ) -> Self {
                return self.toggled(that);
            }
            #[must_use]
            #[inline(always)]
            pub const fn complemented(self) -> Self {
                return Self::from_bits_retain(
                    !self.bits() & Self::all().bits(),
                );
            }
            #[inline(always)]
            pub const fn complement(&mut self) {
                *self = self.complemented();
            }
        }
        impl From<MyFlag> for MyFlags {
            #[inline(always)]
            fn from(flag: MyFlag) -> Self {
                return flag.into_value();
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
            #[inline(always)]
            #[must_use]
            pub const fn name(self) -> &'static str {
                return match self {
                    MyFlag::Z => "Z",
                    MyFlag::A => "A",
                    MyFlag::B => "B",
                    MyFlag::C => "C",
                };
            }
            #[inline(always)]
            #[must_use]
            pub const fn items() -> &'static [Self] {
                const ITEMS: &'static [MyFlag] = &[
                    MyFlag::Z,
                    MyFlag::A,
                    MyFlag::B,
                    MyFlag::C,
                ];
                return ITEMS;
            }
            #[inline]
            #[must_use]
            pub fn from_name(name: &str) -> Option<Self> {
                return match name {
                    "Z" => Some(MyFlag::Z),
                    "A" => Some(MyFlag::A),
                    "B" => Some(MyFlag::B),
                    "C" => Some(MyFlag::C),
                    _ => None,
                };
            }
            #[inline(always)]
            #[must_use]
            pub const fn raw(self) -> u128 {
                return self as u128;
            }
            #[inline(always)]
            #[must_use]
            pub const fn into_value(self) -> MyFlags {
                return MyFlags::from_bits_retain(self.raw());
            }
            #[must_use]
            #[inline(always)]
            pub const fn all() -> MyFlags {
                #[allow(clippy::unnecessary_cast)]
                return MyFlags::from_bits_retain(
                    0 as u128
                        | MyFlag::Z as u128
                        | MyFlag::A as u128
                        | MyFlag::B as u128
                        | MyFlag::C as u128,
                );
            }
            #[inline(always)]
            pub fn iter() -> impl Iterator<Item = Self> {
                return IterItems { index: 0 };
            }
            #[inline(always)]
            pub fn iter_values() -> impl Iterator<Item = MyFlags> {
                return MyFlags::all().iter();
            }
            #[must_use]
            #[inline(always)]
            pub const fn inserted(
                self,
                that: Self,
            ) -> MyFlags {
                return self.into_value().inserted(that.into_value());
            }
        }
        impl MyFlag {
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_retain(bits: u128) -> MyFlags {
                return MyFlags::from_bits_retain(bits);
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
                return MyFlags::from_bits_retain(!MyFlags::all().bits());
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits(bits: u128) -> Option<MyFlags> {
                return MyFlags::from_bits(bits);
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_bits_truncate(bits: u128) -> MyFlags {
                return MyFlags::from_bits_truncate(bits);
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
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.name(), f);
            }
        }
        impl<T> core::ops::BitAnd<T> for MyFlag
        where
            T: FlagBit + FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = FlagSeal::conv_my_flag(rhs);
                return self
                    .into_value()
                    .intersection(MyFlags::from_bits_retain(rhs));
            }
        }
        impl<T> core::ops::BitOr<T> for MyFlag
        where
            T: FlagBit + FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = FlagSeal::conv_my_flag(rhs);
                return self.into_value().union(MyFlags::from_bits_retain(rhs));
            }
        }
        impl<T> core::ops::BitXor<T> for MyFlag
        where
            T: FlagBit + FlagSeal,
        {
            type Output = MyFlags;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = FlagSeal::conv_my_flag(rhs);
                return self
                    .into_value()
                    .symmetric_difference(MyFlags::from_bits_retain(rhs));
            }
        }
        impl core::ops::Shl<usize> for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self.into_value() << rhs;
            }
        }
        impl core::ops::Shr<usize> for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self.into_value() >> rhs;
            }
        }
        impl PartialEq<MyFlags> for MyFlag {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &MyFlags,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialOrd<MyFlags> for MyFlag {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &MyFlags,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&rhs.raw());
            }
        }
        impl core::ops::Not for MyFlag {
            type Output = MyFlags;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        struct IterItems {
            index: usize,
        }
        impl Iterator for IterItems {
            type Item = MyFlag;
            fn next(&mut self) -> Option<Self::Item> {
                let items = MyFlag::items();
                let max = items.len();
                while self.index < max {
                    let next = items[self.index];
                    self.index += 1;
                    return Some(next);
                }
                return None;
            }
            #[inline(always)]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let max = MyFlag::items().len();
                return (max, Some(max));
            }
        }
        struct IterFlags {
            value: MyFlags,
            index: usize,
        }
        impl Iterator for IterFlags {
            type Item = MyFlag;
            fn next(&mut self) -> Option<Self::Item> {
                let items = MyFlag::items();
                let max = items.len();
                while self.index < max {
                    let next = items[self.index];
                    self.index += 1;
                    if self.value.contains_all(next.into_value()) {
                        self.value = self.value.without(next.into_value());
                        return Some(next);
                    }
                }
                return None;
            }
            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let bound = MyFlags::raw(self.value).count_ones() as usize;
                return (bound, Some(bound));
            }
        }
        struct IterValues {
            value: MyFlags,
            index: usize,
        }
        impl Iterator for IterValues {
            type Item = MyFlags;
            fn next(&mut self) -> Option<Self::Item> {
                let items = MyFlag::items();
                let max = items.len();
                while self.index < max {
                    let next = items[self.index].into_value();
                    self.index += 1;
                    if self.value.contains_all(next) {
                        self.value = self.value.without(next);
                        return Some(next);
                    }
                }
                if !self.value.is_empty() {
                    let it = self.value;
                    self.value = Self::Item::empty();
                    return Some(it);
                }
                return None;
            }
            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let bound =
                    (MyFlags::raw(self.value).count_ones() + 1) as usize;
                return (bound, Some(bound));
            }
        }
        trait FlagSeal {
            fn conv_my_flag(self) -> u128;
        }
        trait FlagBit: FlagSeal {}
        impl FlagSeal for MyFlag {
            #[inline(always)]
            fn conv_my_flag(self) -> u128 {
                return MyFlag::raw(self);
            }
        }
        impl FlagBit for MyFlag {}
        impl FlagSeal for MyFlags {
            #[inline(always)]
            fn conv_my_flag(self) -> u128 {
                return MyFlags::raw(self);
            }
        }
        impl FlagBit for MyFlags {}
        impl core::fmt::Display for MyFlags {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let mut remaining = self.bits();
                let mut first = true;
                let items = MyFlag::items();
                let mut index = 0;
                while index < items.len() {
                    let flag = items[index];
                    let bits = flag.raw();
                    index += 1;
                    if bits != 0 && remaining & bits == bits {
                        if !first {
                            formatter.write_str(" | ")?;
                        }
                        formatter.write_str(flag.name())?;
                        first = false;
                        remaining &= !bits;
                    }
                }
                if remaining != 0 {
                    if !first {
                        formatter.write_str(" | ")?;
                    }
                    return core::fmt::Write::write_fmt(
                        formatter,
                        format_args!("0x{:x}", remaining as u128,),
                    );
                }
                return Ok(());
            }
        }
        impl core::str::FromStr for MyFlag {
            type Err = ();
            #[inline]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(source.trim()).ok_or(());
            }
        }
        impl core::str::FromStr for MyFlags {
            type Err = ();
            #[inline]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let source = source.trim();
                let mut bits: u128 = 0;
                if !source.is_empty() {
                    for part in source.split('|') {
                        let part = part.trim();
                        if part.is_empty() {
                            return Err(());
                        }
                        let value = if let Some(hex) = part.strip_prefix("0x") {
                            if hex.is_empty() {
                                return Err(());
                            }
                            match <u128>::from_str_radix(hex, 16) {
                                Ok(value) => value as u128,
                                Err(_) => {
                                    return Err(());
                                }
                            }
                        }
                        else {
                            match MyFlag::from_name(part) {
                                Some(flag) => flag.raw(),
                                None => {
                                    return Err(());
                                }
                            }
                        };
                        bits |= value;
                    }
                }
                return Ok(Self(bits));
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
