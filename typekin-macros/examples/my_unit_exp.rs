use std::collections::BTreeSet;

#[doc(hidden)]
mod __unit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = " Every range rejects NaN, so `Unit` is totally ordered: `Eq`, `Ord`, and"]
    #[doc = " `Hash` are generated. Queries the domain decides, such as `is_nan` and"]
    #[doc = " `is_finite`, return constants."]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `0.0..=1.0`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    pub struct Unit(f64);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_unit_ac7349ebbed4d348 {
        (const $value: expr) => {
            const {
                match Unit::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_ac7349ebbed4d348();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Unit: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_AC7349EBBED4D348: Unit =
                match Unit::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_ac7349ebbed4d348();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Unit: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_AC7349EBBED4D348
        }};
    }
    #[doc = " Builds a [`Unit`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `unit!(value)` uses a `const` item, checked by `cargo check`; `unit!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_unit_ac7349ebbed4d348 as unit;
    impl Unit {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_ac7349ebbed4d348(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Unit>() == size_of::<f64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Unit>() == align_of::<f64>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_unit(self) -> f64;
        }
        trait __Make: __Seal {
            fn make(self) -> Unit;

            fn try_make(self) -> Result<Unit, f64>;
        }
        trait __Math: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Unit {
            #[inline(always)]
            fn conv_unit(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl __Make for Unit {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Unit {
                let __raw = <Self as __Seal>::conv_unit(self);
                return Unit::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Unit, f64> {
                let __raw = <Self as __Seal>::conv_unit(self);
                return Unit::_try_make(__raw);
            }
        }
        impl __Seal for f64 {
            #[inline(always)]
            fn conv_unit(self) -> f64 {
                return self as f64;
            }
        }
        impl __Math for f64 {}
        impl __Rel for f64 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                __lhs: Unit,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Unit,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Unit,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Unit,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Unit,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Unit,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                __lhs: Unit,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Unit,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                __lhs: Unit,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                __lhs: Unit,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Unit {
            pub const RADIX: u32 = f64::RADIX;
            pub const MANTISSA_DIGITS: u32 = f64::MANTISSA_DIGITS;
            pub const DIGITS: u32 = f64::DIGITS;
            pub const MIN_EXP: i32 = f64::MIN_EXP;
            pub const MAX_EXP: i32 = f64::MAX_EXP;
            pub const MIN_10_EXP: i32 = f64::MIN_10_EXP;
            pub const MAX_10_EXP: i32 = f64::MAX_10_EXP;
        }
        impl Unit {
            #[doc = " Always `false`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn is_infinite(self) -> bool {
                return false;
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_normal(self) -> bool {
                return Self::raw(self).is_normal();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_subnormal(self) -> bool {
                return Self::raw(self).is_subnormal();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_sign_positive(self) -> bool {
                return Self::raw(self).is_sign_positive();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_sign_negative(self) -> bool {
                return Self::raw(self).is_sign_negative();
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs(self) -> Self {
                let __it = Self::raw(self).abs();
                return Self(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn signum(self) -> Self {
                let __it = Self::raw(self).signum();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn copysign(
                self,
                __sign: Self,
            ) -> Self {
                let __it = Self::raw(self).copysign(Self::raw(__sign));
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_copysign(
                self,
                __sign: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).copysign(Self::raw(__sign))) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn recip(self) -> Self {
                let __it = Self::raw(self).recip();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_recip(self) -> Option<Self> {
                return match Some(Self::raw(self).recip()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_degrees(self) -> Self {
                let __it = Self::raw(self).to_degrees();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_degrees(self) -> Option<Self> {
                return match Some(Self::raw(self).to_degrees()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_radians(self) -> Self {
                let __it = Self::raw(self).to_radians();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_radians(self) -> Option<Self> {
                return match Some(Self::raw(self).to_radians()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_up(self) -> Self {
                let __it = Self::raw(self).next_up();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_up(self) -> Option<Self> {
                return match Some(Self::raw(self).next_up()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_down(self) -> Self {
                let __it = Self::raw(self).next_down();
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_down(self) -> Option<Self> {
                return match Some(Self::raw(self).next_down()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                __that: Self,
            ) -> Self {
                let __it = Self::raw(self).midpoint(Self::raw(__that));
                return Self::_result_or_panic(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                __that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(__that))) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn classify(self) -> core::num::FpCategory {
                return Self::raw(self).classify();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_bits(self) -> u64 {
                return Self::raw(self).to_bits();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_bits(__bits: u64) -> Self {
                return Self::_result_or_panic(f64::from_bits(__bits));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<f64>()]
            ) -> Self {
                return Self::_result_or_panic(f64::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<f64>()]
            ) -> Self {
                return Self::_result_or_panic(f64::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<f64>()]
            ) -> Self {
                return Self::_result_or_panic(f64::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn total_cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return Self::raw(*self).total_cmp(&Self::raw(*__that));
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
            pub fn checked_neg(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match Some(-__lhs) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl Unit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Unit
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Unit, f64>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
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
            ) -> Result<Self, f64>
            where
                __F: FnOnce(f64) -> f64,
            {
                let __value = __function(Self::raw(self));
                return if __value >= 0.0 && __value <= 1.0 {
                    Ok(Self(__value))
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
                __F: FnOnce(f64) -> f64,
            {
                let __value = __function(Self::raw(self));
                return if __value >= 0.0 && __value <= 1.0 {
                    Self(__value)
                }
                else {
                    core::panic!("Unit: map result not in 0.0..=1.0")
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                return if __t as f64 == __r && __r < 18446744073709551616.0 {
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
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                return if __t as f64 == __r && __r < 9223372036854775808.0 {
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
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let __r = Self::raw(self);
                let __t = __r as u64;
                return if __t as f64 == __r && __r < 18446744073709551616.0 {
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
                return if __t as f64 == __r
                    && __r < 340282366920938463463374607431768211456.0
                {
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
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                return if __t as f64 == __r { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let __r = Self::raw(self);
                let __t = __r as i64;
                return if __t as f64 == __r && __r < 9223372036854775808.0 {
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
                return if __t as f64 == __r
                    && __r < 170141183460469231731687303715884105728.0
                {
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
                return if __t as f64 == __r || __r.is_nan() {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "0.0..=1.0";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(0.0);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(1.0);
            #[doc = " `__raw` clamped into the domain `0.0..=1.0`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation for a number: the domain is one interval (decided by typekin at expansion)."]
            #[doc = ""]
            #[doc = " # Panics"]
            #[doc = ""]
            #[doc = " On NaN, which has no nearest valid value, as `of` does."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: f64) -> Self {
                let __raw = if __raw < 0.0 {
                    0.0
                }
                else if __raw > 1.0 {
                    1.0
                }
                else {
                    __raw
                };
                if __raw.is_nan() {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                if cfg!(debug_assertions) && !(__raw >= 0.0 && __raw <= 1.0) {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                return Self(__raw);
            }
            #[inline(always)]
            pub const fn try_make(__it: f64) -> Result<Self, f64> {
                return if __it >= 0.0 && __it <= 1.0 {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: f64) -> Self {
                return if __it >= 0.0 && __it <= 1.0 {
                    Self(__it)
                }
                else {
                    core::panic!("Unit: value not in 0.0..=1.0")
                };
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: f64) -> Result<Self, f64> {
                return if __it >= 0.0 && __it <= 1.0 {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: f64) -> Self {
                return if __value >= 0.0 && __value <= 1.0 {
                    Self(__value)
                }
                else {
                    core::panic!("Unit: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: f64) -> Option<Self> {
                return if __value >= 0.0 && __value <= 1.0 {
                    Some(Self(__value))
                }
                else {
                    None
                };
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Unit {}
        impl AsRef<f64> for Unit {
            #[inline(always)]
            fn as_ref(&self) -> &f64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Unit {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <f64 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if __value >= 0.0 && __value <= 1.0 {
                    Ok(Self(__value))
                }
                else {
                    Err(())
                };
            }
        }
        impl Into<f64> for Unit {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<usize> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        impl TryInto<isize> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<u32> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        impl TryInto<u64> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        impl TryInto<u128> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return Self::try_into_u128(self);
            }
        }
        impl TryInto<i8> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<i64> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i64, Self::Error> {
                return Self::try_into_i64(self);
            }
        }
        impl TryInto<i128> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i128, Self::Error> {
                return Self::try_into_i128(self);
            }
        }
        impl TryInto<f32> for Unit {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("Unit").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Unit {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &(self.0 + 0.0).to_bits(),
                    __state,
                );
            }
        }
        impl Eq for Unit {}
        impl Ord for Unit {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__that);
                return if __lhs < __rhs {
                    core::cmp::Ordering::Less
                }
                else if __lhs > __rhs {
                    core::cmp::Ordering::Greater
                }
                else {
                    core::cmp::Ordering::Equal
                };
            }
        }
        impl __AddRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                let __value = __lhs + __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_add(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                return match Some(__lhs + __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Unit,
            ) -> Self::Output {
                return <Unit as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Unit,
            ) {
                *self = <Unit as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Unit,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                let __value = __lhs + __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_add(
                __lhs: Unit,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                return match Some(__lhs + __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __AddRhs>::add(*self, __rhs);
            }
        }
        impl __SubRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                let __value = __lhs - __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_sub(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                return match Some(__lhs - __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Unit,
            ) -> Self::Output {
                return <Unit as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Unit,
            ) {
                *self = <Unit as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Unit,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                let __value = __lhs - __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_sub(
                __lhs: Unit,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                return match Some(__lhs - __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl __MulRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                let __value = __lhs * __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_mul(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                return match Some(__lhs * __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Unit,
            ) -> Self::Output {
                return <Unit as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Unit,
            ) {
                *self = <Unit as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Unit,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                let __value = __lhs * __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_mul(
                __lhs: Unit,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                return match Some(__lhs * __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl __DivRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                let __value = __lhs / __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_div(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                return match Some(__lhs / __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Unit,
            ) -> Self::Output {
                return <Unit as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Unit,
            ) {
                *self = <Unit as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Unit,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                let __value = __lhs / __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_div(
                __lhs: Unit,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                return match Some(__lhs / __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __DivRhs>::div(*self, __rhs);
            }
        }
        impl __RemRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                let __value = __lhs % __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_rem(
                __lhs: Unit,
                __rhs: Unit,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = Unit::raw(__rhs);
                return match Some(__lhs % __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Unit> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Unit,
            ) -> Self::Output {
                return <Unit as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Unit,
            ) {
                *self = <Unit as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                __lhs: Unit,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                let __value = __lhs % __rhs;
                let __value = Unit::_or_panic(__value);
                return __value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_rem(
                __lhs: Unit,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Unit::raw(__lhs);
                let __rhs = __Seal::conv_unit(__rhs);
                return match Some(__lhs % __rhs) {
                    Some(__value) => Unit::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<f64> for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <f64 as __RemRhs>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <f64 as __RemRhs>::rem(*self, __rhs);
            }
        }
        impl core::ops::Neg for Unit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = -__lhs;
                return Self::_or_panic(__value);
            }
        }
        impl core::fmt::Display for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Display::fmt(&__raw, __f);
            }
        }
        impl PartialEq<f64> for Unit
        where
            f64: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &f64,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <f64 as __Seal>::conv_unit(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<f64> for Unit
        where
            f64: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <f64 as __Seal>::conv_unit(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self) < <f64 as __Seal>::conv_unit(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self) <= <f64 as __Seal>::conv_unit(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self) > <f64 as __Seal>::conv_unit(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self) >= <f64 as __Seal>::conv_unit(*__rhs);
            }
        }
        impl PartialOrd for Unit {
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
        impl core::fmt::LowerExp for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperExp for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&__raw, __f);
            }
        }
        impl core::iter::Sum for Unit {
            #[inline(always)]
            fn sum<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded + __it),
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Unit> for Unit {
            #[inline(always)]
            fn sum<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(*__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded + __it),
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl core::iter::Product for Unit {
            #[inline(always)]
            fn product<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded * __it),
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Unit> for Unit {
            #[inline(always)]
            fn product<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(*__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded * __it),
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __unit::Unit;
#[allow(unused_imports)]
pub use __unit::unit;

fn main() {
    assert!(Unit::try_make(f64::NAN).is_err());
    assert!(Unit::try_make(1.5).is_err());

    let half = Unit::try_make(0.5).unwrap();
    let quarter = Unit::try_make(0.25).unwrap();
    assert_eq!(half.max(quarter), half);
    assert!(half.is_finite());

    let set = [
        half,
        quarter,
        half,
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    assert_eq!(set.len(), 2);

    // `-0.0 == 0.0`, and both hash alike.
    assert_eq!(Unit::try_make(-0.0).unwrap(), Unit::try_make(0.0).unwrap());

    // The domain as constants: its smallest and largest valid values.
    assert_eq!(Unit::MIN.raw(), 0.0);
    assert_eq!(Unit::MAX.raw(), 1.0);
    assert_eq!(Unit::DOMAIN, "0.0..=1.0");

    println!("{half:.2} {quarter}");
}
