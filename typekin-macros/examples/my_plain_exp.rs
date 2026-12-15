// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#![allow(dead_code)]
#![feature(const_clone)]
#![feature(const_cmp)]
#![feature(const_convert)]
#![feature(const_destruct)]
#![feature(const_ops)]
#![feature(const_trait_impl)]
#![feature(derive_const)]

#[doc(hidden)]
mod my_plain {
    #[repr(transparent)]
    #[derive(::core::marker::Copy)]
    #[derive_const(::core::clone::Clone)]
    #[derive_const(::core::cmp::PartialEq)]
    pub struct MyPlain(i64);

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
    const _: () = {
        if !(size_of::<MyPlain>() == size_of::<i64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<MyPlain>() == align_of::<i64>()) {
            core::panic!("invalid integral storage alignment");
        };
        const trait Seal {
            fn conv_my_plain(self) -> i64;
        }
        const trait Make: [const] Seal {
            #[inline(always)]
            fn make(self) -> MyPlain
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_my_plain(self);
                return MyPlain::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<MyPlain, i64>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_my_plain(self);
                return MyPlain::_try_make(raw);
            }
        }
        const trait Math: [const] Seal {}
        const trait Bit: [const] Seal {}
        const trait Rel: [const] Seal {}
        const impl Seal for MyPlain {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return Self::raw(self);
            }
        }
        const impl Make for MyPlain {}
        const impl Seal for i16 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for i16 {}
        const impl Seal for i32 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for i32 {}
        const impl Seal for i64 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Bit for i64 {}
        const impl Make for i64 {}
        const impl Math for i64 {}
        const impl Rel for i64 {}
        const impl Seal for i8 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for i8 {}
        const impl Seal for isize {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for isize {}
        const impl Seal for u16 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for u16 {}
        const impl Seal for u32 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for u32 {}
        const impl Seal for u8 {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        const impl Make for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl Seal for usize {
            #[inline(always)]
            fn conv_my_plain(self) -> i64 {
                return self as i64;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl Make for usize {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait AddRhs {
            type Output;
            fn add(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: MyPlain,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait SubRhs {
            type Output;
            fn sub(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: MyPlain,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait MulRhs {
            type Output;
            fn mul(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: MyPlain,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait DivRhs {
            type Output;
            fn div(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: MyPlain,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait RemRhs {
            type Output;
            fn rem(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: MyPlain,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub const trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: MyPlain,
                rhs: Self,
            ) -> Self::Output;
        }
        impl MyPlain {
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
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(value) => Self::_make(value),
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
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(i64::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(i64::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<i64>()]) -> Self {
                return Self::_result_or_panic(i64::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_be_bytes(bytes: [u8; size_of::<i64>()]) -> Self {
                return Self::_result_or_panic(i64::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn from_le_bytes(bytes: [u8; size_of::<i64>()]) -> Self {
                return Self::_result_or_panic(i64::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn abs(self) -> Self {
                let it = Self::raw(self).abs();
                return Self::_result_or_panic(it);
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
                rhs: Self,
            ) -> u64 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            pub const fn signum(self) -> Self {
                let it = Self::raw(self).signum();
                return Self::_result_or_panic(it);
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
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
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
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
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
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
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
        impl MyPlain {
            #[must_use]
            #[inline(always)]
            pub const fn of<T>(it: T) -> MyPlain
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub const fn try_of<T>(it: T) -> Result<MyPlain, i64>
            where
                T: [const] Make + [const] core::marker::Destruct,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: i64) -> MyPlain {
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i64 {
                return self.0;
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            #[inline(always)]
            pub const fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, i64>
            where
                F: [const] FnOnce(i64) -> i64 + [const] core::marker::Destruct,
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
                F: [const] FnOnce(i64) -> i64 + [const] core::marker::Destruct,
            {
                let value = function(Self::raw(self));
                return Self(value);
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as i64;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as i64;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as i64;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as i64;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as i64;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as i64;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                let s = t as i64;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as i64;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as i64;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                let s = t as i64;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as i64 == r && t < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                let r = Self::raw(self);
                let t = r as f64;
                return if t as i64 == r && t < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            pub const MIN: Self = Self(i64::MIN);
            pub const MAX: Self = Self(i64::MAX);
            #[inline(always)]
            pub const fn try_make(it: i64) -> Result<Self, i64> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: i64) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: i64) -> Result<Self, i64> {
                return Ok(Self::_or_panic(it));
            }
            pub const WITHIN_RAW: (bool, u32) = (true, i64::BITS);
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
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: i64) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _result_or_panic(value: i64) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: i64) -> Option<Self> {
                return Some(Self(value));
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i64 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(value));
            }
        }
        #[cfg(target_pointer_width = "64")]
        const impl From<MyPlain> for isize {
            #[inline(always)]
            fn from(value: MyPlain) -> Self {
                return <MyPlain>::into_isize(value);
            }
        }
        const impl From<MyPlain> for i64 {
            #[inline(always)]
            fn from(value: MyPlain) -> Self {
                return <MyPlain>::into_i64(value);
            }
        }
        const impl From<MyPlain> for i128 {
            #[inline(always)]
            fn from(value: MyPlain) -> Self {
                return <MyPlain>::into_i128(value);
            }
        }
        const impl TryFrom<MyPlain> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        const impl TryFrom<MyPlain> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_isize(value);
            }
        }
        const impl TryFrom<MyPlain> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u8(value);
            }
        }
        const impl TryFrom<MyPlain> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u16(value);
            }
        }
        const impl TryFrom<MyPlain> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u32(value);
            }
        }
        const impl TryFrom<MyPlain> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u64(value);
            }
        }
        const impl TryFrom<MyPlain> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_u128(value);
            }
        }
        const impl TryFrom<MyPlain> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_i8(value);
            }
        }
        const impl TryFrom<MyPlain> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_i16(value);
            }
        }
        const impl TryFrom<MyPlain> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_i32(value);
            }
        }
        const impl TryFrom<MyPlain> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_f32(value);
            }
        }
        const impl TryFrom<MyPlain> for f64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: MyPlain) -> Result<Self, Self::Error> {
                return <MyPlain>::try_into_f64(value);
            }
        }
        impl core::fmt::Debug for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("MyPlain").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for MyPlain {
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
        const impl Eq for MyPlain {}
        const impl Ord for MyPlain {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        const impl AddRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs + rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_add(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Add<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as AddRhs>::add(self, rhs);
            }
        }
        const impl core::ops::AddAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self + rhs;
            }
        }
        const impl<T> AddRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs + rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_add(
                lhs: MyPlain,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Add<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as AddRhs>::add(self, rhs);
            }
        }
        const impl core::ops::AddAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self + rhs;
            }
        }
        const impl SubRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs - rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_sub(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Sub<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as SubRhs>::sub(self, rhs);
            }
        }
        const impl core::ops::SubAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self - rhs;
            }
        }
        const impl<T> SubRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs - rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_sub(
                lhs: MyPlain,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Sub<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as SubRhs>::sub(self, rhs);
            }
        }
        const impl core::ops::SubAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self - rhs;
            }
        }
        const impl MulRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs * rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_mul(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Mul<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as MulRhs>::mul(self, rhs);
            }
        }
        const impl core::ops::MulAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self * rhs;
            }
        }
        const impl<T> MulRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs * rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_mul(
                lhs: MyPlain,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Mul<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as MulRhs>::mul(self, rhs);
            }
        }
        const impl core::ops::MulAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self * rhs;
            }
        }
        const impl DivRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs / rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_div(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Div<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as DivRhs>::div(self, rhs);
            }
        }
        const impl core::ops::DivAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self / rhs;
            }
        }
        const impl<T> DivRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs / rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_div(
                lhs: MyPlain,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Div<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as DivRhs>::div(self, rhs);
            }
        }
        const impl core::ops::DivAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self / rhs;
            }
        }
        const impl RemRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs % rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_rem(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Rem<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as RemRhs>::rem(self, rhs);
            }
        }
        const impl core::ops::RemAssign<MyPlain> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self % rhs;
            }
        }
        const impl<T> RemRhs for T
        where
            T: Math + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs % rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
            type Value = MyPlain;
            #[inline(always)]
            fn checked_rem(
                lhs: MyPlain,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => MyPlain::_make(value),
                    None => None,
                };
            }
        }
        const impl core::ops::Rem<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as RemRhs>::rem(self, rhs);
            }
        }
        const impl core::ops::RemAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self % rhs;
            }
        }
        const impl BitAndRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs & rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
        }
        const impl core::ops::BitAnd<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as BitAndRhs>::bitand(self, rhs);
            }
        }
        const impl core::ops::BitAndAssign<MyPlain> for MyPlain {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self & rhs;
            }
        }
        const impl<T> BitAndRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs & rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
        }
        const impl core::ops::BitAnd<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitand(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as BitAndRhs>::bitand(self, rhs);
            }
        }
        const impl core::ops::BitAndAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self & rhs;
            }
        }
        const impl BitOrRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs | rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
        }
        const impl core::ops::BitOr<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as BitOrRhs>::bitor(self, rhs);
            }
        }
        const impl core::ops::BitOrAssign<MyPlain> for MyPlain {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self | rhs;
            }
        }
        const impl<T> BitOrRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs | rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
        }
        const impl core::ops::BitOr<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitor(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as BitOrRhs>::bitor(self, rhs);
            }
        }
        const impl core::ops::BitOrAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self | rhs;
            }
        }
        const impl BitXorRhs for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                lhs: MyPlain,
                rhs: MyPlain,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = MyPlain::raw(rhs);
                let value = lhs ^ rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
        }
        const impl core::ops::BitXor<MyPlain> for MyPlain {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: MyPlain,
            ) -> Self::Output {
                return <MyPlain as BitXorRhs>::bitxor(self, rhs);
            }
        }
        const impl core::ops::BitXorAssign<MyPlain> for MyPlain {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: MyPlain,
            ) {
                *self = *self ^ rhs;
            }
        }
        const impl<T> BitXorRhs for T
        where
            T: Bit + [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                lhs: MyPlain,
                rhs: T,
            ) -> Self::Output {
                let lhs = MyPlain::raw(lhs);
                let rhs = Seal::conv_my_plain(rhs);
                let value = lhs ^ rhs;
                let value = MyPlain::_or_panic(value);
                return value;
            }
        }
        const impl core::ops::BitXor<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            type Output = MyPlain;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: i64,
            ) -> Self::Output {
                return <i64 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        const impl core::ops::BitXorAssign<i64> for MyPlain
        where
            i64: [const] Seal + [const] core::marker::Destruct,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: i64,
            ) {
                *self = *self ^ rhs;
            }
        }
        const impl core::ops::Shl<u32> for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::ShlAssign<u32> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        const impl core::ops::Shr<u32> for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::ShrAssign<u32> for MyPlain {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        const impl core::ops::Neg for MyPlain {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_or_panic(value);
            }
        }
        const impl core::ops::Not for MyPlain {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for MyPlain {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        const impl PartialEq<i64> for MyPlain {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &i64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <i64 as Seal>::conv_my_plain(*rhs);
                return lhs == rhs;
            }
        }
        const impl PartialOrd<i64> for MyPlain {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &i64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <i64 as Seal>::conv_my_plain(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &i64,
            ) -> bool {
                return Self::raw(*self) < <i64 as Seal>::conv_my_plain(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &i64,
            ) -> bool {
                return Self::raw(*self) <= <i64 as Seal>::conv_my_plain(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &i64,
            ) -> bool {
                return Self::raw(*self) > <i64 as Seal>::conv_my_plain(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &i64,
            ) -> bool {
                return Self::raw(*self) >= <i64 as Seal>::conv_my_plain(*rhs);
            }
        }
        const impl PartialOrd for MyPlain {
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
        impl typekin::proof::Published for MyPlain {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for MyPlain {}
    };
}
#[allow(unused_imports)]
pub use my_plain::MyPlain;

fn main() {
    println!("{:?}", MyPlain::make(123));
}
