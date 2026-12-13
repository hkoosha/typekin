//! `error = Name`: generated error types instead of the raw value and `()`,
//! each with a fixed message that names the type and its validation. The
//! message is static; `Display` appends the rejected value, or a callback's
//! reason, after `: `. `noun` words the messages for your users.

use std::fmt;

fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|it| it.is_ascii_lowercase() || it == b'-');
}

/// Why `check_user_name` rejected a name.
pub struct NameReason(char);

impl fmt::Display for NameReason {
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "contains {}, which is not allowed", self.0);
    }
}

fn check_user_name(value: &str) -> Result<(), NameReason> {
    return match value.chars().find(|it| !it.is_ascii_alphanumeric()) {
        Some(character) => Err(NameReason(character)),
        None => Ok(()),
    };
}

#[doc(hidden)]
mod __interval_ms {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `200..=60000`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `NonZeroU32`: the bit pattern 0 is invalid, and every read assumes `200..=60000` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u32` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct IntervalMs(core::num::NonZeroU32);

    #[doc = " Why a [`IntervalMs`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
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
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter
                        .write_str("IntervalMs: value not in 200..=60000: ")?;
                    write!(formatter, "{}", value)
                }
            };
        }
    }
    impl core::error::Error for IntervalMsError {}
    #[doc = " Why text did not parse as a [`IntervalMs`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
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
        #[inline(always)]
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
                    ::core::result::Result::Ok(__value @ _) => {
                        __value.__typekin_lit_5a1be919d44d7dc1();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "IntervalMs: literal not in 200..=60000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_5A1BE919D44D7DC1: IntervalMs =
                match IntervalMs::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
                        __value.__typekin_lit_5a1be919d44d7dc1();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "IntervalMs: literal not in 200..=60000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_5A1BE919D44D7DC1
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
        trait __Seal {
            fn conv_interval_ms(self) -> u32;
        }
        trait __Make: __Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> IntervalMs
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_interval_ms(self);
                return IntervalMs::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<IntervalMs, IntervalMsError>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_interval_ms(self);
                return IntervalMs::_try_make(raw);
            }
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for IntervalMs {
            #[inline(always)]
            fn conv_interval_ms(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl __Make for IntervalMs {}
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_interval_ms(self) -> u32 {
                return self as u32;
            }
        }
        impl __Bit for u32 {}
        impl __Math for u32 {}
        impl __Rel for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: IntervalMs,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl IntervalMs {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl IntervalMs {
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
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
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
            pub const fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn from_ne_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(
                __bytes: [u8; size_of::<u32>()]
            ) -> Self {
                return Self::_result_or_panic(u32::from_le_bytes(__bytes));
            }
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
            pub const fn checked_pow(
                self,
                exp: u32,
            ) -> Option<Self> {
                return match Self::raw(self).checked_pow(exp) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `200..=60000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `200..=60000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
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
            pub const fn cast_signed(self) -> i32 {
                return Self::raw(self).cast_signed();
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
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
            #[track_caller]
            pub fn checked_shr(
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
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl IntervalMs {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> IntervalMs
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<IntervalMs, IntervalMsError>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (200 <= raw) & (raw <= 60000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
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
            pub const fn into_u16(self) -> u16 {
                let it = Self::raw(self);
                return it as u16;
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
            pub const fn into_i32(self) -> i32 {
                let it = Self::raw(self);
                return it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let it = Self::raw(self);
                return it as f32;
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
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, IntervalMsError>
            where
                __F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if (value >= 200) & (value <= 60000) {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(IntervalMsError::Invalid(value))
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Self
            where
                __F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if (value >= 200) & (value <= 60000) {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("IntervalMs: map result not in 200..=60000")
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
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
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "200..=60000";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let value = 200;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("IntervalMs: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(value) }
            });
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let value = 60000;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("IntervalMs: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU32::new_unchecked(value) }
            });
            #[doc = " The value clamped into the domain `200..=60000`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u32) -> Self {
                let raw = if raw < 200 {
                    200
                }
                else if raw > 60000 {
                    60000
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `200..=60000`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u32;
                let raw = if raw < 200 {
                    200
                }
                else if raw > 60000 {
                    60000
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u32) -> bool {
                return (value >= 200) & (value <= 60000);
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u32) -> Result<Self, IntervalMsError> {
                return if (it >= 200) & (it <= 60000) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
                return if (it >= 200) & (it <= 60000) {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("IntervalMs: value not in 200..=60000")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u32) -> Result<Self, IntervalMsError> {
                return if (it >= 200) & (it <= 60000) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(IntervalMsError::Invalid(it))
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u32) -> Self {
                debug_assert!(
                    Self::__is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("IntervalMs: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU32::new_unchecked(value) }
                });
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
            )> = Some((1u128, &[(0u128, false, 200u128, false, 60000u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u32) -> Option<Self> {
                return if (value >= 200) & (value <= 60000) {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u32) -> Self {
                return if (value >= 200) & (value <= 60000) {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
                return if (value >= 200) & (value <= 60000) {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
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
        impl AsRef<u32> for IntervalMs {
            #[doc = " Borrows out of `NonZero` storage by a pointer cast (typekin's `unsafe_code = allow`); once typekin's `rust-version` reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this becomes that safe conversion."]
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return {
                    let non_zero: &core::num::NonZeroU32 = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<u32>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
            }
        }
        impl core::str::FromStr for IntervalMs {
            type Err = IntervalMsParseError;
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(IntervalMsParseError);
                        }
                    };
                return if (value >= 200) & (value <= 60000) {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("IntervalMs: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU32::new_unchecked(value) }
                    }))
                }
                else {
                    Err(IntervalMsParseError)
                };
            }
        }
        impl From<IntervalMs> for usize {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<IntervalMs> for isize {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_isize(value);
            }
        }
        impl From<IntervalMs> for u16 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_u16(value);
            }
        }
        impl From<IntervalMs> for u32 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_u32(value);
            }
        }
        impl From<IntervalMs> for u64 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_u64(value);
            }
        }
        impl From<IntervalMs> for u128 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_u128(value);
            }
        }
        impl From<IntervalMs> for i32 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_i32(value);
            }
        }
        impl From<IntervalMs> for i64 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_i64(value);
            }
        }
        impl From<IntervalMs> for i128 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_i128(value);
            }
        }
        impl From<IntervalMs> for f32 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_f32(value);
            }
        }
        impl From<IntervalMs> for f64 {
            #[inline(always)]
            fn from(value: IntervalMs) -> Self {
                return <IntervalMs>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<IntervalMs> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return <IntervalMs>::try_into_isize(value);
            }
        }
        impl TryFrom<IntervalMs> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return <IntervalMs>::try_into_u8(value);
            }
        }
        impl TryFrom<IntervalMs> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return <IntervalMs>::try_into_i8(value);
            }
        }
        impl TryFrom<IntervalMs> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: IntervalMs) -> Result<Self, Self::Error> {
                return <IntervalMs>::try_into_i16(value);
            }
        }
        impl core::fmt::Debug for IntervalMs {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("IntervalMs")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (200 <= raw) & (raw <= 60000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for IntervalMs {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (200 <= raw) & (raw <= 60000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    },
                    state,
                );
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
        impl __AddRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __AddRhs>::add(*self, rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs + rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __AddRhs>::add(*self, rhs);
            }
        }
        impl __SubRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = lhs - rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __SubRhs>::sub(*self, rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs - rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __SubRhs>::sub(*self, rhs);
            }
        }
        impl __MulRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __MulRhs>::mul(*self, rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs * rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __MulRhs>::mul(*self, rhs);
            }
        }
        impl __DivRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = lhs / rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __DivRhs>::div(*self, rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs / rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __DivRhs>::div(*self, rhs);
            }
        }
        impl __RemRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = lhs % rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __RemRhs>::rem(*self, rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs % rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __RemRhs>::rem(*self, rhs);
            }
        }
        impl __BitAndRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = lhs & rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs & rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl __BitOrRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = lhs | rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs | rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl __BitXorRhs for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                let value = lhs ^ rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: IntervalMs,
                rhs: IntervalMs,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = IntervalMs::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<IntervalMs> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: IntervalMs,
            ) -> Self::Output {
                return <IntervalMs as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<IntervalMs> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: IntervalMs,
            ) {
                *self = <IntervalMs as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Self::Output {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                let value = lhs ^ rhs;
                let value = IntervalMs::_or_panic(value);
                return value;
            }
            type Value = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: IntervalMs,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = IntervalMs::raw(lhs);
                let rhs = __Seal::conv_interval_ms(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => IntervalMs::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for IntervalMs {
            type Output = IntervalMs;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<u32> for IntervalMs {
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
        impl core::ops::ShlAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<u32> for IntervalMs {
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
        impl core::ops::ShrAssign<u32> for IntervalMs {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Not for IntervalMs {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
        impl PartialEq<u32> for IntervalMs
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as __Seal>::conv_interval_ms(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for IntervalMs
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as __Seal>::conv_interval_ms(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as __Seal>::conv_interval_ms(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as __Seal>::conv_interval_ms(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as __Seal>::conv_interval_ms(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as __Seal>::conv_interval_ms(*rhs);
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
mod __retry_limit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=10`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `1..=10`: only the bit patterns of `1..=10` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct RetryLimit(__RetryLimitStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __RetryLimitStorage {
        V1 = 1,
        V2 = 2,
        V3 = 3,
        V4 = 4,
        V5 = 5,
        V6 = 6,
        V7 = 7,
        V8 = 8,
        V9 = 9,
        V10 = 10,
    }
    impl __RetryLimitStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 10) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " Why a [`RetryLimit`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum RetryLimitError {
        #[doc = r" Validation rejected the raw value."]
        Invalid(u8),
    }
    impl RetryLimitError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "retry limit not in 1..=10",
            };
        }
    }
    impl core::fmt::Display for RetryLimitError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str("retry limit not in 1..=10: ")?;
                    write!(formatter, "{}", value)
                }
            };
        }
    }
    impl core::error::Error for RetryLimitError {}
    #[doc = " Why text did not parse as a [`RetryLimit`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct RetryLimitParseError;

    impl RetryLimitParseError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "retry limit: text not a u8 or value not in 1..=10";
        }
    }
    impl core::fmt::Display for RetryLimitParseError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str(
                "retry limit: text not a u8 or value not in 1..=10",
            );
        }
    }
    impl core::error::Error for RetryLimitParseError {}
    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_retry_limit_d76168b63e6297ed {
        (const $value: expr) => {
            const {
                match RetryLimit::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
                        __value.__typekin_lit_d76168b63e6297ed();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "retry limit: literal not in 1..=10: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_D76168B63E6297ED: RetryLimit =
                match RetryLimit::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
                        __value.__typekin_lit_d76168b63e6297ed();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "retry limit: literal not in 1..=10: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_D76168B63E6297ED
        }};
    }
    #[doc = " Builds a [`RetryLimit`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `retry_limit!(value)` uses a `const` item, checked by `cargo check`; `retry_limit!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_retry_limit_d76168b63e6297ed as retry_limit;
    impl RetryLimit {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_d76168b63e6297ed(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<RetryLimit>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<RetryLimit>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_retry_limit(self) -> u8;
        }
        trait __Make: __Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> RetryLimit
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_retry_limit(self);
                return RetryLimit::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<RetryLimit, RetryLimitError>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_retry_limit(self);
                return RetryLimit::_try_make(raw);
            }
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for RetryLimit {
            #[inline(always)]
            fn conv_retry_limit(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for RetryLimit {}
        impl __Seal for u8 {
            #[inline(always)]
            fn conv_retry_limit(self) -> u8 {
                return self as u8;
            }
        }
        impl __Bit for u8 {}
        impl __Math for u8 {}
        impl __Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: RetryLimit,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl RetryLimit {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl RetryLimit {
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=10` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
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
            pub const fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u8>()] {
                return Self::raw(self).to_ne_bytes();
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
            pub const fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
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
            pub const fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(__bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(__bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=10` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..=10` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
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
            pub const fn cast_signed(self) -> i8 {
                return Self::raw(self).cast_signed();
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
            #[track_caller]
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shl(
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
            #[track_caller]
            pub fn checked_shr(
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
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl RetryLimit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> RetryLimit
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<RetryLimit, RetryLimitError>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let it = Self::raw(self);
                return it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let it = Self::raw(self);
                return it as u16;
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
            pub const fn into_i8(self) -> i8 {
                let it = Self::raw(self);
                return it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let it = Self::raw(self);
                return it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let it = Self::raw(self);
                return it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let it = Self::raw(self);
                return it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, RetryLimitError>
            where
                __F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitError::Invalid(value));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("retry limit: map result not in 1..=10")
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=10";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __RetryLimitStorage::__typekin_store(1) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __RetryLimitStorage::__typekin_store(10) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                });
            #[doc = " The value clamped into the domain `1..=10`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self(match __RetryLimitStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..=10`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u8;
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self(
                    match __RetryLimitStorage::__typekin_store(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "retry limit: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 10);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, RetryLimitError> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(it)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitError::Invalid(it));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(it)
                    {
                        return Self(value);
                    }
                }
                core::panic!("retry limit not in 1..=10")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, RetryLimitError> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(it)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitError::Invalid(it));
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::__is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match __RetryLimitStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "retry limit: value outside the stored range"
                        )
                    }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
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
            )> = Some((1u128, &[(0u128, false, 1u128, false, 10u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let value: u8 = __index as u8;
                    table[__index] = Self::__is_valid(value);
                    __index += 1;
                }
                Some(table)
            };
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u8) -> Self {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("retry limit: operation result not in 1..=10")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u8) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl RetryLimit {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for RetryLimit {
            type Err = RetryLimitParseError;
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(__source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(RetryLimitParseError);
                    }
                };
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetryLimitStorage::__typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(RetryLimitParseError);
            }
        }
        impl From<RetryLimit> for usize {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_usize(value);
            }
        }
        impl From<RetryLimit> for isize {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_isize(value);
            }
        }
        impl From<RetryLimit> for u8 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_u8(value);
            }
        }
        impl From<RetryLimit> for u16 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_u16(value);
            }
        }
        impl From<RetryLimit> for u32 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_u32(value);
            }
        }
        impl From<RetryLimit> for u64 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_u64(value);
            }
        }
        impl From<RetryLimit> for u128 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_u128(value);
            }
        }
        impl From<RetryLimit> for i8 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_i8(value);
            }
        }
        impl From<RetryLimit> for i16 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_i16(value);
            }
        }
        impl From<RetryLimit> for i32 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_i32(value);
            }
        }
        impl From<RetryLimit> for i64 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_i64(value);
            }
        }
        impl From<RetryLimit> for i128 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_i128(value);
            }
        }
        impl From<RetryLimit> for f32 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_f32(value);
            }
        }
        impl From<RetryLimit> for f64 {
            #[inline(always)]
            fn from(value: RetryLimit) -> Self {
                return <RetryLimit>::into_f64(value);
            }
        }
        impl core::fmt::Debug for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("RetryLimit")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for RetryLimit {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl Eq for RetryLimit {}
        impl Ord for RetryLimit {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl __AddRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __AddRhs>::add(*self, rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs + rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __AddRhs>::add(*self, rhs);
            }
        }
        impl __SubRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = lhs - rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __SubRhs>::sub(*self, rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs - rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __SubRhs>::sub(*self, rhs);
            }
        }
        impl __MulRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __MulRhs>::mul(*self, rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs * rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __MulRhs>::mul(*self, rhs);
            }
        }
        impl __DivRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = lhs / rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __DivRhs>::div(*self, rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs / rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __DivRhs>::div(*self, rhs);
            }
        }
        impl __RemRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = lhs % rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __RemRhs>::rem(*self, rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs % rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __RemRhs>::rem(*self, rhs);
            }
        }
        impl __BitAndRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = lhs & rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs & rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl __BitOrRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = lhs | rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs | rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl __BitXorRhs for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                let value = lhs ^ rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: RetryLimit,
                rhs: RetryLimit,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = RetryLimit::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<RetryLimit> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: RetryLimit,
            ) -> Self::Output {
                return <RetryLimit as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<RetryLimit> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: RetryLimit,
            ) {
                *self = <RetryLimit as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Self::Output {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                let value = lhs ^ rhs;
                let value = RetryLimit::_or_panic(value);
                return value;
            }
            type Value = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: RetryLimit,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = RetryLimit::raw(lhs);
                let rhs = __Seal::conv_retry_limit(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => RetryLimit::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for RetryLimit {
            type Output = RetryLimit;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as __BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<u32> for RetryLimit {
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
        impl core::ops::ShlAssign<u32> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<u32> for RetryLimit {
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
        impl core::ops::ShrAssign<u32> for RetryLimit {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Not for RetryLimit {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for RetryLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for RetryLimit
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as __Seal>::conv_retry_limit(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for RetryLimit
        where
            u8: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as __Seal>::conv_retry_limit(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    < <u8 as __Seal>::conv_retry_limit(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as __Seal>::conv_retry_limit(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    > <u8 as __Seal>::conv_retry_limit(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as __Seal>::conv_retry_limit(*rhs);
            }
        }
        impl PartialOrd for RetryLimit {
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
    };
}
#[allow(unused_imports)]
pub use __retry_limit::RetryLimit;
#[allow(unused_imports)]
pub use __retry_limit::RetryLimitError;
#[allow(unused_imports)]
pub use __retry_limit::RetryLimitParseError;
#[allow(unused_imports)]
pub use __retry_limit::retry_limit;

#[doc(hidden)]
mod __gauge {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=1000`. Under the `checked` profile no generated operation panics: each one that can fail returns a `Result`."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `u32`, but every read assumes `0..=1000` (`unsafe_code = allow`): a stored value outside it, which only `unsafe` code builds (`transmute`, FFI, `bytemuck`), is undefined behavior. `unsafe_code = deny` drops the assumption."]
    pub struct Gauge(u32);

    #[doc = " Why a [`Gauge`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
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
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(value) => {
                    formatter.write_str("Gauge: value not in ..=1000: ")? ;
                    write!(formatter, "{}", value)
                }
                Self::Arithmetic => formatter.write_str("Gauge: operation has no result (overflow or division by zero)"),
            };
        }
    }
    impl core::error::Error for GaugeError {}
    #[doc = " Why text did not parse as a [`Gauge`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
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
        #[inline(always)]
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
        trait __Seal {
            fn conv_gauge(self) -> u32;
        }
        trait __Make: __Seal {
            #[inline(always)]
            fn try_make(self) -> Result<Gauge, GaugeError>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_gauge(self);
                return Gauge::_or_err(Some(raw));
            }
        }
        trait __Math: __Seal {}
        trait __Bit: __Seal {}
        trait __Rel: __Seal {}
        impl __Seal for Gauge {
            #[inline(always)]
            fn conv_gauge(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl __Make for Gauge {}
        impl __Seal for u32 {
            #[inline(always)]
            fn conv_gauge(self) -> u32 {
                return self as u32;
            }
        }
        impl __Bit for u32 {}
        impl __Math for u32 {}
        impl __Rel for u32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __AddRhs {
            type Output;
            fn add(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __SubRhs {
            type Output;
            fn sub(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __MulRhs {
            type Output;
            fn mul(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __DivRhs {
            type Output;
            fn div(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __RemRhs {
            type Output;
            fn rem(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitAndRhs {
            type Output;
            fn bitand(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitOrRhs {
            type Output;
            fn bitor(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait __BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Gauge,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Gauge,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Gauge {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u32::BITS;
        }
        impl Gauge {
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
            pub fn checked_rotate_left(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_left(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_rotate_right(
                self,
                n: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).rotate_right(n)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
                return Self::raw(self).bit_width();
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
            pub fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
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
            pub fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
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
            pub fn checked_div_ceil(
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
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __AddRhs>::Value>
            where
                __T: __AddRhs,
            {
                return <__T as __AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __SubRhs>::Value>
            where
                __T: __SubRhs,
            {
                return <__T as __SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __MulRhs>::Value>
            where
                __T: __MulRhs,
            {
                return <__T as __MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __DivRhs>::Value>
            where
                __T: __DivRhs,
            {
                return <__T as __DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __RemRhs>::Value>
            where
                __T: __RemRhs,
            {
                return <__T as __RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_bitand<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitAndRhs>::Value>
            where
                __T: __BitAndRhs,
            {
                return <__T as __BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_bitor<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitOrRhs>::Value>
            where
                __T: __BitOrRhs,
            {
                return <__T as __BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_bitxor<__T>(
                self,
                rhs: __T,
            ) -> Option<<__T as __BitXorRhs>::Value>
            where
                __T: __BitXorRhs,
            {
                return <__T as __BitXorRhs>::checked_bitxor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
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
            pub fn checked_shr(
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
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Gauge {
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Gauge, GaugeError>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (0 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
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
            pub const fn into_u16(self) -> u16 {
                let it = Self::raw(self);
                return it as u16;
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
            pub const fn into_i16(self) -> i16 {
                let it = Self::raw(self);
                return it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let it = Self::raw(self);
                return it as i32;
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
            pub const fn into_f32(self) -> f32 {
                let it = Self::raw(self);
                return it as f32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, GaugeError>
            where
                __F: FnOnce(u32) -> u32,
            {
                let value = function(Self::raw(self));
                return if value <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(GaugeError::Invalid(value))
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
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
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u32;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "..=1000";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(u32::MIN);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(1000);
            #[doc = " The value clamped into the domain `..=1000`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub fn make_clamped(raw: u32) -> Self {
                let raw = if raw > 1000 { 1000 } else { raw };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self(raw);
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `..=1000`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub fn from_f64_clamped(value: f64) -> Option<Self> {
                if value.is_nan() {
                    return None;
                }
                let rounded = if value > -4503599627370496.0
                    && value < 4503599627370496.0
                {
                    let whole = value as i64 as f64;
                    let fraction = value - whole;
                    if fraction >= 0.5 {
                        whole + 1.0
                    }
                    else if fraction <= -0.5 {
                        whole - 1.0
                    }
                    else {
                        whole
                    }
                }
                else {
                    value
                };
                let raw = rounded as u32;
                let raw = if raw > 1000 { 1000 } else { raw };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self(raw));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u32) -> bool {
                return value <= 1000;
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 1000u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub fn within_read(value: u32) -> Option<Self> {
                return if value <= 1000 {
                    Some(Self(value))
                }
                else {
                    None
                };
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
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let value =
                    match <u32 as core::str::FromStr>::from_str(__source) {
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
        impl From<Gauge> for usize {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_usize(value);
            }
        }
        impl From<Gauge> for isize {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_isize(value);
            }
        }
        impl From<Gauge> for u16 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_u16(value);
            }
        }
        impl From<Gauge> for u32 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_u32(value);
            }
        }
        impl From<Gauge> for u64 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_u64(value);
            }
        }
        impl From<Gauge> for u128 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_u128(value);
            }
        }
        impl From<Gauge> for i16 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_i16(value);
            }
        }
        impl From<Gauge> for i32 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_i32(value);
            }
        }
        impl From<Gauge> for i64 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_i64(value);
            }
        }
        impl From<Gauge> for i128 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_i128(value);
            }
        }
        impl From<Gauge> for f32 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_f32(value);
            }
        }
        impl From<Gauge> for f64 {
            #[inline(always)]
            fn from(value: Gauge) -> Self {
                return <Gauge>::into_f64(value);
            }
        }
        impl TryFrom<Gauge> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Gauge) -> Result<Self, Self::Error> {
                return <Gauge>::try_into_u8(value);
            }
        }
        impl TryFrom<Gauge> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Gauge) -> Result<Self, Self::Error> {
                return <Gauge>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Gauge {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Gauge")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for Gauge {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (0 <= raw) & (raw <= 1000);
                        debug_assert!(
                            held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(held) };
                        raw
                    },
                    state,
                );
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
        impl __AddRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn add(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_add(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_add(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __AddRhs>::add(self, rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn add(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = lhs.checked_add(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_add(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __AddRhs>::add(self, rhs);
            }
        }
        impl __SubRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn sub(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_sub(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __SubRhs>::sub(self, rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn sub(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_sub(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __SubRhs>::sub(self, rhs);
            }
        }
        impl __MulRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn mul(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_mul(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __MulRhs>::mul(self, rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn mul(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_mul(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __MulRhs>::mul(self, rhs);
            }
        }
        impl __DivRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn div(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_div(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_div(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __DivRhs>::div(self, rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn div(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = lhs.checked_div(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_div(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __DivRhs>::div(self, rhs);
            }
        }
        impl __RemRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn rem(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_rem(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __RemRhs>::rem(self, rhs);
            }
        }
        impl<__T> __RemRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn rem(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_rem(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __RemRhs>::rem(self, rhs);
            }
        }
        impl __BitAndRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitand(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = Some(lhs & rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitand(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __BitAndRhs>::bitand(self, rhs);
            }
        }
        impl<__T> __BitAndRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitand(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = Some(lhs & rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitand(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitAndRhs>::bitand(self, rhs);
            }
        }
        impl __BitOrRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitor(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = Some(lhs | rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitor(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __BitOrRhs>::bitor(self, rhs);
            }
        }
        impl<__T> __BitOrRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitor(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = Some(lhs | rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitor(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitOrRhs>::bitor(self, rhs);
            }
        }
        impl __BitXorRhs for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitxor(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                let value = Some(lhs ^ rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Gauge,
                rhs: Gauge,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = Gauge::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Gauge> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Gauge,
            ) -> Self::Output {
                return <Gauge as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl<__T> __BitXorRhs for __T
        where
            __T: __Bit + __Seal,
        {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitxor(
                lhs: Gauge,
                rhs: __T,
            ) -> Self::Output {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                let value = Some(lhs ^ rhs);
                let value = Gauge::_or_err(value);
                return value;
            }
            type Value = Gauge;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Gauge,
                rhs: __T,
            ) -> Option<Self::Value> {
                let lhs = Gauge::raw(lhs);
                let rhs = __Seal::conv_gauge(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Gauge::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for Gauge {
            type Output = Result<Gauge, GaugeError>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as __BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::Shl<u32> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs.checked_shl(rhs);
                return Self::_or_err(value);
            }
        }
        impl core::ops::Shr<u32> for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs.checked_shr(rhs);
                return Self::_or_err(value);
            }
        }
        impl core::ops::Not for Gauge {
            type Output = Result<Self, GaugeError>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = Some(!lhs);
                return Self::_or_err(value);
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
        impl PartialEq<u32> for Gauge
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as __Seal>::conv_gauge(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Gauge
        where
            u32: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as __Seal>::conv_gauge(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) < <u32 as __Seal>::conv_gauge(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) <= <u32 as __Seal>::conv_gauge(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) > <u32 as __Seal>::conv_gauge(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) >= <u32 as __Seal>::conv_gauge(*rhs);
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
    #[derive(::core::clone::Clone)]
    pub struct Slug(String);

    #[doc = " Why a [`Slug`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub struct SlugError;

    impl SlugError {
        #[doc = r" What failed, naming the type and its validation."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return "Slug: value rejected by is_slug";
        }
    }
    impl core::fmt::Display for SlugError {
        #[inline(always)]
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
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            fn __typekin_check(value: &str) -> Result<(), SlugError> {
                return if Self::is_valid(value) {
                    Ok(())
                }
                else {
                    Err(SlugError)
                };
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                {
                    #[allow(unused_imports)]
                    use super::*;
                    is_slug
                }
                value
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, SlugError> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, SlugError> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Result<Self, SlugError>
            where
                __F: FnOnce(&mut String),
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
            #[doc = r" The text."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Slug {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, SlugError> {
                let mut value = self.0;
                value.push(__character);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, SlugError> {
                let mut value = self.0;
                value.push_str(text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, SlugError> {
                let mut value = self.0;
                value.insert(__index, __character);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert_str(
                self,
                __index: usize,
                text: &str,
            ) -> Result<Self, SlugError> {
                let mut value = self.0;
                value.insert_str(__index, text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_replace_range<__R>(
                self,
                range: __R,
                text: &str,
            ) -> Result<Self, SlugError>
            where
                __R: core::ops::RangeBounds<usize>,
            {
                let mut value = self.0;
                value.replace_range(range, text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_truncate(
                self,
                __length: usize,
            ) -> Result<Self, SlugError> {
                let mut value = self.0;
                value.truncate(__length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, SlugError> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                predicate: __F,
            ) -> Result<Self, SlugError>
            where
                __F: FnMut(char) -> bool,
            {
                let mut value = self.0;
                value.retain(predicate);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_remove(
                self,
                __index: usize,
            ) -> Result<(Self, char), SlugError> {
                let mut value = self.0;
                let removed = value.remove(__index);
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, removed)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), SlugError> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, popped)),
                    Err(error) => Err(error),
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
                return self.0.as_str().as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.as_str().len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.as_str().is_empty();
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
                return self.0.as_str().as_bytes();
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
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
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
        impl PartialEq<str> for Slug {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for Slug {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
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
        impl core::str::FromStr for Slug {
            type Err = SlugError;
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, SlugError> {
                return match Self::__typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for Slug {
            type Error = SlugError;
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, SlugError> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for Slug {
            type Error = SlugError;
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, SlugError> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
        impl Slug {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
pub use __slug::Slug;
#[allow(unused_imports)]
pub use __slug::SlugError;
const _: fn(Slug) -> String = Slug::into_inner;

#[doc(hidden)]
mod __username {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct Username(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`Username`] could not be built."]
    pub enum UsernameError {
        #[doc = " A callback rejected the text, saying why."]
        Rejected(NameReason),
    }
    impl UsernameError {
        #[doc = r" What failed, naming the type and the part of its"]
        #[doc = r" validation that rejected the text."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Rejected { .. } => {
                    "Username: value rejected by check_user_name"
                }
            };
        }
    }
    impl core::fmt::Debug for UsernameError {
        #[inline(always)]
        fn fmt(
            &self,
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Rejected(__inner @ _) => __formatter
                    .debug_tuple("Rejected")
                    .field(&format_args!("{}", __inner))
                    .finish(),
            };
        }
    }
    impl core::fmt::Display for UsernameError {
        #[inline(always)]
        fn fmt(
            &self,
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Rejected(__inner) => {
                    __formatter.write_str(
                        "Username: value rejected by check_user_name: ",
                    )?;
                    write!(__formatter, "{}", __inner)
                }
            };
        }
    }
    impl core::error::Error for UsernameError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl Username {
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            fn __typekin_check(__value: &str) -> Result<(), UsernameError> {
                if let Err(__reason @ _) = {
                    #[allow(unused_imports)]
                    use super::*;
                    check_user_name
                }(__value)
                {
                    return Err(UsernameError::Rejected(__reason));
                }
                return Ok(());
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, UsernameError> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error @ _) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(__value: &str) -> Result<Self, UsernameError> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error @ _) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, UsernameError>
            where
                __F: FnOnce(&mut String),
            {
                let mut __value = self.0;
                __function(&mut __value);
                return Self::try_make(__value);
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> String {
                return self.0;
            }
            #[doc = r" The text."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Username {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, UsernameError> {
                let mut __value = self.0;
                __value.push(__character);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                __text: &str,
            ) -> Result<Self, UsernameError> {
                let mut __value = self.0;
                __value.push_str(__text);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, UsernameError> {
                let mut __value = self.0;
                __value.insert(__index, __character);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert_str(
                self,
                __index: usize,
                __text: &str,
            ) -> Result<Self, UsernameError> {
                let mut __value = self.0;
                __value.insert_str(__index, __text);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_replace_range<__R>(
                self,
                __range: __R,
                __text: &str,
            ) -> Result<Self, UsernameError>
            where
                __R: core::ops::RangeBounds<usize>,
            {
                let mut __value = self.0;
                __value.replace_range(__range, __text);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_truncate(
                self,
                __length: usize,
            ) -> Result<Self, UsernameError> {
                let mut __value = self.0;
                __value.truncate(__length);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, UsernameError> {
                let mut __value = self.0;
                __value.clear();
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                __predicate: __F,
            ) -> Result<Self, UsernameError>
            where
                __F: FnMut(char) -> bool,
            {
                let mut __value = self.0;
                __value.retain(__predicate);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_remove(
                self,
                __index: usize,
            ) -> Result<(Self, char), UsernameError> {
                let mut __value = self.0;
                let __removed = __value.remove(__index);
                return match Self::try_make(__value) {
                    Ok(__value @ _) => Ok((__value, __removed)),
                    Err(__error @ _) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_pop(
                self
            ) -> Result<(Self, Option<char>), UsernameError> {
                let mut __value = self.0;
                let __popped = __value.pop();
                return match Self::try_make(__value) {
                    Ok(__value @ _) => Ok((__value, __popped)),
                    Err(__error @ _) => Err(__error),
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
                return self.0.as_str().as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.as_str().len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.as_str().is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl core::ops::Add<&str> for Username {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __text: &str,
            ) -> Self {
                return match self.map(|__value| __value.push_str(__text)) {
                    Ok(__value @ _) => __value,
                    Err(_) => {
                        core::panic!(
                            "Username: text addition result rejected by check_user_name"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Username {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Username {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Username {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Username {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Username {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("Username")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Username {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), __state);
            }
        }
        impl PartialEq for Username {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl PartialEq<str> for Username {
            #[inline(always)]
            fn eq(
                &self,
                __that: &str,
            ) -> bool {
                return self.0.as_str() == __that;
            }
        }
        impl PartialEq<&str> for Username {
            #[inline(always)]
            fn eq(
                &self,
                __that: &&str,
            ) -> bool {
                return self.0.as_str() == *__that;
            }
        }
        impl Eq for Username {}
        impl PartialOrd for Username {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for Username {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<Username> for String {
            #[inline(always)]
            fn from(__value: Username) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for Username {
            type Err = UsernameError;
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, UsernameError> {
                return match Self::__typekin_check(__text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__text))),
                    Err(__error @ _) => Err(__error),
                };
            }
        }
        impl TryFrom<&str> for Username {
            type Error = UsernameError;
            #[inline(always)]
            fn try_from(__value: &str) -> Result<Self, UsernameError> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error @ _) => Err(__error),
                };
            }
        }
        impl TryFrom<String> for Username {
            type Error = UsernameError;
            #[inline(always)]
            fn try_from(__value: String) -> Result<Self, UsernameError> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error @ _) => Err(__error),
                };
            }
        }
        impl core::fmt::Display for Username {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        impl Username {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
pub use __username::Username;
#[allow(unused_imports)]
pub use __username::UsernameError;

fn interval(raw: u32) -> Result<IntervalMs, Box<dyn std::error::Error>> {
    // Every generated error is a `core::error::Error`.
    return Ok(IntervalMs::try_make(raw)?);
}

fn main() {
    // The enum carries the rejected raw value, in the size of `Result<_, u32>`.
    let rejected = IntervalMs::try_make(70000);
    assert_eq!(rejected.err(), Some(IntervalMsError::Invalid(70000)));
    assert_eq!(
        IntervalMsError::Invalid(70000).message(),
        "IntervalMs: value not in 200..=60000",
    );
    assert_eq!(
        IntervalMsError::Invalid(70000).to_string(),
        "IntervalMs: value not in 200..=60000: 70000",
    );

    // `noun` replaces `RetryLimit: value`.
    let limit = RetryLimit::try_make(50).unwrap_err();
    assert_eq!(limit.to_string(), "retry limit not in 1..=10: 50");

    // `FromStr` fails with a zero-sized error, as `()` does.
    let parsed = "soon".parse::<IntervalMs>();
    assert_eq!(parsed.err(), Some(IntervalMsParseError));
    assert_eq!(
        IntervalMsParseError.message(),
        "IntervalMs: text not a u32 or value not in 200..=60000",
    );

    // Under the `checked` profile, a missing result is `Arithmetic`.
    let full = Gauge::try_make(1000).unwrap();
    assert_eq!((full + full).err(), Some(GaugeError::Invalid(2000)));
    let quotient = full / Gauge::try_make(0).unwrap();
    assert_eq!(quotient.err(), Some(GaugeError::Arithmetic));

    // Text errors are zero-sized too; the rejected candidate is dropped.
    let slug = Slug::try_from_str("kebab-case").unwrap();
    assert_eq!(slug.try_push('!').err(), Some(SlugError));

    // A callback that names its reason: the error carries it.
    let name = Username::try_from_str("ada§").unwrap_err();
    assert_eq!(
        name.to_string(),
        "Username: value rejected by check_user_name: contains §, which is \
         not allowed",
    );

    let error = interval(10).unwrap_err();
    println!("{error}");
}
