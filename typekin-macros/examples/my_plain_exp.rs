#![allow(dead_code)]
#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(derive_const)]

#[doc(hidden)]
mod __my_plain {
    #[repr(transparent)]
    #[derive(::core::marker::Copy)]
    #[derive_const(::core::clone::Clone)]
    #[derive_const(::core::cmp::PartialEq)]
    pub struct MyPlain(i64);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<MyPlain>() == size_of::<i64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyPlain>() == align_of::<i64>()) {
            core::panic!("invalid integral storage alignment");
        };
        const trait __Seal {
            fn conv_my_plain(self) -> i64;
        }
        const trait __Make: [const] __Seal {
            #[inline(always)]
            fn make(self) -> MyPlain
            where
                Self: Sized,
            {
                let __raw = <Self as __Seal>::conv_my_plain(self);
                return MyPlain::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyPlain, i64>
            where
                Self: Sized,
            {
                let __raw = <Self as __Seal>::conv_my_plain(self);
                return MyPlain::_try_make(__raw);
            }
        }
        const trait __Math: [const] __Seal {}
        const trait __Bit: [const] __Seal {}
        const trait __Rel: [const] __Seal {}
        const impl __Seal for MyPlain {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return Self::raw(self);
            }
        }
        const impl __Make for MyPlain {}
        const impl __Seal for i16 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for i16 {}
        const impl __Seal for i32 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for i32 {}
        const impl __Seal for i64 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Bit for i64 {}
        const impl __Make for i64 {}
        const impl __Math for i64 {}
        const impl __Rel for i64 {}
        const impl __Seal for i8 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for i8 {}
        const impl __Seal for isize {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for isize {}
        const impl __Seal for u16 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for u16 {}
        const impl __Seal for u32 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for u32 {}
        const impl __Seal for u8 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl __Make for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl __Seal for usize {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl __Make for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> MyPlain {
                let __wide = self;
                let __raw = __wide as i64;
                if !(__wide as u128 <= i64::MAX as u128) {
                    core::panic!("MyPlain: value rejected")
                }
                return MyPlain::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyPlain, i64> {
                let __wide = self;
                let __raw = __wide as i64;
                if !(__wide as u128 <= i64::MAX as u128) {
                    return Err(__raw);
                }
                return MyPlain::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __AddRhs {
            type Output;
            fn add(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __SubRhs {
            type Output;
            fn sub(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __MulRhs {
            type Output;
            fn mul(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __DivRhs {
            type Output;
            fn div(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __RemRhs {
            type Output;
            fn rem(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __BitAndRhs {
            type Output;
            fn bitand(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __BitOrRhs {
            type Output;
            fn bitor(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait __BitXorRhs {
            type Output;
            fn bitxor(
                __lhs: MyPlain,
                __rhs: Self,
            ) -> Self::Output;
        }
        impl MyPlain {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = i64::BITS;
        }
        impl MyPlain {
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
                return Self::_result_or_panic(Self::raw(self).isqrt());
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
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<i64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<i64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<i64>()] {
                return Self::raw(self).to_ne_bytes();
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
                return Self::_result_or_panic(i64::from_be(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(__value: Self) -> Self {
                return Self::_result_or_panic(i64::from_le(Self::raw(
                    __value,
                )));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<i64>()]
            ) -> Self {
                return Self::_result_or_panic(i64::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<i64>()]
            ) -> Self {
                return Self::_result_or_panic(i64::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<i64>()]
            ) -> Self {
                return Self::_result_or_panic(i64::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn abs(self) -> Self {
                let __it = Self::raw(self).abs();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn unsigned_abs(self) -> u64 {
                return Self::raw(self).unsigned_abs();
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                __rhs: Self,
            ) -> u64 {
                return Self::raw(self).abs_diff(Self::raw(__rhs));
            }
            #[must_use]
            #[inline(always)]
            pub const fn signum(self) -> Self {
                let __it = Self::raw(self).signum();
                return Self::_result_or_panic(__it);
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
            #[track_caller]
            pub const fn pow(
                self,
                __exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(__exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_unsigned(self) -> u64 {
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
                __rhs: u32,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match __lhs.checked_shl(__rhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shr(
                self,
                __rhs: u32,
            ) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match __lhs.checked_shr(__rhs) {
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
        impl MyPlain {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub const fn of<__T>(__it: __T) -> MyPlain
            where
                __T: [const] __Make + [const] core::marker::Destruct,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub const fn try_of<__T>(__it: __T) -> Result<MyPlain, i64>
            where
                __T: [const] __Make + [const] core::marker::Destruct,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: i64) -> MyPlain {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i64 {
                return self.0;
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
            #[inline(always)]
            pub const fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, i64>
            where
                __F:
                    [const] FnOnce(i64) -> i64 + [const] core::marker::Destruct,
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
                __F:
                    [const] FnOnce(i64) -> i64 + [const] core::marker::Destruct,
            {
                let __value = __function(Self::raw(self));
                return Self(__value);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as i64;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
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
                let __s = __t as i64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let __r = Self::raw(self);
                let __t = __r as u8;
                let __s = __t as i64;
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
                let __s = __t as i64;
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
                let __s = __t as i64;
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
                let __s = __t as i64;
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
                let __s = __t as i64;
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
                let __s = __t as i64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as i64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as i64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as i64 == __r && __t < 9223372036854775808.0 {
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
                return if __t as i64 == __r && __t < 9223372036854775808.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(i64::MIN);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(i64::MAX);
            #[inline(always)]
            pub const fn try_make(__it: i64) -> Result<Self, i64> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: i64) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: i64) -> Result<Self, i64> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (true, i64::BITS);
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
                        9223372036854775808u128,
                        false,
                        9223372036854775807u128,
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
            pub const fn within_read(__value: i64) -> Option<Self> {
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(__value: i64) -> Self {
                return Self(__value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: i64) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        impl AsRef<i64> for MyPlain {
            #[inline(always)]
            fn as_ref(&self) -> &i64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for MyPlain {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <i64 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return Ok(Self(__value));
            }
        }
        #[cfg(target_pointer_width = "64")]
        const impl From<MyPlain> for isize {
            #[inline(always)]
            fn from(__value: MyPlain) -> Self {
                return <MyPlain>::into_isize(__value);
            }
        }
        const impl From<MyPlain> for i64 {
            #[inline(always)]
            fn from(__value: MyPlain) -> Self {
                return <MyPlain>::into_i64(__value);
            }
        }
        const impl From<MyPlain> for i128 {
            #[inline(always)]
            fn from(__value: MyPlain) -> Self {
                return <MyPlain>::into_i128(__value);
            }
        }
        const impl TryFrom<MyPlain> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_usize(__value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl TryFrom<MyPlain> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_isize(__value);
            }
        }
        const impl TryFrom<MyPlain> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u8(__value);
            }
        }
        const impl TryFrom<MyPlain> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u16(__value);
            }
        }
        const impl TryFrom<MyPlain> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u32(__value);
            }
        }
        const impl TryFrom<MyPlain> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u64(__value);
            }
        }
        const impl TryFrom<MyPlain> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u128(__value);
            }
        }
        const impl TryFrom<MyPlain> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_i8(__value);
            }
        }
        const impl TryFrom<MyPlain> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_i16(__value);
            }
        }
        const impl TryFrom<MyPlain> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_i32(__value);
            }
        }
        const impl TryFrom<MyPlain> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_f32(__value);
            }
        }
        const impl TryFrom<MyPlain> for f64 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_f64(__value);
            }
        }
        impl core::fmt::Debug for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("MyPlain").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyPlain {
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
        const impl Eq for MyPlain {}
        const impl Ord for MyPlain {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        const impl __AddRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_add(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __AddRhs>::add(*self, __rhs);
            }
        }
        const impl<__T> __AddRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs + __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_add(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Add<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::AddAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __AddRhs>::add(*self, __rhs);
            }
        }
        const impl __SubRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_sub(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __SubRhs>::sub(*self, __rhs);
            }
        }
        const impl<__T> __SubRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs - __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_sub(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Sub<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::SubAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __SubRhs>::sub(*self, __rhs);
            }
        }
        const impl __MulRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_mul(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __MulRhs>::mul(*self, __rhs);
            }
        }
        const impl<__T> __MulRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs * __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_mul(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Mul<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::MulAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __MulRhs>::mul(*self, __rhs);
            }
        }
        const impl __DivRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_div(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __DivRhs>::div(*self, __rhs);
            }
        }
        const impl<__T> __DivRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs / __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_div(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Div<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::DivAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __DivRhs>::div(*self, __rhs);
            }
        }
        const impl __RemRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_rem(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __RemRhs>::rem(*self, __rhs);
            }
        }
        const impl<__T> __RemRhs for __T
        where
            __T: __Math + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs % __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_rem(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                return match __lhs.checked_rem(__rhs) {
                    Some(__value) => MyPlain::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::Rem<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::RemAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __RemRhs>::rem(*self, __rhs);
            }
        }
        const impl __BitAndRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs & __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<MyPlain> for MyPlain {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        const impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs & __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAnd<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __BitAndRhs>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitAndAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __BitAndRhs>::bitand(*self, __rhs);
            }
        }
        const impl __BitOrRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs | __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<MyPlain> for MyPlain {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        const impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs | __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOr<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __BitOrRhs>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitOrAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __BitOrRhs>::bitor(*self, __rhs);
            }
        }
        const impl __BitXorRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                __lhs: MyPlain,
                __rhs: MyPlain,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = MyPlain::raw(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<MyPlain> for MyPlain {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: MyPlain,
            ) {
                *self = <MyPlain as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        const impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                __lhs: MyPlain,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = MyPlain::raw(__lhs);
                let __rhs = __Seal::conv_my_plain(__rhs);
                let __value = __lhs ^ __rhs;
                let __value = MyPlain::_or_panic(__value);
                return __value;
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXor<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: i64,
            ) -> Self::Output {
                return <i64 as __BitXorRhs>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        const impl core::ops::BitXorAssign<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: i64,
            ) {
                *self = <i64 as __BitXorRhs>::bitxor(*self, __rhs);
            }
        }
        const impl core::ops::Shl<u32> for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: u32,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs << __rhs;
                return Self::_or_panic(__value);
            }
        }
        const impl core::ops::ShlAssign<u32> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: u32,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs << __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        const impl core::ops::Shr<u32> for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: u32,
            ) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = __lhs >> __rhs;
                return Self::_or_panic(__value);
            }
        }
        const impl core::ops::ShrAssign<u32> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: u32,
            ) {
                let __lhs = Self::raw(*self);
                let __value = __lhs >> __rhs;
                *self = Self::_or_panic(__value);
            }
        }
        const impl core::ops::Neg for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = -__lhs;
                return Self::_or_panic(__value);
            }
        }
        const impl core::ops::Not for MyPlain {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = !__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Binary for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        const impl PartialEq<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &i64,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <i64 as __Seal>::conv_my_plain(*__rhs);
                return __lhs == __rhs;
            }
        }
        const impl PartialOrd<i64> for MyPlain
        where
            i64: [const] __Seal + [const] core::marker::Destruct + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &i64,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <i64 as __Seal>::conv_my_plain(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &i64,
            ) -> bool {
                return Self::raw(*self)
                    < <i64 as __Seal>::conv_my_plain(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &i64,
            ) -> bool {
                return Self::raw(*self)
                    <= <i64 as __Seal>::conv_my_plain(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &i64,
            ) -> bool {
                return Self::raw(*self)
                    > <i64 as __Seal>::conv_my_plain(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &i64,
            ) -> bool {
                return Self::raw(*self)
                    >= <i64 as __Seal>::conv_my_plain(*__rhs);
            }
        }
        const impl PartialOrd for MyPlain {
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
pub use __my_plain::MyPlain;

fn main() {
    println!("{:?}", MyPlain::make(123));
}
