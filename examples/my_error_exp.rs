//! `error = Name`: generated error types instead of the raw value and `()`,
//! each with a fixed message that names the type and its validation.

fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|it| it.is_ascii_lowercase() || it == b'-');
}

#[doc(hidden)]
mod __interval_ms {
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq)]
    pub struct IntervalMs(core::num::NonZeroU32);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`IntervalMs`] could not be built."]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum IntervalMsError {
        #[doc = r" Validation rejected the raw value."]
        Invalid(u32),
    }
    impl IntervalMsError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "IntervalMs: value not in 200..=60000",
            };
        }
    }
    impl core::fmt::Display for IntervalMsError {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str("IntervalMs: value ")?;
                    write!(formatter, "{}", value)?;
                    formatter.write_str(" not in 200..=60000")
                }
            };
        }
    }
    impl core::error::Error for IntervalMsError {}
    #[doc = " Why text did not parse as a [`IntervalMs`]."]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct IntervalMsParseError;

    impl IntervalMsParseError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "IntervalMs: text not a u32 or value not in 200..=60000";
        }
    }
    impl core::fmt::Display for IntervalMsParseError {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str(
                "IntervalMs: text not a u32 or value not in 200..=60000",
            );
        }
    }
    impl core::error::Error for IntervalMsParseError {}
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_interval_ms_5a1be919d44d7dc1 {
        (const $value: expr) => {
            const {
                match IntervalMs::try_make($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_5a1be919d44d7dc1();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "IntervalMs: `",
                            ::core::stringify!($value),
                            "` not in 200..=60000"
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: IntervalMs = match IntervalMs::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_5a1be919d44d7dc1();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "IntervalMs: `",
                        ::core::stringify!($value),
                        "` not in 200..=60000"
                    ),
                ),
            };
            VALUE
        }};
    }
    #[doc = " Builds a [`IntervalMs`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `interval_ms!(value)` uses a `const` item, checked by `cargo check`; `interval_ms!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_interval_ms_5a1be919d44d7dc1 as interval_ms;
    impl IntervalMs {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_5a1be919d44d7dc1(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<IntervalMs>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<IntervalMs>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_interval_ms(self) -> u32;
        }
        trait Make: Seal {
            fn make(self) -> IntervalMs;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for IntervalMs {
            #[inline(always)]
            fn conv_interval_ms(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl Make for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> IntervalMs {
                let raw = <Self as Seal>::conv_interval_ms(self);
                return IntervalMs::_or_panic(raw);
            }
        }
        impl Seal for u32 {
            #[inline(always)]
            fn conv_interval_ms(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Math for u32 {}
        impl Rel for u32 {}
        impl IntervalMs {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl IntervalMs {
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
            #[track_caller]
            pub const fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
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
            pub const fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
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
            pub const fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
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
            pub const fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u32>()]) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_add(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_add(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_sub(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_sub(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_neg(self) -> Option<Self> {
                return match Self::raw(self).checked_neg() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_mul(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_mul(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub const fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_shr(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub const fn wrapping_neg(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).wrapping_neg());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub const fn overflowing_neg(self) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_neg();
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
            pub const fn overflowing_shl(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shl(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn overflowing_shr(
                self,
                rhs: u32,
            ) -> (Self, bool) {
                let (value, overflowed) = Self::raw(self).overflowing_shr(rhs);
                return (Self::_result_or_panic(value), overflowed);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
        }
        impl IntervalMs {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> IntervalMs
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0.get();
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
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, IntervalMsError>
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value >= 200 && value <= 60000 {
                    Ok(Self(match core::num::NonZeroU32::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                    }))
                }
                else {
                    Err(IntervalMsError::Invalid(value))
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
                F: FnOnce(u32) -> u32,
            {
                return match self.try_map(function) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "IntervalMs: map result not in 200..=60000"
                        )
                    }
                };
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _add(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs + rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _sub(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs - rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _mul(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs * rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _div(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs / rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _rem(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs % rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _bitand(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs & rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _bitor(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs | rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _bitxor(
                &self,
                rhs: u32,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs ^ rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _shl(
                &self,
                rhs: usize,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs << rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _shr(
                &self,
                rhs: usize,
            ) -> Self {
                let lhs = Self::raw(*self);
                let it = lhs >> rhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _not(&self) -> Self {
                let lhs = Self::raw(*self);
                let it = !lhs;
                return Self::_or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) const fn _eq(
                self,
                rhs: u32,
            ) -> bool {
                let lhs = Self::raw(self);
                return lhs == rhs;
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) fn _cmp(
                self,
                rhs: u32,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(self);
                return PartialOrd::partial_cmp(&lhs, &rhs).unwrap();
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u32) -> Result<Self, IntervalMsError> {
                return if it >= 200 && it <= 60000 {
                    Ok(Self(match core::num::NonZeroU32::new(it) {
                        Some(value) => value,
                        None => {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                    }))
                }
                else {
                    Err(IntervalMsError::Invalid(it))
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u32) -> Self {
                return if it >= 200 && it <= 60000 {
                    Self(match core::num::NonZeroU32::new(it) {
                        Some(value) => value,
                        None => {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                    })
                }
                else {
                    core::panic!("IntervalMs: value not in 200..=60000")
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(it: u32) -> Self {
                debug_assert!(
                    ((it >= (200)) && (it <= (60000))),
                    "typekin closure proof violated",
                );
                return Self(match core::num::NonZeroU32::new(it) {
                    Some(value) => value,
                    None => {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                });
            }
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_RAW: (bool, u32) = (false, u32::BITS);
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 200u128, false, 60000u128)]));
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_WHY: &'static str = "";
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_TABLE: Option<[bool; 256]> = None;
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_within_v1_raw(self) -> u32 {
                return self.0.get();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u32) -> Self {
                return if value >= 200 && value <= 60000 {
                    Self(match core::num::NonZeroU32::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                    })
                }
                else {
                    core::panic!(
                        "IntervalMs: operation result not in 200..=60000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return if value >= 200 && value <= 60000 {
                    Some(Self(match core::num::NonZeroU32::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u32) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl IntervalMs {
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
        impl core::str::FromStr for IntervalMs {
            type Err = IntervalMsParseError;
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(IntervalMsParseError);
                    }
                };
                return if value >= 200 && value <= 60000 {
                    Ok(Self(match core::num::NonZeroU32::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                    }))
                }
                else {
                    Err(IntervalMsParseError)
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for IntervalMs {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for IntervalMs {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u32> for IntervalMs {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for IntervalMs {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for IntervalMs {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i64> for IntervalMs {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for IntervalMs {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f64> for IntervalMs {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<i8> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<f32> for IntervalMs {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for IntervalMs {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("IntervalMs")
                    .field(&self.0.get())
                    .finish();
            }
        }
        impl core::hash::Hash for IntervalMs {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0.get(), state);
            }
        }
        impl Eq for IntervalMs {}
        impl Ord for IntervalMs {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl core::ops::Add for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._add(rhs.0.get());
            }
        }
        impl core::ops::AddAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._add(rhs.0.get());
            }
        }
        impl<T> core::ops::Add<T> for IntervalMs
        where
            T: Math + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._add(it);
            }
        }
        impl<T> core::ops::AddAssign<T> for IntervalMs
        where
            T: Math + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._add(it);
            }
        }
        impl core::ops::Sub for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._sub(rhs.0.get());
            }
        }
        impl core::ops::SubAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._sub(rhs.0.get());
            }
        }
        impl<T> core::ops::Sub<T> for IntervalMs
        where
            T: Math + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._sub(it);
            }
        }
        impl<T> core::ops::SubAssign<T> for IntervalMs
        where
            T: Math + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._sub(it);
            }
        }
        impl core::ops::Mul for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._mul(rhs.0.get());
            }
        }
        impl core::ops::MulAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._mul(rhs.0.get());
            }
        }
        impl<T> core::ops::Mul<T> for IntervalMs
        where
            T: Math + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._mul(it);
            }
        }
        impl<T> core::ops::MulAssign<T> for IntervalMs
        where
            T: Math + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._mul(it);
            }
        }
        impl core::ops::Div for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._div(rhs.0.get());
            }
        }
        impl core::ops::DivAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._div(rhs.0.get());
            }
        }
        impl<T> core::ops::Div<T> for IntervalMs
        where
            T: Math + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._div(it);
            }
        }
        impl<T> core::ops::DivAssign<T> for IntervalMs
        where
            T: Math + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._div(it);
            }
        }
        impl core::ops::Rem for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._rem(rhs.0.get());
            }
        }
        impl core::ops::RemAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._rem(rhs.0.get());
            }
        }
        impl<T> core::ops::Rem<T> for IntervalMs
        where
            T: Math + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._rem(it);
            }
        }
        impl<T> core::ops::RemAssign<T> for IntervalMs
        where
            T: Math + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._rem(it);
            }
        }
        impl core::ops::BitAnd for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitand(rhs.0.get());
            }
        }
        impl core::ops::BitAndAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._bitand(rhs.0.get());
            }
        }
        impl<T> core::ops::BitAnd<T> for IntervalMs
        where
            T: Bit + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._bitand(it);
            }
        }
        impl<T> core::ops::BitAndAssign<T> for IntervalMs
        where
            T: Bit + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._bitand(it);
            }
        }
        impl core::ops::BitOr for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitor(rhs.0.get());
            }
        }
        impl core::ops::BitOrAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._bitor(rhs.0.get());
            }
        }
        impl<T> core::ops::BitOr<T> for IntervalMs
        where
            T: Bit + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._bitor(it);
            }
        }
        impl<T> core::ops::BitOrAssign<T> for IntervalMs
        where
            T: Bit + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._bitor(it);
            }
        }
        impl core::ops::BitXor for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitxor(rhs.0.get());
            }
        }
        impl core::ops::BitXorAssign for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Self,
            ) {
                *self = self._bitxor(rhs.0.get());
            }
        }
        impl<T> core::ops::BitXor<T> for IntervalMs
        where
            T: Bit + Seal,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_interval_ms(rhs);
                return self._bitxor(it);
            }
        }
        impl<T> core::ops::BitXorAssign<T> for IntervalMs
        where
            T: Bit + Seal,
        {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: T,
            ) {
                let it = Seal::conv_interval_ms(rhs);
                *self = self._bitxor(it);
            }
        }
        impl core::ops::Shl<usize> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shl(rhs);
            }
        }
        impl core::ops::ShlAssign<usize> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                that: usize,
            ) {
                *self = self._shl(that);
            }
        }
        impl core::ops::Shr<usize> for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shr(rhs);
            }
        }
        impl core::ops::ShrAssign<usize> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                that: usize,
            ) {
                *self = self._shr(that);
            }
        }
        impl core::ops::Not for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return self._not();
            }
        }
        impl core::fmt::Binary for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<T> PartialEq<T> for IntervalMs
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &T,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_interval_ms(*rhs);
                return lhs == rhs;
            }
        }
        impl<T> PartialOrd<T> for IntervalMs
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &T,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_interval_ms(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) < Seal::conv_interval_ms(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) <= Seal::conv_interval_ms(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) > Seal::conv_interval_ms(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) >= Seal::conv_interval_ms(*rhs);
            }
        }
        impl PartialOrd for IntervalMs {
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
        impl PartialEq<IntervalMs> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &IntervalMs,
            ) -> bool {
                return *self == IntervalMs::raw(*rhs);
            }
        }
        impl PartialOrd<IntervalMs> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &IntervalMs,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = IntervalMs::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &IntervalMs,
            ) -> bool {
                return *self < IntervalMs::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &IntervalMs,
            ) -> bool {
                return *self <= IntervalMs::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &IntervalMs,
            ) -> bool {
                return *self > IntervalMs::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &IntervalMs,
            ) -> bool {
                return *self >= IntervalMs::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __interval_ms::IntervalMs;
#[allow(unused_imports)]
pub use __interval_ms::IntervalMsError;
#[allow(unused_imports)]
pub use __interval_ms::IntervalMsParseError;
#[allow(unused_imports)]
pub use __interval_ms::interval_ms;

#[doc(hidden)]
mod __gauge {
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq)]
    pub struct Gauge(u32);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`Gauge`] could not be built."]
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum GaugeError {
        #[doc = r" Validation rejected the raw value."]
        Invalid(u32),
        #[doc = r" The operation has no result: overflow or division by"]
        #[doc = r" zero."]
        Arithmetic,
    }
    impl GaugeError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "Gauge: value not in ..=1000",
                Self::Arithmetic => {
                    "Gauge: operation has no result (overflow or division by zero)"
                }
            };
        }
    }
    impl core::fmt::Display for GaugeError {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str("Gauge: value ")? ;
                    write!(formatter, "{}", value)? ;
                    formatter.write_str(" not in ..=1000")
                }
                Self::Arithmetic => formatter.write_str("Gauge: operation has no result (overflow or division by zero)"),
            };
        }
    }
    impl core::error::Error for GaugeError {}
    #[doc = " Why text did not parse as a [`Gauge`]."]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct GaugeParseError;

    impl GaugeParseError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub fn message(&self) -> &'static str {
            return "Gauge: text not a u32 or value not in ..=1000";
        }
    }
    impl core::fmt::Display for GaugeParseError {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter
                .write_str("Gauge: text not a u32 or value not in ..=1000");
        }
    }
    impl core::error::Error for GaugeParseError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Gauge>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Gauge>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_gauge(self) -> u32;
        }
        trait Make: Seal {
            fn try_make(self) -> Result<Gauge, GaugeError>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Gauge {
            #[inline(always)]
            fn conv_gauge(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl Make for Gauge {
            #[inline(always)]
            fn try_make(self) -> Result<Gauge, GaugeError> {
                let raw = <Self as Seal>::conv_gauge(self);
                return Gauge::_or_err(Some(raw));
            }
        }
        impl Seal for u32 {
            #[inline(always)]
            fn conv_gauge(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Math for u32 {}
        impl Rel for u32 {}
        impl Gauge {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl Gauge {
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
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
            pub fn is_power_of_two(self) -> bool {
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
            pub fn checked_add(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_add(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_sub(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_sub(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_neg(self) -> Option<Self> {
                return match Self::raw(self).checked_neg() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_mul(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_mul(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rem(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem(Self::raw(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_div_euclid(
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
            pub fn checked_rem_euclid(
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
            pub fn checked_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_shl(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_shr(rhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_pow(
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
            pub fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_multiple_of(
                self,
                rhs: Self,
            ) -> bool {
                return Self::raw(self).is_multiple_of(Self::raw(rhs));
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_next_multiple_of(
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
        }
        impl Gauge {
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Gauge, GaugeError>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, GaugeError>
            where
                F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(GaugeError::Invalid(value))
                };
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
            pub(self) fn _add(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_add(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _sub(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_sub(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _mul(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_mul(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _div(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_div(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _rem(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_rem(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _bitand(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = Some(lhs & rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _bitor(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = Some(lhs | rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _bitxor(
                &self,
                rhs: u32,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = Some(lhs ^ rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _shl(
                &self,
                rhs: usize,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shl(rhs as u32)
                };
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _shr(
                &self,
                rhs: usize,
            ) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shr(rhs as u32)
                };
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _not(&self) -> Result<Self, GaugeError> {
                let lhs = Self::raw(*self);
                let it = Some(!lhs);
                return Self::_or_err(it);
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) const fn _eq(
                self,
                rhs: u32,
            ) -> bool {
                let lhs = Self::raw(self);
                return lhs == rhs;
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) fn _cmp(
                self,
                rhs: u32,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(self);
                return PartialOrd::partial_cmp(&lhs, &rhs).unwrap();
            }
            #[inline(always)]
            pub fn try_make(it: u32) -> Result<Self, GaugeError> {
                return if it <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(GaugeError::Invalid(it))
                };
            }
            #[inline(always)]
            pub(self) fn _or_err(it: Option<u32>) -> Result<Self, GaugeError> {
                let Some(it) = it
                else {
                    return Err(GaugeError::Arithmetic);
                };
                return if it <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(GaugeError::Invalid(it))
                };
            }
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_RAW: (bool, u32) = (false, u32::BITS);
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 1000u128)]));
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_WHY: &'static str = "";
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_TABLE: Option<[bool; 256]> = None;
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_within_v1_raw(self) -> u32 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _make(value: u32) -> Option<Self> {
                return if value <= 1000 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Gauge {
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
        impl AsRef<u32> for Gauge {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Gauge {
            type Err = GaugeParseError;
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(GaugeParseError);
                    }
                };
                return if value <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(GaugeParseError)
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for Gauge {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for Gauge {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u32> for Gauge {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Gauge {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Gauge {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i64> for Gauge {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Gauge {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f64> for Gauge {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<i8> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return Self::try_into_i32(self);
            }
        }
        impl TryInto<f32> for Gauge {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return Self::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Gauge {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Gauge").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Gauge {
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
        impl Eq for Gauge {}
        impl Ord for Gauge {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl core::ops::Add for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._add(rhs.0);
            }
        }
        impl<T> core::ops::Add<T> for Gauge
        where
            T: Math + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._add(it);
            }
        }
        impl core::ops::Sub for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._sub(rhs.0);
            }
        }
        impl<T> core::ops::Sub<T> for Gauge
        where
            T: Math + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._sub(it);
            }
        }
        impl core::ops::Mul for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._mul(rhs.0);
            }
        }
        impl<T> core::ops::Mul<T> for Gauge
        where
            T: Math + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._mul(it);
            }
        }
        impl core::ops::Div for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._div(rhs.0);
            }
        }
        impl<T> core::ops::Div<T> for Gauge
        where
            T: Math + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._div(it);
            }
        }
        impl core::ops::Rem for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._rem(rhs.0);
            }
        }
        impl<T> core::ops::Rem<T> for Gauge
        where
            T: Math + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._rem(it);
            }
        }
        impl core::ops::BitAnd for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitand(rhs.0);
            }
        }
        impl<T> core::ops::BitAnd<T> for Gauge
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._bitand(it);
            }
        }
        impl core::ops::BitOr for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitor(rhs.0);
            }
        }
        impl<T> core::ops::BitOr<T> for Gauge
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._bitor(it);
            }
        }
        impl core::ops::BitXor for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitxor(rhs.0);
            }
        }
        impl<T> core::ops::BitXor<T> for Gauge
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_gauge(rhs);
                return self._bitxor(it);
            }
        }
        impl core::ops::Shl<usize> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shl(rhs);
            }
        }
        impl core::ops::Shr<usize> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shr(rhs);
            }
        }
        impl core::ops::Not for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self._not();
            }
        }
        impl core::fmt::Binary for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl<T> PartialEq<T> for Gauge
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &T,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_gauge(*rhs);
                return lhs == rhs;
            }
        }
        impl<T> PartialOrd<T> for Gauge
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &T,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_gauge(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) < Seal::conv_gauge(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) <= Seal::conv_gauge(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) > Seal::conv_gauge(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) >= Seal::conv_gauge(*rhs);
            }
        }
        impl PartialOrd for Gauge {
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
        impl PartialEq<Gauge> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Gauge,
            ) -> bool {
                return *self == Gauge::raw(*rhs);
            }
        }
        impl PartialOrd<Gauge> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Gauge,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Gauge::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Gauge,
            ) -> bool {
                return *self < Gauge::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Gauge,
            ) -> bool {
                return *self <= Gauge::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Gauge,
            ) -> bool {
                return *self > Gauge::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Gauge,
            ) -> bool {
                return *self >= Gauge::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __gauge::Gauge;
#[allow(unused_imports)]
pub use __gauge::GaugeError;
#[allow(unused_imports)]
pub use __gauge::GaugeParseError;

#[doc(hidden)]
mod __slug {
    #[repr(transparent)]
    #[derive(Clone)]
    pub struct Slug(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`Slug`] could not be built."]
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub struct SlugError;

    impl SlugError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub fn message(&self) -> &'static str {
            return "Slug: value rejected by is_slug";
        }
    }
    impl core::fmt::Display for SlugError {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str("Slug: value rejected by is_slug");
        }
    }
    impl core::error::Error for SlugError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl Slug {
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                is_slug(value)
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, SlugError> {
                return if Self::is_valid(value.as_str()) {
                    Ok(Self(value))
                }
                else {
                    Err(SlugError)
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, SlugError> {
                return Self::try_make(String::from(value));
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, SlugError>
            where
                F: FnOnce(&mut String),
            {
                let mut value = self.0;
                function(&mut value);
                return Self::try_make(value);
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> String {
                return self.0;
            }
        }
        impl Slug {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, SlugError> {
                return self.map(|value| value.push(character));
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, SlugError> {
                return self.map(|value| value.push_str(text));
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                index: usize,
                character: char,
            ) -> Result<Self, SlugError> {
                return self.map(|value| value.insert(index, character));
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert_str(
                self,
                index: usize,
                text: &str,
            ) -> Result<Self, SlugError> {
                return self.map(|value| value.insert_str(index, text));
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_replace_range<R>(
                self,
                range: R,
                text: &str,
            ) -> Result<Self, SlugError>
            where
                R: core::ops::RangeBounds<usize>,
            {
                return self.map(|value| value.replace_range(range, text));
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_truncate(
                self,
                length: usize,
            ) -> Result<Self, SlugError> {
                return self.map(|value| value.truncate(length));
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, SlugError> {
                return self.map(|value| value.clear());
            }
            #[inline(always)]
            pub fn try_retain<F>(
                self,
                mut predicate: F,
            ) -> Result<Self, SlugError>
            where
                F: FnMut(char) -> bool,
            {
                return self.map(|value| {
                    value.retain(|character| predicate(character))
                });
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_remove(
                self,
                index: usize,
            ) -> Result<(Self, char), SlugError> {
                let mut value = self.0;
                let removed = value.remove(index);
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, removed)),
                    Err(SlugError) => Err(SlugError),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), SlugError> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, popped)),
                    Err(SlugError) => Err(SlugError),
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn into_bytes(self) -> Vec<u8> {
                return self.0.into_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn as_str(&self) -> &str {
                return self.0.as_str();
            }
            #[must_use]
            #[inline(always)]
            pub const fn as_bytes(&self) -> &[u8] {
                return self.0.as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl core::ops::Add<&str> for Slug {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match self.map(|value| value.push_str(text)) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "Slug: text addition result rejected by is_slug"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Slug {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Slug {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Slug {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Slug {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Slug {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Slug")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Slug {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), state);
            }
        }
        impl PartialEq for Slug {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl Eq for Slug {}
        impl PartialOrd for Slug {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for Slug {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<Slug> for String {
            #[inline(always)]
            fn from(value: Slug) -> Self {
                return value.into_inner();
            }
        }
        impl core::fmt::Display for Slug {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
    };
}
#[allow(unused_imports)]
pub use __slug::Slug;
#[allow(unused_imports)]
pub use __slug::SlugError;

fn interval(raw: u32) -> Result<IntervalMs, Box<dyn std::error::Error>> {
    // Every generated error is a `core::error::Error`.
    return Ok(IntervalMs::try_make(raw)?);
}

fn main() {
    // The enum carries the rejected raw value, in the size of `Result<_, u32>`.
    let rejected = IntervalMs::try_make(70000);
    assert_eq!(rejected.err(), Some(IntervalMsError::Invalid(70000)));
    assert_eq!(
        IntervalMsError::Invalid(70000).to_string(),
        "IntervalMs: value 70000 not in 200..=60000",
    );

    // `FromStr` fails with a zero-sized error, as `()` does.
    let parsed = "soon".parse::<IntervalMs>();
    assert_eq!(parsed.err(), Some(IntervalMsParseError));
    assert_eq!(
        IntervalMsParseError.message(),
        "IntervalMs: text not a u32 or value not in 200..=60000",
    );

    // Below `panic_at = anything`, a missing result is `Arithmetic`.
    let full = Gauge::try_make(1000).unwrap();
    assert_eq!((full + full).err(), Some(GaugeError::Invalid(2000)));
    let quotient = full / Gauge::try_make(0).unwrap();
    assert_eq!(quotient.err(), Some(GaugeError::Arithmetic));

    // Text errors are zero-sized too; the rejected candidate is dropped.
    let slug = Slug::try_from_str("kebab-case").unwrap();
    assert_eq!(slug.try_push('!').err(), Some(SlugError));

    let error = interval(10).unwrap_err();
    println!("{error}");
}
