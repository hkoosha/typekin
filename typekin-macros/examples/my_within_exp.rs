//! Proven friendship: `_(Source) -> Within` builds the target without
//! validation, because rustc proves at compile time that every value of the
//! source lies in the target's domain. `of` compiles to a plain cast.
//! A friend that is no typekin type proves itself `via` a typekin type it
//! converts into. A `typekin` friend validates only what its source's domain
//! does not imply; `try_of` returns what `of` would panic on.

#[doc(hidden)]
mod percent {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `..=100`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as a `#[repr(u8)]` enum over `0..=100`: only the bit patterns of `0..=100` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Percent(PercentStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum PercentStorage {
        V0 = 0,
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
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
        V64 = 64,
        V65 = 65,
        V66 = 66,
        V67 = 67,
        V68 = 68,
        V69 = 69,
        V70 = 70,
        V71 = 71,
        V72 = 72,
        V73 = 73,
        V74 = 74,
        V75 = 75,
        V76 = 76,
        V77 = 77,
        V78 = 78,
        V79 = 79,
        V80 = 80,
        V81 = 81,
        V82 = 82,
        V83 = 83,
        V84 = 84,
        V85 = 85,
        V86 = 86,
        V87 = 87,
        V88 = 88,
        V89 = 89,
        V90 = 90,
        V91 = 91,
        V92 = 92,
        V93 = 93,
        V94 = 94,
        V95 = 95,
        V96 = 96,
        V97 = 97,
        V98 = 98,
        V99 = 99,
        V100 = 100,
    }
    impl PercentStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn typekin_store(raw: u8) -> Option<Self> {
            if (0 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_percent_6fb2e49ce6302edf {
        (const $value: expr) => {
            const {
                match Percent::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_6fb2e49ce6302edf();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_6FB2E49CE6302EDF: Percent =
                match Percent::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_6fb2e49ce6302edf();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Percent: literal not in ..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_6FB2E49CE6302EDF
        }};
    }
    #[doc = " Builds a [`Percent`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `percent!(value)` uses a `const` item, checked by `cargo check`; `percent!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_percent_6fb2e49ce6302edf as percent;
    impl Percent {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_6fb2e49ce6302edf(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Percent>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Percent>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_percent(self) -> u8;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Percent
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_percent(self);
                return Percent::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Percent, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_percent(self);
                return Percent::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Percent {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Percent {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Math for u8 {}
        impl Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Percent,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Percent,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Percent {
            pub const BITS: u32 = u8::BITS;
        }
        impl Percent {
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make_proven(value),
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
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value) => Self::_make_proven(value),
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value) => Self::_make_proven(value),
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
        impl Percent {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Percent
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Percent, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i8(self) -> i8 {
                return Self::raw(self) as i8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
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
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if value <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if value <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Percent: map result not in ..=100")
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            pub const DOMAIN: &'static str = "..=100";
            pub const MIN: Self =
                Self(match PercentStorage::typekin_store(u8::MIN) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            pub const MAX: Self =
                Self(match PercentStorage::typekin_store(100) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            #[doc = " The value clamped into the domain `..=100`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(match PercentStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `..=100`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let raw = if raw > 100 { 100 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(match PercentStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 100;
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if it <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Percent: value not in ..=100")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if it <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match PercentStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 100u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = Self::is_valid(value);
                    index += 1;
                }
                Some(table)
            };
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if value <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u8) -> Self {
                if value <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Percent: operation result not in ..=100")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if value <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(value) {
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
        impl Percent {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Percent {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value <= 100 {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Percent> for usize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_usize(value);
            }
        }
        impl From<Percent> for isize {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_isize(value);
            }
        }
        impl From<Percent> for u8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u8(value);
            }
        }
        impl From<Percent> for u16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u16(value);
            }
        }
        impl From<Percent> for u32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u32(value);
            }
        }
        impl From<Percent> for u64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u64(value);
            }
        }
        impl From<Percent> for u128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_u128(value);
            }
        }
        impl From<Percent> for i8 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i8(value);
            }
        }
        impl From<Percent> for i16 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i16(value);
            }
        }
        impl From<Percent> for i32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i32(value);
            }
        }
        impl From<Percent> for i64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i64(value);
            }
        }
        impl From<Percent> for i128 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_i128(value);
            }
        }
        impl From<Percent> for f32 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_f32(value);
            }
        }
        impl From<Percent> for f64 {
            #[inline(always)]
            fn from(value: Percent) -> Self {
                return <Percent>::into_f64(value);
            }
        }
        impl core::fmt::Debug for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Percent")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Percent {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl Eq for Percent {}
        impl Ord for Percent {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs + rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs - rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs - rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs * rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs * rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs / rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs / rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs % rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs % rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Percent {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs & rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Percent> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs & rhs;
                let value = Percent::_proven(value);
                return value;
            }
            type Value = Percent;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Percent::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u8> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs | rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs | rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs ^ rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Percent> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Percent> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Percent,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs ^ rhs;
                let value = Percent::_or_panic(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u8> for Percent {
            type Output = Percent;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u8> for Percent {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Percent {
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
        impl core::ops::ShlAssign<u32> for Percent {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Percent {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Percent {
            #[doc = " Cannot fail validation: every result lies in the domain `..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Percent {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Percent {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Percent
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_percent(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Percent
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_percent(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_percent(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_percent(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_percent(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_percent(*rhs);
            }
        }
        impl PartialOrd for Percent {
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
pub use percent::Percent;
#[allow(unused_imports)]
pub use percent::percent;

#[doc(hidden)]
mod port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `1..=1023 | 49_152..`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as `NonZeroU16`: the bit pattern 0 is invalid, and every read assumes `1..=65535` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct Port(core::num::NonZeroU16);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_port_3b9cf883dc2108c3 {
        (const $value: expr) => {
            const {
                match Port::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_3b9cf883dc2108c3();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023 | 49_152..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_3B9CF883DC2108C3: Port =
                match Port::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_3b9cf883dc2108c3();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023 | 49_152..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_3B9CF883DC2108C3
        }};
    }
    #[doc = " Builds a [`Port`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `port!(value)` uses a `const` item, checked by `cargo check`; `port!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_port_3b9cf883dc2108c3 as port;
    impl Port {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_3b9cf883dc2108c3(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Port>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Port>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_port(self) -> u16;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Port
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Port, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Port {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for Port {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Port,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Port,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Port {
            pub const BITS: u32 = u16::BITS;
        }
        impl Port {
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..` at every pointer width (proven by typekin at expansion)."]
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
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
                return Self::_result_or_panic(u16::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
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
            pub const fn checked_midpoint(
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
            #[track_caller]
            pub const fn pow(
                self,
                exp: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).pow(exp));
            }
            #[must_use]
            #[inline(always)]
            pub const fn cast_signed(self) -> i16 {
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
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
        impl Port {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Port
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Port, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 65535);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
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
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u16>
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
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
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Port: map result not in 1..=1023 | 49_152..")
                };
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u16;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            pub const DOMAIN: &'static str = "1..=1023 | 49_152..";
            pub const MIN: Self = Self({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            pub const MAX: Self = Self({
                let value = u16::MAX;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return (value >= 1) & (value <= 1023) || value >= 49_152;
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u16) -> Self {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Port: value not in 1..=1023 | 49_152..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) || it >= 49_152 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Port: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((
                1u128,
                &[
                    (0u128, false, 1u128, false, 1023u128),
                    (0u128, false, 49152u128, false, 65535u128),
                ],
            ));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u16) -> Option<Self> {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u16) -> Self {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!(
                        "Port: operation result not in 1..=1023 | 49_152.."
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u16) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl AsRef<u16> for Port {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return {
                    let non_zero: &core::num::NonZeroU16 = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<u16>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
            }
        }
        impl core::str::FromStr for Port {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if (value >= 1) & (value <= 1023) || value >= 49_152 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Port> for usize {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Port> for isize {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_isize(value);
            }
        }
        impl From<Port> for u16 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u16(value);
            }
        }
        impl From<Port> for u32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u32(value);
            }
        }
        impl From<Port> for u64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u64(value);
            }
        }
        impl From<Port> for u128 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_u128(value);
            }
        }
        impl From<Port> for i32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_i32(value);
            }
        }
        impl From<Port> for i64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_i64(value);
            }
        }
        impl From<Port> for i128 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_i128(value);
            }
        }
        impl From<Port> for f32 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_f32(value);
            }
        }
        impl From<Port> for f64 {
            #[inline(always)]
            fn from(value: Port) -> Self {
                return <Port>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Port> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_isize(value);
            }
        }
        impl TryFrom<Port> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_u8(value);
            }
        }
        impl TryFrom<Port> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_i8(value);
            }
        }
        impl TryFrom<Port> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Port) -> Result<Self, Self::Error> {
                return <Port>::try_into_i16(value);
            }
        }
        impl core::fmt::Debug for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Port")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 65535);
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
        impl core::hash::Hash for Port {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 65535);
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
        impl Eq for Port {}
        impl Ord for Port {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs + rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs + rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs - rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs - rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs * rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs * rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs / rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs / rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs % rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs % rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs & rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs & rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Port {
            type Output = Port;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs | rhs;
                let value = Port::_proven(value);
                return value;
            }
            type Value = Port;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Port::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Port> for Port {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs | rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Port,
                rhs: Port,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                let value = lhs ^ rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Port,
                rhs: Port,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Port::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Port> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Port,
            ) -> Self::Output {
                return <Port as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Port> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Port,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Port,
                rhs: T,
            ) -> Self::Output {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                let value = lhs ^ rhs;
                let value = Port::_or_panic(value);
                return value;
            }
            type Value = Port;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Port,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Port::raw(lhs);
                let rhs = Seal::conv_port(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Port::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u16> for Port {
            type Output = Port;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u16> for Port {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Port {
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
        impl core::ops::ShlAssign<u32> for Port {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Port {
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
        impl core::ops::ShrAssign<u32> for Port {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Port {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Port
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_port(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Port
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_port(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as Seal>::conv_port(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as Seal>::conv_port(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as Seal>::conv_port(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as Seal>::conv_port(*rhs);
            }
        }
        impl PartialOrd for Port {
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
pub use port::Port;
#[allow(unused_imports)]
pub use port::port;

/// No typekin type: it converts into a `Percent`.
pub struct Reading(pub u8);

impl From<Reading> for Percent {
    fn from(it: Reading) -> Self {
        return Percent::try_make(it.0.min(100)).unwrap();
    }
}

#[doc(hidden)]
mod byte {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `..=255`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as a `#[repr(u16)]` enum over `0..=255`: only the bit patterns of `0..=255` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Byte(ByteStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u16)]
    enum ByteStorage {
        V0 = 0,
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
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
        V64 = 64,
        V65 = 65,
        V66 = 66,
        V67 = 67,
        V68 = 68,
        V69 = 69,
        V70 = 70,
        V71 = 71,
        V72 = 72,
        V73 = 73,
        V74 = 74,
        V75 = 75,
        V76 = 76,
        V77 = 77,
        V78 = 78,
        V79 = 79,
        V80 = 80,
        V81 = 81,
        V82 = 82,
        V83 = 83,
        V84 = 84,
        V85 = 85,
        V86 = 86,
        V87 = 87,
        V88 = 88,
        V89 = 89,
        V90 = 90,
        V91 = 91,
        V92 = 92,
        V93 = 93,
        V94 = 94,
        V95 = 95,
        V96 = 96,
        V97 = 97,
        V98 = 98,
        V99 = 99,
        V100 = 100,
        V101 = 101,
        V102 = 102,
        V103 = 103,
        V104 = 104,
        V105 = 105,
        V106 = 106,
        V107 = 107,
        V108 = 108,
        V109 = 109,
        V110 = 110,
        V111 = 111,
        V112 = 112,
        V113 = 113,
        V114 = 114,
        V115 = 115,
        V116 = 116,
        V117 = 117,
        V118 = 118,
        V119 = 119,
        V120 = 120,
        V121 = 121,
        V122 = 122,
        V123 = 123,
        V124 = 124,
        V125 = 125,
        V126 = 126,
        V127 = 127,
        V128 = 128,
        V129 = 129,
        V130 = 130,
        V131 = 131,
        V132 = 132,
        V133 = 133,
        V134 = 134,
        V135 = 135,
        V136 = 136,
        V137 = 137,
        V138 = 138,
        V139 = 139,
        V140 = 140,
        V141 = 141,
        V142 = 142,
        V143 = 143,
        V144 = 144,
        V145 = 145,
        V146 = 146,
        V147 = 147,
        V148 = 148,
        V149 = 149,
        V150 = 150,
        V151 = 151,
        V152 = 152,
        V153 = 153,
        V154 = 154,
        V155 = 155,
        V156 = 156,
        V157 = 157,
        V158 = 158,
        V159 = 159,
        V160 = 160,
        V161 = 161,
        V162 = 162,
        V163 = 163,
        V164 = 164,
        V165 = 165,
        V166 = 166,
        V167 = 167,
        V168 = 168,
        V169 = 169,
        V170 = 170,
        V171 = 171,
        V172 = 172,
        V173 = 173,
        V174 = 174,
        V175 = 175,
        V176 = 176,
        V177 = 177,
        V178 = 178,
        V179 = 179,
        V180 = 180,
        V181 = 181,
        V182 = 182,
        V183 = 183,
        V184 = 184,
        V185 = 185,
        V186 = 186,
        V187 = 187,
        V188 = 188,
        V189 = 189,
        V190 = 190,
        V191 = 191,
        V192 = 192,
        V193 = 193,
        V194 = 194,
        V195 = 195,
        V196 = 196,
        V197 = 197,
        V198 = 198,
        V199 = 199,
        V200 = 200,
        V201 = 201,
        V202 = 202,
        V203 = 203,
        V204 = 204,
        V205 = 205,
        V206 = 206,
        V207 = 207,
        V208 = 208,
        V209 = 209,
        V210 = 210,
        V211 = 211,
        V212 = 212,
        V213 = 213,
        V214 = 214,
        V215 = 215,
        V216 = 216,
        V217 = 217,
        V218 = 218,
        V219 = 219,
        V220 = 220,
        V221 = 221,
        V222 = 222,
        V223 = 223,
        V224 = 224,
        V225 = 225,
        V226 = 226,
        V227 = 227,
        V228 = 228,
        V229 = 229,
        V230 = 230,
        V231 = 231,
        V232 = 232,
        V233 = 233,
        V234 = 234,
        V235 = 235,
        V236 = 236,
        V237 = 237,
        V238 = 238,
        V239 = 239,
        V240 = 240,
        V241 = 241,
        V242 = 242,
        V243 = 243,
        V244 = 244,
        V245 = 245,
        V246 = 246,
        V247 = 247,
        V248 = 248,
        V249 = 249,
        V250 = 250,
        V251 = 251,
        V252 = 252,
        V253 = 253,
        V254 = 254,
        V255 = 255,
    }
    impl ByteStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn typekin_store(raw: u16) -> Option<Self> {
            if (0 <= raw) & (raw <= 255) {
                return Some(unsafe { core::mem::transmute::<u16, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_byte_d79146dc85987c40 {
        (const $value: expr) => {
            const {
                match Byte::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_d79146dc85987c40();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Byte: literal not in ..=255: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_D79146DC85987C40: Byte =
                match Byte::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_d79146dc85987c40();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Byte: literal not in ..=255: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_D79146DC85987C40
        }};
    }
    #[doc = " Builds a [`Byte`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `byte!(value)` uses a `const` item, checked by `cargo check`; `byte!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_byte_d79146dc85987c40 as byte;
    impl Byte {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_d79146dc85987c40(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        if !(size_of::<Byte>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Byte>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        type TypekinWithinValue = (bool, u128);
        type TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type TypekinWithinForm<'a> = (u128, &'a [TypekinWithinPiece]);
        type TypekinWithinPair = (
            TypekinWithinValue,
            Option<TypekinWithinValue>,
            TypekinWithinValue,
        );
        struct TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                text: &str,
            ) {
                let bytes = text.as_bytes();
                let mut index = 0;
                while index < bytes.len() {
                    let lead = bytes[index];
                    let width = if lead < 0x80 {
                        1
                    }
                    else if lead >= 0xf0 {
                        4
                    }
                    else if lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + width > self.bytes.len() {
                        return;
                    }
                    let mut offset = 0;
                    while offset < width {
                        self.bytes[self.len] = bytes[index + offset];
                        self.len += 1;
                        offset += 1;
                    }
                    index += width;
                }
            }
            const fn push_value(
                &mut self,
                value: TypekinWithinValue,
            ) {
                if value.0 {
                    self.push("-");
                }
                let mut digits = [0u8; 39];
                let mut count = 0;
                let mut rest = value.1;
                loop {
                    digits[count] = b'0' + (rest % 10) as u8;
                    count += 1;
                    rest /= 10;
                    if rest == 0 {
                        break;
                    }
                }
                while count > 0 && self.len < self.bytes.len() {
                    count -= 1;
                    self.bytes[self.len] = digits[count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(text) {
                    Ok(it @ _) => it,
                    Err(_) => "",
                };
            }
        }
        const fn typekin_within_outside(
            form: TypekinWithinForm,
            min: TypekinWithinValue,
            max: TypekinWithinValue,
        ) -> Option<TypekinWithinValue> {
            let (modulus, pieces) = form;
            let mut least = None;
            let mut index = 0;
            while index < pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) = pieces[index];
                let (lo, hi) = ((lo_negative, lo), (hi_negative, hi));
                if typekin_within_less(lo, min) {
                    least = typekin_within_least(least, lo);
                }
                else if typekin_within_less(max, hi) {
                    let past = match typekin_within_after(lo, max, modulus) {
                        Some(it @ _) => it,
                        None => hi,
                    };
                    least = typekin_within_least(least, past);
                }
                index += 1;
            }
            return least;
        }
        const fn typekin_within_after(
            start: TypekinWithinValue,
            bound: TypekinWithinValue,
            step: u128,
        ) -> Option<TypekinWithinValue> {
            if typekin_within_less(bound, start) {
                return Some(start);
            }
            return match typekin_within_gap(start, bound) {
                Some(gap @ _) => typekin_within_jump(start, gap, step),
                None => None,
            };
        }
        const fn typekin_within_jump(
            start: TypekinWithinValue,
            gap: u128,
            step: u128,
        ) -> Option<TypekinWithinValue> {
            let jumps = match (gap / step).checked_add(1) {
                Some(it @ _) => it,
                None => return None,
            };
            return match jumps.checked_mul(step) {
                Some(jump @ _) => typekin_within_add(start, jump),
                None => None,
            };
        }
        const fn typekin_within_least(
            least: Option<TypekinWithinValue>,
            value: TypekinWithinValue,
        ) -> Option<TypekinWithinValue> {
            return match least {
                Some(it) if !typekin_within_less(value, it) => Some(it),
                _ => Some(value),
            };
        }
        const fn typekin_within_less(
            left: TypekinWithinValue,
            right: TypekinWithinValue,
        ) -> bool {
            return match (left.0, right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => left.1 < right.1,
                (true, true) => left.1 > right.1,
            };
        }
        const fn typekin_within_add(
            value: TypekinWithinValue,
            delta: u128,
        ) -> Option<TypekinWithinValue> {
            if !value.0 {
                return match value.1.checked_add(delta) {
                    Some(it @ _) => Some((false, it)),
                    None => None,
                };
            }
            if delta >= value.1 {
                return Some((false, delta - value.1));
            }
            return Some((true, value.1 - delta));
        }
        const fn typekin_within_gap(
            lo: TypekinWithinValue,
            hi: TypekinWithinValue,
        ) -> Option<u128> {
            return match (lo.0, hi.0) {
                (false, false) => hi.1.checked_sub(lo.1),
                (true, true) => lo.1.checked_sub(hi.1),
                (true, false) => lo.1.checked_add(hi.1),
                (false, true) => None,
            };
        }
        enum TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        const TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        const fn typekin_within_subset(
            source: TypekinWithinForm,
            target: TypekinWithinForm,
            min: TypekinWithinValue,
            max: TypekinWithinValue,
        ) -> TypekinWithin {
            if let Some(it @ _) = typekin_within_outside(source, min, max) {
                return TypekinWithin::Range(it.0, it.1);
            }
            let (source_modulus, source_pieces) = source;
            let (target_modulus, target_pieces) = target;
            let divisor = typekin_within_gcd(source_modulus, target_modulus);
            let step =
                match (source_modulus / divisor).checked_mul(target_modulus) {
                    Some(it @ _) => it,
                    None => {
                        return TypekinWithin::Budget(u128::MAX);
                    }
                };
            let progressions = step / source_modulus;
            let walks =
                match progressions.checked_mul(source_pieces.len() as u128) {
                    Some(it @ _) => it,
                    None => {
                        return TypekinWithin::Budget(u128::MAX);
                    }
                };
            let steps = match walks.checked_mul(target_pieces.len() as u128 + 1)
            {
                Some(it @ _) => it,
                None => {
                    return TypekinWithin::Budget(u128::MAX);
                }
            };
            if steps > TYPEKIN_WITHIN_BUDGET {
                return TypekinWithin::Budget(steps);
            }
            let mut least = None;
            let mut index = 0;
            while index < source_pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) =
                    source_pieces[index];
                let mut offset = 0;
                while offset < progressions {
                    if let Some(point @ _) = typekin_within_walk(
                        (lo_negative, lo),
                        offset * source_modulus,
                        (hi_negative, hi),
                        step,
                        target,
                    ) {
                        least = typekin_within_least(least, point);
                    }
                    offset += 1;
                }
                index += 1;
            }
            return match least {
                Some(it @ _) => TypekinWithin::Domain(it.0, it.1),
                None => TypekinWithin::Proven,
            };
        }
        const fn typekin_within_walk(
            lo: TypekinWithinValue,
            offset: u128,
            end: TypekinWithinValue,
            step: u128,
            target: TypekinWithinForm,
        ) -> Option<TypekinWithinValue> {
            let mut point = match typekin_within_add(lo, offset) {
                Some(it @ _) => it,
                None => return None,
            };
            if typekin_within_less(end, point) {
                return None;
            }
            let (target_modulus, pieces) = target;
            let residue = typekin_within_residue(point, target_modulus);
            let mut index = 0;
            while index < pieces.len() && pieces[index].0 < residue {
                index += 1;
            }
            loop {
                while index < pieces.len()
                    && pieces[index].0 == residue
                    && typekin_within_less(
                        (pieces[index].3, pieces[index].4),
                        point,
                    )
                {
                    index += 1;
                }
                if index == pieces.len()
                    || pieces[index].0 != residue
                    || typekin_within_less(
                        point,
                        (pieces[index].1, pieces[index].2),
                    )
                {
                    return Some(point);
                }
                let gap = match typekin_within_gap(
                    point,
                    (pieces[index].3, pieces[index].4),
                ) {
                    Some(it @ _) => it,
                    None => {
                        return Some(point);
                    }
                };
                point = match typekin_within_jump(point, gap, step) {
                    Some(it @ _) => it,
                    None => {
                        return None;
                    }
                };
                if typekin_within_less(end, point) {
                    return None;
                }
            }
        }
        const fn typekin_within_residue(
            value: TypekinWithinValue,
            modulus: u128,
        ) -> u128 {
            let rest = value.1 % modulus;
            if value.0 && rest != 0 {
                return modulus - rest;
            }
            return rest;
        }
        const fn typekin_within_gcd(
            left: u128,
            right: u128,
        ) -> u128 {
            let (mut left, mut right) = (left, right);
            while right != 0 {
                let rest = left % right;
                left = right;
                right = rest;
            }
            return left;
        }
        const fn typekin_within_refute(
            head: &str,
            value: TypekinWithinValue,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push_value(value);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_refute_pair(
            head: &str,
            shape: (&str, &str, &str),
            pair: (
                TypekinWithinValue,
                Option<TypekinWithinValue>,
                TypekinWithinValue,
            ),
        ) -> ! {
            let (before, between, after) = shape;
            let (lhs, rhs, result) = pair;
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(before);
            text.push_value(lhs);
            if let Some(rhs @ _) = rhs {
                text.push(between);
                text.push_value(rhs);
            }
            text.push(after);
            text.push(" = ");
            text.push_value(result);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_explain(
            head: &str,
            reason: &str,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(reason);
            core::panic!("{}", text.as_str());
        }
        const _: () = <Byte>::TYPEKIN_WITHIN_PROOF_0;
        const _: () = <Byte>::TYPEKIN_WITHIN_PROOF_1;
        trait Seal {
            fn conv_byte(self) -> u16;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Byte
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_byte(self);
                return Byte::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Byte, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_byte(self);
                return Byte::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Byte {
            #[inline(always)]
            fn conv_byte(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for Byte {}
        impl Seal for Percent {
            #[inline(always)]
            fn conv_byte(self) -> u16 {
                return <Percent>::raw(self) as u16;
            }
        }
        impl Make for Percent {
            #[doc = " Cannot fail validation: every value of `Percent` lies in the domain of `Byte` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Byte {
                let raw = <Self as Seal>::conv_byte(self);
                return Byte::_within(raw);
            }
            #[doc = " Cannot fail validation: every value of `Percent` lies in the domain of `Byte` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Byte, u16> {
                let raw = <Self as Seal>::conv_byte(self);
                return Ok(Byte::_within(raw));
            }
        }
        impl Seal for Reading {
            #[inline(always)]
            fn conv_byte(self) -> u16 {
                return <Percent>::raw(<Self as Into<Percent>>::into(self))
                    as u16;
            }
        }
        impl Make for Reading {
            #[doc = " Cannot fail validation: `Reading` converts into `Percent`, and every value of it lies in the domain of `Byte` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Byte {
                let raw = <Self as Seal>::conv_byte(self);
                return Byte::_within(raw);
            }
            #[doc = " Cannot fail validation: `Reading` converts into `Percent`, and every value of it lies in the domain of `Byte` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Byte, u16> {
                let raw = <Self as Seal>::conv_byte(self);
                return Ok(Byte::_within(raw));
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_byte(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_byte(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u8 {
            #[doc = " Cannot fail validation: every value of `u8` lies in the domain of `Byte` (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Byte {
                let raw = <Self as Seal>::conv_byte(self);
                return Byte::_within(raw);
            }
            #[doc = " Cannot fail validation: every value of `u8` lies in the domain of `Byte` (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Byte, u16> {
                let raw = <Self as Seal>::conv_byte(self);
                return Ok(Byte::_within(raw));
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Byte,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Byte,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Byte {
            pub const BITS: u32 = u16::BITS;
        }
        impl Byte {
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
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value @ _) => Self::_make_proven(value),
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
                return Self::raw(self).abs_diff(Self::raw(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn rem_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).rem_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn div_euclid(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(
                    Self::raw(self).div_euclid(Self::raw(rhs)),
                );
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_div_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_div_euclid(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_rem_euclid(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Self::raw(self).checked_rem_euclid(Self::raw(rhs))
                {
                    Some(value @ _) => Self::_make_proven(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value @ _) => Self::_make_proven(value),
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
            pub const fn cast_signed(self) -> i16 {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_shr(rhs) {
                    Some(value @ _) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Byte {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Byte
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Byte, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0 as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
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
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u16>
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                if value <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                if value <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Byte: map result not in ..=255")
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            pub const DOMAIN: &'static str = "..=255";
            pub const MIN: Self =
                Self(match ByteStorage::typekin_store(u16::MIN) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Byte: value outside the stored range")
                    }
                });
            pub const MAX: Self = Self(match ByteStorage::typekin_store(255) {
                Some(value @ _) => value,
                None => {
                    core::panic!("Byte: value outside the stored range")
                }
            });
            #[doc = " The value clamped into the domain `..=255`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u16) -> Self {
                let raw = if raw > 255 { 255 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(match ByteStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Byte: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `..=255`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let raw = rounded as u16;
                let raw = if raw > 255 { 255 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(match ByteStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Byte: value outside the stored range")
                    }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return value <= 255;
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                if it <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u16) -> Self {
                if it <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Byte: value not in ..=255")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u16) -> Result<Self, u16> {
                if it <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match ByteStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Byte: value outside the stored range")
                    }
                });
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _within(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin within proof violated",
                );
                return Self(match ByteStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Byte: value outside the stored range")
                    }
                });
            }
            #[doc(hidden)]
            const TYPEKIN_WITHIN_PROOF_0: () = Self::within_check(
                <Percent>::WITHIN_TABLE,
                <Percent>::WITHIN_RAW.0,
                <Percent>::WITHIN_FORM,
                <Percent>::WITHIN_NO_FORM,
                (
                    "Percent not within Byte: value outside u16: ",
                    "Percent not within Byte: value not in ..=255: ",
                    "cannot prove Percent within Byte: ",
                    "cannot prove Percent within Byte: steps above the subdomain proof budget of 65536: ",
                ),
            );
            #[doc(hidden)]
            const TYPEKIN_WITHIN_PROOF_1: () = Self::within_check(
                <Percent>::WITHIN_TABLE,
                <Percent>::WITHIN_RAW.0,
                <Percent>::WITHIN_FORM,
                <Percent>::WITHIN_NO_FORM,
                (
                    "Reading via Percent not within Byte: value outside u16: ",
                    "Reading via Percent not within Byte: value not in ..=255: ",
                    "cannot prove Reading via Percent within Byte: ",
                    "cannot prove Reading via Percent within Byte: steps above the subdomain proof budget of 65536: ",
                ),
            );
            const fn within_check(
                table: Option<[bool; 256]>,
                signed: bool,
                source: Option<(u128, &[(u128, bool, u128, bool, u128)])>,
                why: &str,
                heads: (&str, &str, &str, &str),
            ) {
                let (range, domain, cannot, budget) = heads;
                if let Some(table @ _) = table {
                    let signed: bool = signed;
                    let mut index = 0usize;
                    while index < 256 {
                        if table[index] {
                            let raw: i16 = if signed {
                                index as i16 - 128
                            }
                            else {
                                index as i16
                            };
                            let counterexample =
                                (raw < 0, raw.unsigned_abs() as u128);
                            if raw < 0 || raw > 255 {
                                typekin_within_refute(range, counterexample);
                            }
                            let value = raw as u16;
                            if !Self::is_valid(value) {
                                typekin_within_refute(domain, counterexample);
                            }
                        }
                        index += 1;
                    }
                }
                else {
                    match source {
                        Some(source @ _) => {
                            match typekin_within_subset(
                                source,
                                (
                                    1u128,
                                    &[(0u128, false, 0u128, false, 255u128)],
                                ),
                                (false, 0u128),
                                (false, u16::MAX as u128),
                            ) {
                                TypekinWithin::Proven => {}
                                TypekinWithin::Range(
                                    negative @ _,
                                    magnitude @ _,
                                ) => typekin_within_refute(
                                    range,
                                    (negative, magnitude),
                                ),
                                TypekinWithin::Domain(
                                    negative @ _,
                                    magnitude @ _,
                                ) => typekin_within_refute(
                                    domain,
                                    (negative, magnitude),
                                ),
                                TypekinWithin::Budget(needed @ _) => {
                                    typekin_within_refute(
                                        budget,
                                        (false, needed),
                                    )
                                }
                            }
                        }
                        None => typekin_within_explain(cannot, why),
                    }
                }
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 255u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u16) -> Option<Self> {
                if value <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u16) -> Self {
                if value <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(value) {
                        return Self(value);
                    }
                }
                core::panic!("Byte: operation result not in ..=255")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                if value <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u16) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Byte {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl core::str::FromStr for Byte {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value <= 255 {
                    if let Some(value @ _) = ByteStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Byte> for usize {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_usize(value);
            }
        }
        impl From<Byte> for isize {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_isize(value);
            }
        }
        impl From<Byte> for u8 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_u8(value);
            }
        }
        impl From<Byte> for u16 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_u16(value);
            }
        }
        impl From<Byte> for u32 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_u32(value);
            }
        }
        impl From<Byte> for u64 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_u64(value);
            }
        }
        impl From<Byte> for u128 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_u128(value);
            }
        }
        impl From<Byte> for i16 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_i16(value);
            }
        }
        impl From<Byte> for i32 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_i32(value);
            }
        }
        impl From<Byte> for i64 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_i64(value);
            }
        }
        impl From<Byte> for i128 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_i128(value);
            }
        }
        impl From<Byte> for f32 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_f32(value);
            }
        }
        impl From<Byte> for f64 {
            #[inline(always)]
            fn from(value: Byte) -> Self {
                return <Byte>::into_f64(value);
            }
        }
        impl TryFrom<Byte> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Byte) -> Result<Self, Self::Error> {
                return <Byte>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Byte {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Byte").field(&(self.0 as u16)).finish();
            }
        }
        impl core::hash::Hash for Byte {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u16), state);
            }
        }
        impl Eq for Byte {}
        impl Ord for Byte {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Byte::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Byte> for Byte {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs + rhs;
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Byte::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u16> for Byte {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = lhs - rhs;
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Byte> for Byte {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs - rhs;
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u16> for Byte {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Byte::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Byte> for Byte {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs * rhs;
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Byte::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u16> for Byte {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Byte {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = lhs / rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Byte> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs / rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u16> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Byte {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = lhs % rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Byte> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs % rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u16> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Byte {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = lhs & rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Byte> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs & rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u16> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Byte {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = lhs | rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Byte> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs | rhs;
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Byte::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u16> for Byte {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Byte {
            type Output = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Byte,
                rhs: Byte,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                let value = lhs ^ rhs;
                let value = Byte::_proven(value);
                return value;
            }
            type Value = Byte;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Byte,
                rhs: Byte,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Byte::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Byte::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Byte> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Byte,
            ) -> Self::Output {
                return <Byte as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Byte> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Byte,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Byte,
                rhs: T,
            ) -> Self::Output {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                let value = lhs ^ rhs;
                let value = Byte::_or_panic(value);
                return value;
            }
            type Value = Byte;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Byte,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Byte::raw(lhs);
                let rhs = Seal::conv_byte(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Byte::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u16> for Byte {
            type Output = Byte;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u16> for Byte {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Byte {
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
        impl core::ops::ShlAssign<u32> for Byte {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Byte {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_proven(value);
            }
        }
        impl core::ops::ShrAssign<u32> for Byte {
            #[doc = " Cannot fail validation: every result lies in the domain `..=255` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Byte {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Byte {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Byte {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Byte {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Byte {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Byte
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_byte(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Byte
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_byte(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as Seal>::conv_byte(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as Seal>::conv_byte(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as Seal>::conv_byte(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as Seal>::conv_byte(*rhs);
            }
        }
        impl PartialOrd for Byte {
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
pub use byte::Byte;
#[allow(unused_imports)]
pub use byte::byte;

#[doc(hidden)]
mod positive {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `1..`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as `NonZeroU16`: the bit pattern 0 is invalid, and every read assumes `1..=65535` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub struct Positive(core::num::NonZeroU16);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_positive_2c3396b51c43c3bf {
        (const $value: expr) => {
            const {
                match Positive::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_2c3396b51c43c3bf();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Positive: literal not in 1..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_2C3396B51C43C3BF: Positive =
                match Positive::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_2c3396b51c43c3bf();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Positive: literal not in 1..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_2C3396B51C43C3BF
        }};
    }
    #[doc = " Builds a [`Positive`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `positive!(value)` uses a `const` item, checked by `cargo check`; `positive!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_positive_2c3396b51c43c3bf as positive;
    impl Positive {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_2c3396b51c43c3bf(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        if !(size_of::<Positive>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Positive>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        type TypekinWithinValue = (bool, u128);
        type TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type TypekinWithinForm<'a> = (u128, &'a [TypekinWithinPiece]);
        type TypekinWithinPair = (
            TypekinWithinValue,
            Option<TypekinWithinValue>,
            TypekinWithinValue,
        );
        struct TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                text: &str,
            ) {
                let bytes = text.as_bytes();
                let mut index = 0;
                while index < bytes.len() {
                    let lead = bytes[index];
                    let width = if lead < 0x80 {
                        1
                    }
                    else if lead >= 0xf0 {
                        4
                    }
                    else if lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + width > self.bytes.len() {
                        return;
                    }
                    let mut offset = 0;
                    while offset < width {
                        self.bytes[self.len] = bytes[index + offset];
                        self.len += 1;
                        offset += 1;
                    }
                    index += width;
                }
            }
            const fn push_value(
                &mut self,
                value: TypekinWithinValue,
            ) {
                if value.0 {
                    self.push("-");
                }
                let mut digits = [0u8; 39];
                let mut count = 0;
                let mut rest = value.1;
                loop {
                    digits[count] = b'0' + (rest % 10) as u8;
                    count += 1;
                    rest /= 10;
                    if rest == 0 {
                        break;
                    }
                }
                while count > 0 && self.len < self.bytes.len() {
                    count -= 1;
                    self.bytes[self.len] = digits[count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(text) {
                    Ok(it @ _) => it,
                    Err(_) => "",
                };
            }
        }
        const fn typekin_within_outside(
            form: TypekinWithinForm,
            min: TypekinWithinValue,
            max: TypekinWithinValue,
        ) -> Option<TypekinWithinValue> {
            let (modulus, pieces) = form;
            let mut least = None;
            let mut index = 0;
            while index < pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) = pieces[index];
                let (lo, hi) = ((lo_negative, lo), (hi_negative, hi));
                if typekin_within_less(lo, min) {
                    least = typekin_within_least(least, lo);
                }
                else if typekin_within_less(max, hi) {
                    let past = match typekin_within_after(lo, max, modulus) {
                        Some(it @ _) => it,
                        None => hi,
                    };
                    least = typekin_within_least(least, past);
                }
                index += 1;
            }
            return least;
        }
        const fn typekin_within_after(
            start: TypekinWithinValue,
            bound: TypekinWithinValue,
            step: u128,
        ) -> Option<TypekinWithinValue> {
            if typekin_within_less(bound, start) {
                return Some(start);
            }
            return match typekin_within_gap(start, bound) {
                Some(gap @ _) => typekin_within_jump(start, gap, step),
                None => None,
            };
        }
        const fn typekin_within_jump(
            start: TypekinWithinValue,
            gap: u128,
            step: u128,
        ) -> Option<TypekinWithinValue> {
            let jumps = match (gap / step).checked_add(1) {
                Some(it @ _) => it,
                None => return None,
            };
            return match jumps.checked_mul(step) {
                Some(jump @ _) => typekin_within_add(start, jump),
                None => None,
            };
        }
        const fn typekin_within_least(
            least: Option<TypekinWithinValue>,
            value: TypekinWithinValue,
        ) -> Option<TypekinWithinValue> {
            return match least {
                Some(it) if !typekin_within_less(value, it) => Some(it),
                _ => Some(value),
            };
        }
        const fn typekin_within_less(
            left: TypekinWithinValue,
            right: TypekinWithinValue,
        ) -> bool {
            return match (left.0, right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => left.1 < right.1,
                (true, true) => left.1 > right.1,
            };
        }
        const fn typekin_within_add(
            value: TypekinWithinValue,
            delta: u128,
        ) -> Option<TypekinWithinValue> {
            if !value.0 {
                return match value.1.checked_add(delta) {
                    Some(it @ _) => Some((false, it)),
                    None => None,
                };
            }
            if delta >= value.1 {
                return Some((false, delta - value.1));
            }
            return Some((true, value.1 - delta));
        }
        const fn typekin_within_gap(
            lo: TypekinWithinValue,
            hi: TypekinWithinValue,
        ) -> Option<u128> {
            return match (lo.0, hi.0) {
                (false, false) => hi.1.checked_sub(lo.1),
                (true, true) => lo.1.checked_sub(hi.1),
                (true, false) => lo.1.checked_add(hi.1),
                (false, true) => None,
            };
        }
        enum TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        const TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        const fn typekin_within_subset(
            source: TypekinWithinForm,
            target: TypekinWithinForm,
            min: TypekinWithinValue,
            max: TypekinWithinValue,
        ) -> TypekinWithin {
            if let Some(it @ _) = typekin_within_outside(source, min, max) {
                return TypekinWithin::Range(it.0, it.1);
            }
            let (source_modulus, source_pieces) = source;
            let (target_modulus, target_pieces) = target;
            let divisor = typekin_within_gcd(source_modulus, target_modulus);
            let step =
                match (source_modulus / divisor).checked_mul(target_modulus) {
                    Some(it @ _) => it,
                    None => {
                        return TypekinWithin::Budget(u128::MAX);
                    }
                };
            let progressions = step / source_modulus;
            let walks =
                match progressions.checked_mul(source_pieces.len() as u128) {
                    Some(it @ _) => it,
                    None => {
                        return TypekinWithin::Budget(u128::MAX);
                    }
                };
            let steps = match walks.checked_mul(target_pieces.len() as u128 + 1)
            {
                Some(it @ _) => it,
                None => {
                    return TypekinWithin::Budget(u128::MAX);
                }
            };
            if steps > TYPEKIN_WITHIN_BUDGET {
                return TypekinWithin::Budget(steps);
            }
            let mut least = None;
            let mut index = 0;
            while index < source_pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) =
                    source_pieces[index];
                let mut offset = 0;
                while offset < progressions {
                    if let Some(point @ _) = typekin_within_walk(
                        (lo_negative, lo),
                        offset * source_modulus,
                        (hi_negative, hi),
                        step,
                        target,
                    ) {
                        least = typekin_within_least(least, point);
                    }
                    offset += 1;
                }
                index += 1;
            }
            return match least {
                Some(it @ _) => TypekinWithin::Domain(it.0, it.1),
                None => TypekinWithin::Proven,
            };
        }
        const fn typekin_within_walk(
            lo: TypekinWithinValue,
            offset: u128,
            end: TypekinWithinValue,
            step: u128,
            target: TypekinWithinForm,
        ) -> Option<TypekinWithinValue> {
            let mut point = match typekin_within_add(lo, offset) {
                Some(it @ _) => it,
                None => return None,
            };
            if typekin_within_less(end, point) {
                return None;
            }
            let (target_modulus, pieces) = target;
            let residue = typekin_within_residue(point, target_modulus);
            let mut index = 0;
            while index < pieces.len() && pieces[index].0 < residue {
                index += 1;
            }
            loop {
                while index < pieces.len()
                    && pieces[index].0 == residue
                    && typekin_within_less(
                        (pieces[index].3, pieces[index].4),
                        point,
                    )
                {
                    index += 1;
                }
                if index == pieces.len()
                    || pieces[index].0 != residue
                    || typekin_within_less(
                        point,
                        (pieces[index].1, pieces[index].2),
                    )
                {
                    return Some(point);
                }
                let gap = match typekin_within_gap(
                    point,
                    (pieces[index].3, pieces[index].4),
                ) {
                    Some(it @ _) => it,
                    None => {
                        return Some(point);
                    }
                };
                point = match typekin_within_jump(point, gap, step) {
                    Some(it @ _) => it,
                    None => {
                        return None;
                    }
                };
                if typekin_within_less(end, point) {
                    return None;
                }
            }
        }
        const fn typekin_within_residue(
            value: TypekinWithinValue,
            modulus: u128,
        ) -> u128 {
            let rest = value.1 % modulus;
            if value.0 && rest != 0 {
                return modulus - rest;
            }
            return rest;
        }
        const fn typekin_within_gcd(
            left: u128,
            right: u128,
        ) -> u128 {
            let (mut left, mut right) = (left, right);
            while right != 0 {
                let rest = left % right;
                left = right;
                right = rest;
            }
            return left;
        }
        const fn typekin_within_refute(
            head: &str,
            value: TypekinWithinValue,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push_value(value);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_refute_pair(
            head: &str,
            shape: (&str, &str, &str),
            pair: (
                TypekinWithinValue,
                Option<TypekinWithinValue>,
                TypekinWithinValue,
            ),
        ) -> ! {
            let (before, between, after) = shape;
            let (lhs, rhs, result) = pair;
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(before);
            text.push_value(lhs);
            if let Some(rhs @ _) = rhs {
                text.push(between);
                text.push_value(rhs);
            }
            text.push(after);
            text.push(" = ");
            text.push_value(result);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_explain(
            head: &str,
            reason: &str,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(reason);
            core::panic!("{}", text.as_str());
        }
        const _: () = <Positive>::TYPEKIN_WITHIN_PROOF_0;
        trait Seal {
            fn conv_positive(self) -> u16;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Positive
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_positive(self);
                return Positive::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Positive, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_positive(self);
                return Positive::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Positive {
            #[inline(always)]
            fn conv_positive(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Seal for Port {
            #[inline(always)]
            fn conv_positive(self) -> u16 {
                return <Port>::raw(self) as u16;
            }
        }
        impl Make for Port {
            #[doc = " Cannot fail validation: every value of `Port` lies in the domain of `Positive` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Positive {
                let raw = <Self as Seal>::conv_positive(self);
                return Positive::_within(raw);
            }
            #[doc = " Cannot fail validation: every value of `Port` lies in the domain of `Positive` (proven by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Positive, u16> {
                let raw = <Self as Seal>::conv_positive(self);
                return Ok(Positive::_within(raw));
            }
        }
        impl Make for Positive {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_positive(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Positive,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Positive,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Positive {
            pub const BITS: u32 = u16::BITS;
        }
        impl Positive {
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
            pub const fn to_be_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<u16>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<u16>()] {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u16::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u16>()]) -> Self {
                return Self::_result_or_panic(u16::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub const fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value @ _) => Self::_make_proven(value),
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
            pub const fn cast_signed(self) -> i16 {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Positive {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Positive
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<Positive, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 65535);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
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
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u16>
            where
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return if value >= 1 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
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
                F: FnOnce(u16) -> u16,
            {
                let value = function(Self::raw(self));
                return if value >= 1 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Positive: map result not in 1..")
                };
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            #[cfg(target_pointer_width = "16")]
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u16;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            pub const DOMAIN: &'static str = "1..";
            pub const MIN: Self = Self({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Positive: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            pub const MAX: Self = Self({
                let value = u16::MAX;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Positive: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            #[doc = " The value clamped into the domain `1..`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u16) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Positive: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let raw = rounded as u16;
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Positive: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return value >= 1;
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if it >= 1 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u16) -> Self {
                return if it >= 1 {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Positive: value not in 1..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u16) -> Result<Self, u16> {
                return if it >= 1 {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Positive: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _within(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin within proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Positive: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
                });
            }
            #[doc(hidden)]
            const TYPEKIN_WITHIN_PROOF_0: () = Self::within_check(
                <Port>::WITHIN_TABLE,
                <Port>::WITHIN_RAW.0,
                <Port>::WITHIN_FORM,
                <Port>::WITHIN_NO_FORM,
                (
                    "Port not within Positive: value outside u16: ",
                    "Port not within Positive: value not in 1..: ",
                    "cannot prove Port within Positive: ",
                    "cannot prove Port within Positive: steps above the subdomain proof budget of 65536: ",
                ),
            );
            const fn within_check(
                table: Option<[bool; 256]>,
                signed: bool,
                source: Option<(u128, &[(u128, bool, u128, bool, u128)])>,
                why: &str,
                heads: (&str, &str, &str, &str),
            ) {
                let (range, domain, cannot, budget) = heads;
                if let Some(table @ _) = table {
                    let signed: bool = signed;
                    let mut index = 0usize;
                    while index < 256 {
                        if table[index] {
                            let raw: i16 = if signed {
                                index as i16 - 128
                            }
                            else {
                                index as i16
                            };
                            let counterexample =
                                (raw < 0, raw.unsigned_abs() as u128);
                            if raw < 0 || raw > 255 {
                                typekin_within_refute(range, counterexample);
                            }
                            let value = raw as u16;
                            if !Self::is_valid(value) {
                                typekin_within_refute(domain, counterexample);
                            }
                        }
                        index += 1;
                    }
                }
                else {
                    match source {
                        Some(source @ _) => {
                            match typekin_within_subset(
                                source,
                                (
                                    1u128,
                                    &[(0u128, false, 1u128, false, 65535u128)],
                                ),
                                (false, 0u128),
                                (false, u16::MAX as u128),
                            ) {
                                TypekinWithin::Proven => {}
                                TypekinWithin::Range(
                                    negative @ _,
                                    magnitude @ _,
                                ) => typekin_within_refute(
                                    range,
                                    (negative, magnitude),
                                ),
                                TypekinWithin::Domain(
                                    negative @ _,
                                    magnitude @ _,
                                ) => typekin_within_refute(
                                    domain,
                                    (negative, magnitude),
                                ),
                                TypekinWithin::Budget(needed @ _) => {
                                    typekin_within_refute(
                                        budget,
                                        (false, needed),
                                    )
                                }
                            }
                        }
                        None => typekin_within_explain(cannot, why),
                    }
                }
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 65535u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u16) -> Option<Self> {
                return if value >= 1 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u16) -> Self {
                return if value >= 1 {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Positive: operation result not in 1..")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return if value >= 1 {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u16) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Positive {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u16) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u16) as u16;
            }
        }
        impl AsRef<u16> for Positive {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return {
                    let non_zero: &core::num::NonZeroU16 = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<u16>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
            }
        }
        impl core::str::FromStr for Positive {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value >= 1 {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Positive: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Positive> for usize {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Positive> for isize {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_isize(value);
            }
        }
        impl From<Positive> for u16 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_u16(value);
            }
        }
        impl From<Positive> for u32 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_u32(value);
            }
        }
        impl From<Positive> for u64 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_u64(value);
            }
        }
        impl From<Positive> for u128 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_u128(value);
            }
        }
        impl From<Positive> for i32 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_i32(value);
            }
        }
        impl From<Positive> for i64 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_i64(value);
            }
        }
        impl From<Positive> for i128 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_i128(value);
            }
        }
        impl From<Positive> for f32 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_f32(value);
            }
        }
        impl From<Positive> for f64 {
            #[inline(always)]
            fn from(value: Positive) -> Self {
                return <Positive>::into_f64(value);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Positive> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Positive) -> Result<Self, Self::Error> {
                return <Positive>::try_into_isize(value);
            }
        }
        impl TryFrom<Positive> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Positive) -> Result<Self, Self::Error> {
                return <Positive>::try_into_u8(value);
            }
        }
        impl TryFrom<Positive> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Positive) -> Result<Self, Self::Error> {
                return <Positive>::try_into_i8(value);
            }
        }
        impl TryFrom<Positive> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Positive) -> Result<Self, Self::Error> {
                return <Positive>::try_into_i16(value);
            }
        }
        impl core::fmt::Debug for Positive {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Positive")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 65535);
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
        impl core::hash::Hash for Positive {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 65535);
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
        impl Eq for Positive {}
        impl Ord for Positive {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs + rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Positive::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs + rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Positive::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs - rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs - rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs * rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Positive::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs * rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs / rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs / rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs % rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs % rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs & rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs & rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Positive {
            type Output = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs | rhs;
                let value = Positive::_proven(value);
                return value;
            }
            type Value = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Positive::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Positive> for Positive {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs | rhs;
                let value = Positive::_proven(value);
                return value;
            }
            type Value = Positive;
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Positive::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u16> for Positive {
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Positive,
                rhs: Positive,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                let value = lhs ^ rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Positive,
                rhs: Positive,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Positive::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Positive> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Positive,
            ) -> Self::Output {
                return <Positive as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Positive> for Positive {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Positive,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Positive,
                rhs: T,
            ) -> Self::Output {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                let value = lhs ^ rhs;
                let value = Positive::_or_panic(value);
                return value;
            }
            type Value = Positive;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Positive,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Positive::raw(lhs);
                let rhs = Seal::conv_positive(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Positive::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u16> for Positive {
            type Output = Positive;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u16> for Positive {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u16,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Positive {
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
        impl core::ops::ShlAssign<u32> for Positive {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Positive {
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
        impl core::ops::ShrAssign<u32> for Positive {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Positive {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Positive {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Positive {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Positive {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Positive {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Positive
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_positive(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Positive
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_positive(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as Seal>::conv_positive(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as Seal>::conv_positive(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as Seal>::conv_positive(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as Seal>::conv_positive(*rhs);
            }
        }
        impl PartialOrd for Positive {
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
pub use positive::Positive;
#[allow(unused_imports)]
pub use positive::positive;

#[doc(hidden)]
mod score {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `1..=100`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as a `#[repr(u8)]` enum over `1..=100`: only the bit patterns of `1..=100` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub struct Score(ScoreStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum ScoreStorage {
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
        V11 = 11,
        V12 = 12,
        V13 = 13,
        V14 = 14,
        V15 = 15,
        V16 = 16,
        V17 = 17,
        V18 = 18,
        V19 = 19,
        V20 = 20,
        V21 = 21,
        V22 = 22,
        V23 = 23,
        V24 = 24,
        V25 = 25,
        V26 = 26,
        V27 = 27,
        V28 = 28,
        V29 = 29,
        V30 = 30,
        V31 = 31,
        V32 = 32,
        V33 = 33,
        V34 = 34,
        V35 = 35,
        V36 = 36,
        V37 = 37,
        V38 = 38,
        V39 = 39,
        V40 = 40,
        V41 = 41,
        V42 = 42,
        V43 = 43,
        V44 = 44,
        V45 = 45,
        V46 = 46,
        V47 = 47,
        V48 = 48,
        V49 = 49,
        V50 = 50,
        V51 = 51,
        V52 = 52,
        V53 = 53,
        V54 = 54,
        V55 = 55,
        V56 = 56,
        V57 = 57,
        V58 = 58,
        V59 = 59,
        V60 = 60,
        V61 = 61,
        V62 = 62,
        V63 = 63,
        V64 = 64,
        V65 = 65,
        V66 = 66,
        V67 = 67,
        V68 = 68,
        V69 = 69,
        V70 = 70,
        V71 = 71,
        V72 = 72,
        V73 = 73,
        V74 = 74,
        V75 = 75,
        V76 = 76,
        V77 = 77,
        V78 = 78,
        V79 = 79,
        V80 = 80,
        V81 = 81,
        V82 = 82,
        V83 = 83,
        V84 = 84,
        V85 = 85,
        V86 = 86,
        V87 = 87,
        V88 = 88,
        V89 = 89,
        V90 = 90,
        V91 = 91,
        V92 = 92,
        V93 = 93,
        V94 = 94,
        V95 = 95,
        V96 = 96,
        V97 = 97,
        V98 = 98,
        V99 = 99,
        V100 = 100,
    }
    impl ScoreStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn typekin_store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_score_5b191765111f64c6 {
        (const $value: expr) => {
            const {
                match Score::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_5b191765111f64c6();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Score: literal not in 1..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_5B191765111F64C6: Score =
                match Score::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_5b191765111f64c6();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Score: literal not in 1..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_5B191765111F64C6
        }};
    }
    #[doc = " Builds a [`Score`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `score!(value)` uses a `const` item, checked by `cargo check`; `score!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_score_5b191765111f64c6 as score;
    impl Score {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_5b191765111f64c6(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        if !(size_of::<Score>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Score>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        type TypekinWithinValue = (bool, u128);
        type TypekinWithinPiece = (u128, bool, u128, bool, u128);
        type TypekinWithinForm<'a> = (u128, &'a [TypekinWithinPiece]);
        type TypekinWithinPair = (
            TypekinWithinValue,
            Option<TypekinWithinValue>,
            TypekinWithinValue,
        );
        struct TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl TypekinWithinText {
            const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            const fn push(
                &mut self,
                text: &str,
            ) {
                let bytes = text.as_bytes();
                let mut index = 0;
                while index < bytes.len() {
                    let lead = bytes[index];
                    let width = if lead < 0x80 {
                        1
                    }
                    else if lead >= 0xf0 {
                        4
                    }
                    else if lead >= 0xe0 {
                        3
                    }
                    else {
                        2
                    };
                    if self.len + width > self.bytes.len() {
                        return;
                    }
                    let mut offset = 0;
                    while offset < width {
                        self.bytes[self.len] = bytes[index + offset];
                        self.len += 1;
                        offset += 1;
                    }
                    index += width;
                }
            }
            const fn push_value(
                &mut self,
                value: TypekinWithinValue,
            ) {
                if value.0 {
                    self.push("-");
                }
                let mut digits = [0u8; 39];
                let mut count = 0;
                let mut rest = value.1;
                loop {
                    digits[count] = b'0' + (rest % 10) as u8;
                    count += 1;
                    rest /= 10;
                    if rest == 0 {
                        break;
                    }
                }
                while count > 0 && self.len < self.bytes.len() {
                    count -= 1;
                    self.bytes[self.len] = digits[count];
                    self.len += 1;
                }
            }
            const fn as_str(&self) -> &str {
                let (text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(text) {
                    Ok(it @ _) => it,
                    Err(_) => "",
                };
            }
        }
        const fn typekin_within_outside(
            form: TypekinWithinForm,
            min: TypekinWithinValue,
            max: TypekinWithinValue,
        ) -> Option<TypekinWithinValue> {
            let (modulus, pieces) = form;
            let mut least = None;
            let mut index = 0;
            while index < pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) = pieces[index];
                let (lo, hi) = ((lo_negative, lo), (hi_negative, hi));
                if typekin_within_less(lo, min) {
                    least = typekin_within_least(least, lo);
                }
                else if typekin_within_less(max, hi) {
                    let past = match typekin_within_after(lo, max, modulus) {
                        Some(it @ _) => it,
                        None => hi,
                    };
                    least = typekin_within_least(least, past);
                }
                index += 1;
            }
            return least;
        }
        const fn typekin_within_after(
            start: TypekinWithinValue,
            bound: TypekinWithinValue,
            step: u128,
        ) -> Option<TypekinWithinValue> {
            if typekin_within_less(bound, start) {
                return Some(start);
            }
            return match typekin_within_gap(start, bound) {
                Some(gap @ _) => typekin_within_jump(start, gap, step),
                None => None,
            };
        }
        const fn typekin_within_jump(
            start: TypekinWithinValue,
            gap: u128,
            step: u128,
        ) -> Option<TypekinWithinValue> {
            let jumps = match (gap / step).checked_add(1) {
                Some(it @ _) => it,
                None => return None,
            };
            return match jumps.checked_mul(step) {
                Some(jump @ _) => typekin_within_add(start, jump),
                None => None,
            };
        }
        const fn typekin_within_least(
            least: Option<TypekinWithinValue>,
            value: TypekinWithinValue,
        ) -> Option<TypekinWithinValue> {
            return match least {
                Some(it) if !typekin_within_less(value, it) => Some(it),
                _ => Some(value),
            };
        }
        const fn typekin_within_less(
            left: TypekinWithinValue,
            right: TypekinWithinValue,
        ) -> bool {
            return match (left.0, right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => left.1 < right.1,
                (true, true) => left.1 > right.1,
            };
        }
        const fn typekin_within_add(
            value: TypekinWithinValue,
            delta: u128,
        ) -> Option<TypekinWithinValue> {
            if !value.0 {
                return match value.1.checked_add(delta) {
                    Some(it @ _) => Some((false, it)),
                    None => None,
                };
            }
            if delta >= value.1 {
                return Some((false, delta - value.1));
            }
            return Some((true, value.1 - delta));
        }
        const fn typekin_within_gap(
            lo: TypekinWithinValue,
            hi: TypekinWithinValue,
        ) -> Option<u128> {
            return match (lo.0, hi.0) {
                (false, false) => hi.1.checked_sub(lo.1),
                (true, true) => lo.1.checked_sub(hi.1),
                (true, false) => lo.1.checked_add(hi.1),
                (false, true) => None,
            };
        }
        enum TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        const TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        const fn typekin_within_subset(
            source: TypekinWithinForm,
            target: TypekinWithinForm,
            min: TypekinWithinValue,
            max: TypekinWithinValue,
        ) -> TypekinWithin {
            if let Some(it @ _) = typekin_within_outside(source, min, max) {
                return TypekinWithin::Range(it.0, it.1);
            }
            let (source_modulus, source_pieces) = source;
            let (target_modulus, target_pieces) = target;
            let divisor = typekin_within_gcd(source_modulus, target_modulus);
            let step =
                match (source_modulus / divisor).checked_mul(target_modulus) {
                    Some(it @ _) => it,
                    None => {
                        return TypekinWithin::Budget(u128::MAX);
                    }
                };
            let progressions = step / source_modulus;
            let walks =
                match progressions.checked_mul(source_pieces.len() as u128) {
                    Some(it @ _) => it,
                    None => {
                        return TypekinWithin::Budget(u128::MAX);
                    }
                };
            let steps = match walks.checked_mul(target_pieces.len() as u128 + 1)
            {
                Some(it @ _) => it,
                None => {
                    return TypekinWithin::Budget(u128::MAX);
                }
            };
            if steps > TYPEKIN_WITHIN_BUDGET {
                return TypekinWithin::Budget(steps);
            }
            let mut least = None;
            let mut index = 0;
            while index < source_pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) =
                    source_pieces[index];
                let mut offset = 0;
                while offset < progressions {
                    if let Some(point @ _) = typekin_within_walk(
                        (lo_negative, lo),
                        offset * source_modulus,
                        (hi_negative, hi),
                        step,
                        target,
                    ) {
                        least = typekin_within_least(least, point);
                    }
                    offset += 1;
                }
                index += 1;
            }
            return match least {
                Some(it @ _) => TypekinWithin::Domain(it.0, it.1),
                None => TypekinWithin::Proven,
            };
        }
        const fn typekin_within_walk(
            lo: TypekinWithinValue,
            offset: u128,
            end: TypekinWithinValue,
            step: u128,
            target: TypekinWithinForm,
        ) -> Option<TypekinWithinValue> {
            let mut point = match typekin_within_add(lo, offset) {
                Some(it @ _) => it,
                None => return None,
            };
            if typekin_within_less(end, point) {
                return None;
            }
            let (target_modulus, pieces) = target;
            let residue = typekin_within_residue(point, target_modulus);
            let mut index = 0;
            while index < pieces.len() && pieces[index].0 < residue {
                index += 1;
            }
            loop {
                while index < pieces.len()
                    && pieces[index].0 == residue
                    && typekin_within_less(
                        (pieces[index].3, pieces[index].4),
                        point,
                    )
                {
                    index += 1;
                }
                if index == pieces.len()
                    || pieces[index].0 != residue
                    || typekin_within_less(
                        point,
                        (pieces[index].1, pieces[index].2),
                    )
                {
                    return Some(point);
                }
                let gap = match typekin_within_gap(
                    point,
                    (pieces[index].3, pieces[index].4),
                ) {
                    Some(it @ _) => it,
                    None => {
                        return Some(point);
                    }
                };
                point = match typekin_within_jump(point, gap, step) {
                    Some(it @ _) => it,
                    None => {
                        return None;
                    }
                };
                if typekin_within_less(end, point) {
                    return None;
                }
            }
        }
        const fn typekin_within_residue(
            value: TypekinWithinValue,
            modulus: u128,
        ) -> u128 {
            let rest = value.1 % modulus;
            if value.0 && rest != 0 {
                return modulus - rest;
            }
            return rest;
        }
        const fn typekin_within_gcd(
            left: u128,
            right: u128,
        ) -> u128 {
            let (mut left, mut right) = (left, right);
            while right != 0 {
                let rest = left % right;
                left = right;
                right = rest;
            }
            return left;
        }
        const fn typekin_within_refute(
            head: &str,
            value: TypekinWithinValue,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push_value(value);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_refute_pair(
            head: &str,
            shape: (&str, &str, &str),
            pair: (
                TypekinWithinValue,
                Option<TypekinWithinValue>,
                TypekinWithinValue,
            ),
        ) -> ! {
            let (before, between, after) = shape;
            let (lhs, rhs, result) = pair;
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(before);
            text.push_value(lhs);
            if let Some(rhs @ _) = rhs {
                text.push(between);
                text.push_value(rhs);
            }
            text.push(after);
            text.push(" = ");
            text.push_value(result);
            core::panic!("{}", text.as_str());
        }
        const fn typekin_within_explain(
            head: &str,
            reason: &str,
        ) -> ! {
            let mut text = TypekinWithinText::new();
            text.push(head);
            text.push(reason);
            core::panic!("{}", text.as_str());
        }
        const _: &[bool] = <Score>::TYPEKIN_IMPLIED_0;
        trait Seal {
            fn conv_score(self) -> u8;
        }
        trait _Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Score
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_score(self);
                return Score::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Score, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_score(self);
                return Score::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Score {
            #[inline(always)]
            fn conv_score(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Seal for Percent {
            #[inline(always)]
            fn conv_score(self) -> u8 {
                return <Percent>::raw(self) as u8;
            }
        }
        impl _Make for Percent {
            #[doc = " Skips each check of `Score` that the domain of `Percent` implies (decided by rustc at compile time)."]
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Score {
                let wide = <Percent>::raw(self);
                let raw = wide as u8;
                if !if <Percent>::WITHIN_RAW.0 && (wide as i128) < 0 {
                    false
                }
                else {
                    wide as u128 <= u8::MAX as u128
                } {
                    core::panic!("Score: value not in 1..=100")
                }
                return Score::_typekin_0(raw);
            }
            #[doc = " Skips each check of `Score` that the domain of `Percent` implies (decided by rustc at compile time)."]
            #[inline(always)]
            fn try_make(self) -> Result<Score, u8> {
                let wide = <Percent>::raw(self);
                let raw = wide as u8;
                if !if <Percent>::WITHIN_RAW.0 && (wide as i128) < 0 {
                    false
                }
                else {
                    wide as u128 <= u8::MAX as u128
                } {
                    return Err(raw);
                }
                return Score::_typekin_try_0(raw);
            }
        }
        impl _Make for Score {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_score(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Math for u8 {}
        impl Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Score,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Score,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Score {
            pub const BITS: u32 = u8::BITS;
        }
        impl Score {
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
            pub const fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(bytes));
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_midpoint(
                self,
                rhs: Self,
            ) -> Option<Self> {
                return match Some(Self::raw(self).midpoint(Self::raw(rhs))) {
                    Some(value @ _) => Self::_make_proven(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_bitand<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitAndRhs>::Value>
            where
                T: BitAndRhs,
            {
                return <T as BitAndRhs>::checked_bitand(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitOrRhs>::Value>
            where
                T: BitOrRhs,
            {
                return <T as BitOrRhs>::checked_bitor(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_bitxor<T>(
                self,
                rhs: T,
            ) -> Option<<T as BitXorRhs>::Value>
            where
                T: BitXorRhs,
            {
                return <T as BitXorRhs>::checked_bitxor(self, rhs);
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Score {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Score
            where
                T: _Make,
            {
                return <T as _Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Score, u8>
            where
                T: _Make,
            {
                return <T as _Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u8(self) -> u8 {
                return Self::raw(self) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u16(self) -> u16 {
                return Self::raw(self) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u32(self) -> u32 {
                return Self::raw(self) as u32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u64(self) -> u64 {
                return Self::raw(self) as u64;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_u128(self) -> u128 {
                return Self::raw(self) as u128;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i8(self) -> i8 {
                return Self::raw(self) as i8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i16(self) -> i16 {
                return Self::raw(self) as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_i32(self) -> i32 {
                return Self::raw(self) as i32;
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
            #[must_use]
            #[inline(always)]
            pub const fn into_f32(self) -> f32 {
                return Self::raw(self) as f32;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_f64(self) -> f64 {
                return Self::raw(self) as f64;
            }
            #[inline(always)]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if (value >= 1) & (value <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<F>(
                self,
                function: F,
            ) -> Self
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if (value >= 1) & (value <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("Score: map result not in 1..=100")
            }
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                return Ok(Self::raw(self) as u8);
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                return Ok(Self::raw(self) as u16);
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                return Ok(Self::raw(self) as u32);
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                return Ok(Self::raw(self) as u64);
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                return Ok(Self::raw(self) as u128);
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                return Ok(Self::raw(self) as i16);
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                return Ok(Self::raw(self) as i32);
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
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                return Ok(Self::raw(self) as f32);
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                return Ok(Self::raw(self) as f64);
            }
            pub const DOMAIN: &'static str = "1..=100";
            pub const MIN: Self = Self(match ScoreStorage::typekin_store(1) {
                Some(value @ _) => value,
                None => {
                    core::panic!("Score: value outside the stored range")
                }
            });
            pub const MAX: Self =
                Self(match ScoreStorage::typekin_store(100) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Score: value outside the stored range")
                    }
                });
            #[doc = " The value clamped into the domain `1..=100`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 100 {
                    100
                }
                else {
                    raw
                };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(match ScoreStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Score: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..=100`; `None` only for NaN, and the infinities clamp to the ends."]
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
                else if raw > 100 {
                    100
                }
                else {
                    raw
                };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(match ScoreStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Score: value outside the stored range")
                    }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 100);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if (it >= 1) & (it <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Score: value not in 1..=100")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match ScoreStorage::typekin_store(raw) {
                    Some(value @ _) => value,
                    None => {
                        core::panic!("Score: value outside the stored range")
                    }
                });
            }
            const TYPEKIN_IMPLIED_0: &'static [bool] = &{
                let mut implied = [false; 1usize];
                match <Percent>::WITHIN_TABLE {
                    Some(table @ _) => {
                        implied[0usize] = true;
                        let signed: bool = <Percent>::WITHIN_RAW.0;
                        let mut index = 0usize;
                        while index < 256 {
                            if table[index] {
                                let raw: i16 = if signed {
                                    index as i16 - 128
                                }
                                else {
                                    index as i16
                                };
                                if raw >= 0 && raw <= 255 {
                                    let value = raw as u8;
                                    if !((value >= 1) & (value <= 100)) {
                                        implied[0usize] = false;
                                    }
                                }
                            }
                            index += 1;
                        }
                    }
                    None => match <Percent>::WITHIN_FORM {
                        Some(source @ _) => {
                            implied[0usize] = matches!(
                                typekin_within_subset(
                                    source,
                                    (
                                        1u128,
                                        &[
                                            (
                                                0u128,
                                                false,
                                                1u128,
                                                false,
                                                100u128
                                            )
                                        ]
                                    ),
                                    (false, 0u128),
                                    (
                                        false,
                                        ::core::primitive::u8::MAX
                                            as ::core::primitive::u128
                                    )
                                ),
                                TypekinWithin::Proven
                            );
                        }
                        None => {}
                    },
                }
                implied
            };
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _typekin_0(it: u8) -> Self {
                if Self::TYPEKIN_IMPLIED_0[0usize] || (it >= 1) & (it <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Score: value not in 1..=100")
            }
            #[doc(hidden)]
            #[inline(always)]
            pub(self) fn _typekin_try_0(it: u8) -> Result<Self, u8> {
                if Self::TYPEKIN_IMPLIED_0[0usize] || (it >= 1) & (it <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 100u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = Self::is_valid(value);
                    index += 1;
                }
                Some(table)
            };
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(value)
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
                if (value >= 1) & (value <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("Score: operation result not in 1..=100")
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(value)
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
        impl Score {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl core::str::FromStr for Score {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if (value >= 1) & (value <= 100) {
                    if let Some(value @ _) = ScoreStorage::typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Score> for usize {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_usize(value);
            }
        }
        impl From<Score> for isize {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_isize(value);
            }
        }
        impl From<Score> for u8 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_u8(value);
            }
        }
        impl From<Score> for u16 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_u16(value);
            }
        }
        impl From<Score> for u32 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_u32(value);
            }
        }
        impl From<Score> for u64 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_u64(value);
            }
        }
        impl From<Score> for u128 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_u128(value);
            }
        }
        impl From<Score> for i8 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_i8(value);
            }
        }
        impl From<Score> for i16 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_i16(value);
            }
        }
        impl From<Score> for i32 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_i32(value);
            }
        }
        impl From<Score> for i64 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_i64(value);
            }
        }
        impl From<Score> for i128 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_i128(value);
            }
        }
        impl From<Score> for f32 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_f32(value);
            }
        }
        impl From<Score> for f64 {
            #[inline(always)]
            fn from(value: Score) -> Self {
                return <Score>::into_f64(value);
            }
        }
        impl core::fmt::Debug for Score {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Score").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for Score {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl Eq for Score {}
        impl Ord for Score {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs + rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs - rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs - rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs * rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs * rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs / rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs / rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs % rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs % rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs & rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs & rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs | rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs | rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_bitor(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Score,
                rhs: Score,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                let value = lhs ^ rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Score,
                rhs: Score,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Score::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Score> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Score,
            ) -> Self::Output {
                return <Score as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Score> for Score {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Score,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Score,
                rhs: T,
            ) -> Self::Output {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                let value = lhs ^ rhs;
                let value = Score::_or_panic(value);
                return value;
            }
            type Value = Score;
            #[inline(always)]
            #[track_caller]
            fn checked_bitxor(
                lhs: Score,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Score::raw(lhs);
                let rhs = Seal::conv_score(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Score::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u8> for Score {
            type Output = Score;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u8> for Score {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Score {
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
        impl core::ops::ShlAssign<u32> for Score {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Score {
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
        impl core::ops::ShrAssign<u32> for Score {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Score {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Score {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Score {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Score {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Score {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Score
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_score(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Score
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_score(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_score(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_score(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_score(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_score(*rhs);
            }
        }
        impl PartialOrd for Score {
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
pub use score::Score;
#[allow(unused_imports)]
pub use score::score;

fn main() {
    let percent = Percent::try_make(42).unwrap();
    let port = Port::try_make(443).unwrap();

    // No validation and no panic path: each is the bare conversion.
    let from_percent = Byte::of(percent);
    let from_u8 = Byte::of(7u8);
    let positive = Positive::of(port);
    // Validation is `Percent`'s, inside the user's `From`.
    let from_reading = Byte::of(Reading(180));
    // Zero is a `Percent` but no `Score`: `try_of` reports it.
    let zero = Percent::try_make(0).unwrap();
    assert_eq!(Score::try_of(zero).map(Score::raw), Err(0));
    assert_eq!(Score::try_of(percent).map(Score::raw), Ok(42));

    println!("{} {}", from_percent.raw(), from_u8.raw());
    println!("{} {}", positive.raw(), from_reading.raw());
}
