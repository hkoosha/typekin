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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_ac7349ebbed4d348();
                        value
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
            const VALUE: Unit = match Unit::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_ac7349ebbed4d348();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Unit: literal not in 0.0..=1.0: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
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
        trait Seal {
            fn conv_unit(self) -> f64;
        }
        trait Make: Seal {
            fn make(self) -> Unit;

            fn try_make(self) -> Result<Unit, f64>;
        }
        trait Math: Seal {}
        trait Rel: Seal {}
        impl Seal for Unit {
            #[inline(always)]
            fn conv_unit(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl Make for Unit {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Unit {
                let raw = <Self as Seal>::conv_unit(self);
                return Unit::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Unit, f64> {
                let raw = <Self as Seal>::conv_unit(self);
                return Unit::_try_make(raw);
            }
        }
        impl Seal for f64 {
            #[inline(always)]
            fn conv_unit(self) -> f64 {
                return self as f64;
            }
        }
        impl Math for f64 {}
        impl Rel for f64 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Unit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Unit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Unit,
                rhs: Self,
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
                let it = Self::raw(self).abs();
                return Self(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn signum(self) -> Self {
                let it = Self::raw(self).signum();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn copysign(
                self,
                sign: Self,
            ) -> Self {
                let it = Self::raw(self).copysign(Self::raw(sign));
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_copysign(
                self,
                sign: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).copysign(Self::raw(sign))) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn recip(self) -> Self {
                let it = Self::raw(self).recip();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_recip(self) -> Option<Self> {
                return match Some(Self::raw(self).recip()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_degrees(self) -> Self {
                let it = Self::raw(self).to_degrees();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_degrees(self) -> Option<Self> {
                return match Some(Self::raw(self).to_degrees()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn to_radians(self) -> Self {
                let it = Self::raw(self).to_radians();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_to_radians(self) -> Option<Self> {
                return match Some(Self::raw(self).to_radians()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_up(self) -> Self {
                let it = Self::raw(self).next_up();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_up(self) -> Option<Self> {
                return match Some(Self::raw(self).next_up()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next_down(self) -> Self {
                let it = Self::raw(self).next_down();
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next_down(self) -> Option<Self> {
                return match Some(Self::raw(self).next_down()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                that: Self,
            ) -> Self {
                let it = Self::raw(self).midpoint(Self::raw(that));
                return Self::_result_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_midpoint(
                self,
                that: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(that))) {
                    Some(value) => Self::_make(value),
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
            pub const fn from_bits(bits: u64) -> Self {
                return Self::_result_or_panic(f64::from_bits(bits));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_ne_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return Self::_result_or_panic(f64::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return Self::_result_or_panic(f64::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<f64>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<f64>()]) -> Self {
                return Self::_result_or_panic(f64::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn total_cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return Self::raw(*self).total_cmp(&Self::raw(*that));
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
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(-lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Unit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Unit
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Unit, f64>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, f64>
            where
                F: FnOnce(f64) -> f64,
            {
                let value = function(Self::raw(self));
                return if value >= 0.0 && value <= 1.0 {
                    Ok(Self(value))
                }
                else {
                    Err(value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(f64) -> f64,
            {
                let value = function(Self::raw(self));
                return if value >= 0.0 && value <= 1.0 {
                    Self(value)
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
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as f64 == r && r < 18446744073709551616.0 {
                    Ok(t)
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
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as f64 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as f64 == r && r < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                return if t as f64 == r
                    && r < 340282366920938463463374607431768211456.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as f64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as f64 == r && r < 9223372036854775808.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                let r = Self::raw(self);
                let t = r as i128;
                return if t as f64 == r
                    && r < 170141183460469231731687303715884105728.0
                {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as f64 == r || r.is_nan() {
                    Ok(t)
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
            #[doc = " `raw` clamped into the domain `0.0..=1.0`: `raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation for a number: the domain is one interval (decided by typekin at expansion)."]
            #[doc = ""]
            #[doc = " # Panics"]
            #[doc = ""]
            #[doc = " On NaN, which has no nearest valid value, as `of` does."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: f64) -> Self {
                let raw = if raw < 0.0 {
                    0.0
                }
                else if raw > 1.0 {
                    1.0
                }
                else {
                    raw
                };
                if raw.is_nan() {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                if cfg!(debug_assertions) && !(raw >= 0.0 && raw <= 1.0) {
                    core::panic!("Unit: value not in 0.0..=1.0")
                }
                return Self(raw);
            }
            #[inline(always)]
            pub const fn try_make(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: f64) -> Self {
                return if it >= 0.0 && it <= 1.0 {
                    Self(it)
                }
                else {
                    core::panic!("Unit: value not in 0.0..=1.0")
                };
            }
            #[inline(always)]
            pub(self) fn _try_make(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: f64) -> Self {
                return if value >= 0.0 && value <= 1.0 {
                    Self(value)
                }
                else {
                    core::panic!("Unit: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: f64) -> Option<Self> {
                return if value >= 0.0 && value <= 1.0 {
                    Some(Self(value))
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <f64 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value >= 0.0 && value <= 1.0 {
                    Ok(Self(value))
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Unit").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Unit {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &(self.0 + 0.0).to_bits(),
                    state,
                );
            }
        }
        impl Eq for Unit {}
        impl Ord for Unit {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(*self);
                let rhs = Self::raw(*that);
                return if lhs < rhs {
                    core::cmp::Ordering::Less
                }
                else if lhs > rhs {
                    core::cmp::Ordering::Greater
                }
                else {
                    core::cmp::Ordering::Equal
                };
            }
        }
        impl AddRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs + rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_add(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs + rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = <Unit as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs + rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_add(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs + rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: f64,
            ) -> Self::Output {
                return <f64 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as AddRhs>::add(*self, rhs);
            }
        }
        impl SubRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs - rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_sub(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs - rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = <Unit as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs - rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_sub(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs - rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: f64,
            ) -> Self::Output {
                return <f64 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as SubRhs>::sub(*self, rhs);
            }
        }
        impl MulRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs * rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_mul(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs * rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = <Unit as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs * rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_mul(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs * rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: f64,
            ) -> Self::Output {
                return <f64 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as MulRhs>::mul(*self, rhs);
            }
        }
        impl DivRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs / rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_div(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs / rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = <Unit as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs / rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_div(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs / rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: f64,
            ) -> Self::Output {
                return <f64 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as DivRhs>::div(*self, rhs);
            }
        }
        impl RemRhs for Unit {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Unit,
                rhs: Unit,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                let value = lhs % rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_rem(
                lhs: Unit,
                rhs: Unit,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Unit::raw(rhs);
                return match Some(lhs % rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: Unit,
            ) -> Self::Output {
                return <Unit as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Unit,
            ) {
                *self = <Unit as RemRhs>::rem(*self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Unit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Unit,
                rhs: T,
            ) -> Self::Output {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                let value = lhs % rhs;
                let value = Unit::_or_panic(value);
                return value;
            }
            type Value = Unit;
            #[inline(always)]
            fn checked_rem(
                lhs: Unit,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Unit::raw(lhs);
                let rhs = Seal::conv_unit(rhs);
                return match Some(lhs % rhs) {
                    Some(value) => Unit::_make(value),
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
                rhs: f64,
            ) -> Self::Output {
                return <f64 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<f64> for Unit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as RemRhs>::rem(*self, rhs);
            }
        }
        impl core::ops::Neg for Unit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Display for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Display::fmt(&raw, f);
            }
        }
        impl PartialEq<f64> for Unit
        where
            f64: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <f64 as Seal>::conv_unit(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<f64> for Unit
        where
            f64: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <f64 as Seal>::conv_unit(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) < <f64 as Seal>::conv_unit(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) <= <f64 as Seal>::conv_unit(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) > <f64 as Seal>::conv_unit(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) >= <f64 as Seal>::conv_unit(*rhs);
            }
        }
        impl PartialOrd for Unit {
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
        impl PartialEq<Unit> for f64 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Unit,
            ) -> bool {
                return *self == Unit::raw(*rhs);
            }
        }
        impl PartialOrd<Unit> for f64 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Unit,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Unit::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Unit,
            ) -> bool {
                return *self < Unit::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Unit,
            ) -> bool {
                return *self <= Unit::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Unit,
            ) -> bool {
                return *self > Unit::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Unit,
            ) -> bool {
                return *self >= Unit::raw(*rhs);
            }
        }
        impl core::fmt::LowerExp for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Unit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl core::iter::Sum for Unit {
            #[inline(always)]
            #[track_caller]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = iter.map(|it| Self::raw(it)).sum::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = iter.map(|it| Self::raw(*it)).sum::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl core::iter::Product for Unit {
            #[inline(always)]
            #[track_caller]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = iter.map(|it| Self::raw(it)).product::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Unit> for Unit {
            #[inline(always)]
            #[track_caller]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = iter.map(|it| Self::raw(*it)).product::<f64>();
                return Self::_result_or_panic(raw);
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
