//! Closure proofs: operations that cannot leave the domain skip their check.
//! They are on by default for every integer. `prove = [...]` lists operations
//! that must be proven: expansion fails with a counterexample otherwise.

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
    #[doc = "\n# Domain\n\nValid values: `1..=1023 | 49_152..=65_535`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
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
                            "Port: literal not in 1..=1023 | 49_152..=65_535: ",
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
                            "Port: literal not in 1..=1023 | 49_152..=65_535: ",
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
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
                    core::panic!(
                        "Port: map result not in 1..=1023 | 49_152..=65_535"
                    )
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
            pub const DOMAIN: &'static str = "1..=1023 | 49_152..=65_535";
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
                    core::panic!(
                        "Port: value not in 1..=1023 | 49_152..=65_535"
                    )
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
                        "Port: operation result not in 1..=1023 | 49_152..=65_535"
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `1..=1023 | 49_152..=65_535` at every pointer width (proven by typekin at expansion)."]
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

#[doc(hidden)]
mod spread {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: `abs in ..=1000`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = "\n# Layout\n\nStored as `i32`, but every read assumes `-1000..=1000` (`unsafe_code = allow`): a stored value outside it, which only `unsafe` code builds (`transmute`, FFI, `bytemuck`), is undefined behavior. `unsafe_code = deny` drops the assumption."]
    pub struct Spread(i32);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_spread_bdb81eed4ad839cb {
        (const $value: expr) => {
            const {
                match Spread::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_bdb81eed4ad839cb();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Spread: literal not in abs in ..=1000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_BDB81EED4AD839CB: Spread =
                match Spread::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_bdb81eed4ad839cb();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Spread: literal not in abs in ..=1000: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_BDB81EED4AD839CB
        }};
    }
    #[doc = " Builds a [`Spread`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `spread!(value)` uses a `const` item, checked by `cargo check`; `spread!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_spread_bdb81eed4ad839cb as spread;
    impl Spread {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_bdb81eed4ad839cb(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Spread>() == size_of::<i32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Spread>() == align_of::<i32>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_spread(self) -> i32;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Spread
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_spread(self);
                return Spread::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Spread, i32>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_spread(self);
                return Spread::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Spread {
            #[inline(always)]
            fn conv_spread(self) -> i32 {
                return Self::raw(self);
            }
        }
        impl Make for Spread {}
        impl Seal for i32 {
            #[inline(always)]
            fn conv_spread(self) -> i32 {
                return self as i32;
            }
        }
        impl Bit for i32 {}
        impl Math for i32 {}
        impl Rel for i32 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait AddRhs {
            type Output;
            fn add(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Spread,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Spread,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Spread {
            pub const BITS: u32 = i32::BITS;
        }
        impl Spread {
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn isqrt(self) -> Self {
                return Self::_proven(Self::raw(self).isqrt());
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
            pub const fn checked_unbounded_shl(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shl(rhs)) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_proven(Self::raw(self).unbounded_shr(rhs));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_unbounded_shr(
                self,
                rhs: u32,
            ) -> Option<Self> {
                return match Some(Self::raw(self).unbounded_shr(rhs)) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_isqrt(self) -> Option<Self> {
                return match Self::raw(self).checked_isqrt() {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_be_bytes(self) -> [u8; size_of::<i32>()] {
                return Self::raw(self).to_be_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_le_bytes(self) -> [u8; size_of::<i32>()] {
                return Self::raw(self).to_le_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn to_ne_bytes(self) -> [u8; size_of::<i32>()] {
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
                return Self::_result_or_panic(i32::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(i32::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_ne_bytes(bytes: [u8; size_of::<i32>()]) -> Self {
                return Self::_result_or_panic(i32::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_be_bytes(bytes: [u8; size_of::<i32>()]) -> Self {
                return Self::_result_or_panic(i32::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_le_bytes(bytes: [u8; size_of::<i32>()]) -> Self {
                return Self::_result_or_panic(i32::from_le_bytes(bytes));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn abs(self) -> Self {
                let it = Self::raw(self).abs();
                return Self::_proven(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn unsigned_abs(self) -> u32 {
                return Self::raw(self).unsigned_abs();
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
            pub const fn signum(self) -> Self {
                let it = Self::raw(self).signum();
                return Self::_proven(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_signum(self) -> Option<Self> {
                return match Some(Self::raw(self).signum()) {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_proven(Self::raw(self).midpoint(Self::raw(rhs)));
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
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
            pub const fn cast_unsigned(self) -> u32 {
                return Self::raw(self).cast_unsigned();
            }
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_abs(self) -> Option<Self> {
                return match Self::raw(self).checked_abs() {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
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
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_neg() {
                    Some(value) => Self::_make_proven(value),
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
        impl Spread {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Spread
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Spread, i32>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i32 {
                return {
                    let raw = self.0;
                    #[allow(unused_comparisons)]
                    let held = (-1000 <= raw) & (raw <= 1000);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            ) -> Result<Self, i32>
            where
                F: FnOnce(i32) -> i32,
            {
                let value = function(Self::raw(self));
                return if value.unsigned_abs() <= 1000 {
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
                F: FnOnce(i32) -> i32,
            {
                let value = function(Self::raw(self));
                return if value.unsigned_abs() <= 1000 {
                    Self(value)
                }
                else {
                    core::panic!("Spread: map result not in abs in ..=1000")
                };
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                let s = t as i32;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as i32;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            pub const DOMAIN: &'static str = "abs in ..=1000";
            pub const MIN: Self = Self(-1000);
            pub const MAX: Self = Self(1000);
            #[doc = " The value clamped into the domain `abs in ..=1000`: the value itself where it is valid, else the nearer end."]
            #[must_use]
            #[inline(always)]
            pub const fn make_clamped(raw: i32) -> Self {
                let raw = if raw < -1000 {
                    -1000
                }
                else if raw > 1000 {
                    1000
                }
                else {
                    raw
                };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(raw);
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `abs in ..=1000`; `None` only for NaN, and the infinities clamp to the ends."]
            #[must_use]
            #[inline(always)]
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
                let raw = rounded as i32;
                let raw = if raw < -1000 {
                    -1000
                }
                else if raw > 1000 {
                    1000
                }
                else {
                    raw
                };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(raw));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: i32) -> bool {
                return value.unsigned_abs() <= 1000;
            }
            #[inline(always)]
            pub const fn try_make(it: i32) -> Result<Self, i32> {
                return if it.unsigned_abs() <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: i32) -> Self {
                return if it.unsigned_abs() <= 1000 {
                    Self(it)
                }
                else {
                    core::panic!("Spread: value not in abs in ..=1000")
                };
            }
            #[inline(always)]
            pub(self) fn _try_make(it: i32) -> Result<Self, i32> {
                return if it.unsigned_abs() <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn _proven(raw: i32) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(raw);
            }
            pub const WITHIN_RAW: (bool, u32) = (true, i32::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, true, 1000u128, false, 1000u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: i32) -> Option<Self> {
                return if value.unsigned_abs() <= 1000 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: i32) -> Self {
                return if value.unsigned_abs() <= 1000 {
                    Self(value)
                }
                else {
                    core::panic!(
                        "Spread: operation result not in abs in ..=1000"
                    )
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: i32) -> Option<Self> {
                return if value.unsigned_abs() <= 1000 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make_proven(value: i32) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl AsRef<i32> for Spread {
            #[inline(always)]
            fn as_ref(&self) -> &i32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Spread {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i32 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value.unsigned_abs() <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Spread> for isize {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_isize(value);
            }
        }
        impl From<Spread> for i16 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_i16(value);
            }
        }
        impl From<Spread> for i32 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_i32(value);
            }
        }
        impl From<Spread> for i64 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_i64(value);
            }
        }
        impl From<Spread> for i128 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_i128(value);
            }
        }
        impl From<Spread> for f32 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_f32(value);
            }
        }
        impl From<Spread> for f64 {
            #[inline(always)]
            fn from(value: Spread) -> Self {
                return <Spread>::into_f64(value);
            }
        }
        impl TryFrom<Spread> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_usize(value);
            }
        }
        impl TryFrom<Spread> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_u8(value);
            }
        }
        impl TryFrom<Spread> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_u16(value);
            }
        }
        impl TryFrom<Spread> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_u32(value);
            }
        }
        impl TryFrom<Spread> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_u64(value);
            }
        }
        impl TryFrom<Spread> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_u128(value);
            }
        }
        impl TryFrom<Spread> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Spread) -> Result<Self, Self::Error> {
                return <Spread>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Spread")
                    .field(&{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (-1000 <= raw) & (raw <= 1000);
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
        impl core::hash::Hash for Spread {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let raw = self.0;
                        #[allow(unused_comparisons)]
                        let held = (-1000 <= raw) & (raw <= 1000);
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
        impl Eq for Spread {}
        impl Ord for Spread {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_add(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_add(rhs) }
                };
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_add(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Spread> for Spread {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs + rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_add(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<i32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_sub(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_sub(rhs) }
                };
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_sub(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Spread> for Spread {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs - rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_sub(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<i32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = {
                    debug_assert!(
                        lhs.checked_mul(rhs).is_some(),
                        "typekin proof violated"
                    );
                    unsafe { lhs.unchecked_mul(rhs) }
                };
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_mul(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Spread> for Spread {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs * rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_mul(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<i32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Spread {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = lhs / rhs;
                let value = Spread::_proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            fn checked_div(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Spread::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Spread> for Spread {
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs / rhs;
                let value = Spread::_proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            fn checked_div(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Spread::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<i32> for Spread {
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Spread {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = lhs % rhs;
                let value = Spread::_proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            fn checked_rem(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Spread::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Spread> for Spread {
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs % rhs;
                let value = Spread::_proven(value);
                return value;
            }
            type Value = Spread;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            fn checked_rem(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Spread::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<i32> for Spread {
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = lhs & rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_bitand(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Spread> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs & rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_bitand(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<i32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitand_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = lhs | rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_bitor(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Spread> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs | rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_bitor(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<i32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Spread,
                rhs: Spread,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                let value = lhs ^ rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Spread,
                rhs: Spread,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Spread::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Spread> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Spread,
            ) -> Self::Output {
                return <Spread as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Spread> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Spread,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Spread,
                rhs: T,
            ) -> Self::Output {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                let value = lhs ^ rhs;
                let value = Spread::_or_panic(value);
                return value;
            }
            type Value = Spread;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Spread,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Spread::raw(lhs);
                let rhs = Seal::conv_spread(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Spread::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<i32> for Spread {
            type Output = Spread;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: i32,
            ) -> Self::Output {
                return <i32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<i32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: i32,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Spread {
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
        impl core::ops::ShlAssign<u32> for Spread {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Spread {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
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
        impl core::ops::ShrAssign<u32> for Spread {
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Neg for Spread {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `abs in ..=1000` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_proven(value);
            }
        }
        impl core::ops::Not for Spread {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Spread {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<i32> for Spread
        where
            i32: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &i32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <i32 as Seal>::conv_spread(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<i32> for Spread
        where
            i32: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &i32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <i32 as Seal>::conv_spread(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &i32,
            ) -> bool {
                return Self::raw(*self) < <i32 as Seal>::conv_spread(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &i32,
            ) -> bool {
                return Self::raw(*self) <= <i32 as Seal>::conv_spread(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &i32,
            ) -> bool {
                return Self::raw(*self) > <i32 as Seal>::conv_spread(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &i32,
            ) -> bool {
                return Self::raw(*self) >= <i32 as Seal>::conv_spread(*rhs);
            }
        }
        impl PartialOrd for Spread {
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
pub use spread::Spread;
#[allow(unused_imports)]
pub use spread::spread;

// `valid` callbacks are opaque to typekin's proofs; on a `u8` or `i8`, rustc
// proves the listed operations by checking every valid operand.
const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

#[doc(hidden)]
mod even {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n# Domain\n\nValid values: those `is_even` accept. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    pub struct Even(u8);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_even_62d464b482bdab1a {
        (const $value: expr) => {
            const {
                match Even::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_62d464b482bdab1a();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Even: literal rejected by is_even: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_62D464B482BDAB1A: Even =
                match Even::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_62d464b482bdab1a();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Even: literal rejected by is_even: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            TYPEKIN_LIT_62D464B482BDAB1A
        }};
    }
    #[doc = " Builds a [`Even`] from a constant checked at compile time: an invalid value is a compile error.\n"]
    #[doc = " `even!(value)` uses a `const` item, checked by `cargo check`; `even!(const value)` uses an inline `const` block."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_even_62d464b482bdab1a as even;
    impl Even {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_62d464b482bdab1a(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Even>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Even>() == align_of::<u8>()) {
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
                    Ok(it) => it,
                    Err(_) => "",
                };
            }
        }
        enum TypekinWithinOp {
            Add,
            Sub,
            Mul,
            Div,
            Rem,
            DivEuclid,
            RemEuclid,
            BitAnd,
            BitOr,
            BitXor,
            Shr,
            UnboundedShr,
            Shl,
            UnboundedShl,
            Neg,
            Not,
            Abs,
            Midpoint,
            Isqrt,
        }
        enum TypekinWithinPolicy {
            Checked,
            Wrapping,
            Saturating,
        }
        enum TypekinWithinOperand {
            Valid,
            Every,
            Amount,
            Unary,
        }
        const fn typekin_within_closed(
            valid: &[bool; 256],
            signed: bool,
            op: TypekinWithinOp,
            policy: TypekinWithinPolicy,
            operand: TypekinWithinOperand,
        ) -> Option<TypekinWithinPair> {
            let offset: i32 = if signed { 128 } else { 0 };
            let mut rights = [0; 256];
            let mut count = 0;
            let mut right: i32 = 0;
            while right < 256 {
                let taken = match operand {
                    TypekinWithinOperand::Valid => valid[right as usize],
                    TypekinWithinOperand::Every => true,
                    TypekinWithinOperand::Amount => right <= 8,
                    TypekinWithinOperand::Unary => right == 0,
                };
                if taken {
                    rights[count] = match operand {
                        TypekinWithinOperand::Valid
                        | TypekinWithinOperand::Every => right - offset,
                        _ => right,
                    };
                    count += 1;
                }
                right += 1;
            }
            let (rights, _) = rights.split_at(count);
            let mut left: i32 = 0;
            while left < 256 {
                if valid[left as usize] {
                    let lhs = left - offset;
                    if let Some((rhs, result)) = typekin_within_row(
                        &op,
                        &policy,
                        signed,
                        lhs,
                        rights,
                        valid,
                    ) {
                        let rhs = match operand {
                            TypekinWithinOperand::Unary => None,
                            _ => Some(typekin_within_value(rhs)),
                        };
                        return Some((
                            typekin_within_value(lhs),
                            rhs,
                            typekin_within_value(result),
                        ));
                    }
                }
                left += 1;
            }
            return None;
        }
        const fn typekin_within_row(
            op: &TypekinWithinOp,
            policy: &TypekinWithinPolicy,
            signed: bool,
            lhs: i32,
            rights: &[i32],
            valid: &[bool; 256],
        ) -> Option<(i32, i32)> {
            let (min, max, offset): (i32, i32, i32) = if signed {
                (-128, 127, 128)
            }
            else {
                (0, 255, 0)
            };
            let no_remainder = signed
                && lhs == min
                && matches!(
                    (op, policy),
                    (
                        TypekinWithinOp::Rem | TypekinWithinOp::RemEuclid,
                        TypekinWithinPolicy::Checked,
                    )
                );
            let mut index = 0;
            while index < rights.len() {
                let rhs = rights[index];
                index += 1;
                let exact = match op {
                    TypekinWithinOp::Add => lhs + rhs,
                    TypekinWithinOp::Sub => lhs - rhs,
                    TypekinWithinOp::Mul => lhs * rhs,
                    TypekinWithinOp::Div
                    | TypekinWithinOp::Rem
                    | TypekinWithinOp::DivEuclid
                    | TypekinWithinOp::RemEuclid
                        if rhs == 0 =>
                    {
                        continue;
                    }
                    TypekinWithinOp::Rem | TypekinWithinOp::RemEuclid
                        if no_remainder && rhs == -1 =>
                    {
                        continue;
                    }
                    TypekinWithinOp::Div => lhs / rhs,
                    TypekinWithinOp::Rem => lhs % rhs,
                    TypekinWithinOp::DivEuclid => lhs.div_euclid(rhs),
                    TypekinWithinOp::RemEuclid => lhs.rem_euclid(rhs),
                    TypekinWithinOp::BitAnd => lhs & rhs,
                    TypekinWithinOp::BitOr => lhs | rhs,
                    TypekinWithinOp::BitXor => lhs ^ rhs,
                    TypekinWithinOp::Not => {
                        if signed {
                            !lhs
                        }
                        else {
                            255 - lhs
                        }
                    }
                    TypekinWithinOp::Shr
                    | TypekinWithinOp::UnboundedShr
                    | TypekinWithinOp::Shl
                    | TypekinWithinOp::UnboundedShl => {
                        match typekin_within_shift(op, policy, signed, lhs, rhs)
                        {
                            Some(it) => it,
                            None => continue,
                        }
                    }
                    TypekinWithinOp::Neg => -lhs,
                    TypekinWithinOp::Abs => {
                        if lhs < 0 {
                            -lhs
                        }
                        else {
                            lhs
                        }
                    }
                    TypekinWithinOp::Midpoint => (lhs + rhs) / 2,
                    TypekinWithinOp::Isqrt => {
                        if lhs < 0 {
                            continue;
                        }
                        let mut root = 0;
                        while (root + 1) * (root + 1) <= lhs {
                            root += 1;
                        }
                        root
                    }
                };
                let result = if exact < min || exact > max {
                    match policy {
                        TypekinWithinPolicy::Checked => continue,
                        TypekinWithinPolicy::Wrapping => {
                            typekin_within_wrap(exact, signed)
                        }
                        TypekinWithinPolicy::Saturating => {
                            if exact < min {
                                min
                            }
                            else {
                                max
                            }
                        }
                    }
                }
                else {
                    exact
                };
                if !valid[(result + offset) as usize] {
                    return Some((rhs, result));
                }
            }
            return None;
        }
        const fn typekin_within_shift(
            op: &TypekinWithinOp,
            policy: &TypekinWithinPolicy,
            signed: bool,
            lhs: i32,
            amount: i32,
        ) -> Option<i32> {
            let (left, unbounded) = match op {
                TypekinWithinOp::Shl => (true, false),
                TypekinWithinOp::UnboundedShl => (true, true),
                TypekinWithinOp::UnboundedShr => (false, true),
                _ => (false, false),
            };
            let amount = match (unbounded, policy) {
                (true, _) if amount >= 8 => 8,
                (false, TypekinWithinPolicy::Wrapping) => amount % 8,
                (false, _) if amount >= 8 => return None,
                _ => amount,
            };
            if !left {
                return Some(lhs >> amount);
            }
            if amount == 8 {
                return Some(0);
            }
            return Some(typekin_within_wrap(lhs << amount, signed));
        }
        const fn typekin_within_wrap(
            value: i32,
            signed: bool,
        ) -> i32 {
            let low = value & 0xff;
            if signed && low > 127 {
                return low - 256;
            }
            return low;
        }
        const fn typekin_within_value(value: i32) -> TypekinWithinValue {
            return (value < 0, value.unsigned_abs() as u128);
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
            if let Some(rhs) = rhs {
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
        const _: () = <Even>::TYPEKIN_CLOSURE_PROOF_0;
        const _: () = <Even>::TYPEKIN_CLOSURE_PROOF_1;
        trait Seal {
            fn conv_even(self) -> u8;
        }
        trait Make: Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Even
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_even(self);
                return Even::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Even, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_even(self);
                return Even::_try_make(raw);
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Even {
            #[inline(always)]
            fn conv_even(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Even {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_even(self) -> u8 {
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
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait SubRhs {
            type Output;
            fn sub(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait MulRhs {
            type Output;
            fn mul(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait DivRhs {
            type Output;
            fn div(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait RemRhs {
            type Output;
            fn rem(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Even,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Even,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Even {
            pub const BITS: u32 = u8::BITS;
        }
        impl Even {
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
        impl Even {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Even
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Even, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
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
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value)
                {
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
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value)
                {
                    Self(value)
                }
                else {
                    core::panic!("Even: map result rejected by is_even")
                };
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
                let s = t as u8;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(it)
                {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(it)
                {
                    Self(it)
                }
                else {
                    core::panic!("Even: value rejected by is_even")
                };
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(it)
                {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(raw);
            }
            #[doc(hidden)]
            const TYPEKIN_CLOSURE_PROOF_0: () = match Self::WITHIN_TABLE {
                Some(table) => {
                    if let Some(pair) = typekin_within_closed(
                        &table,
                        false,
                        TypekinWithinOp::Add,
                        TypekinWithinPolicy::Wrapping,
                        TypekinWithinOperand::Valid,
                    ) {
                        typekin_within_refute_pair(
                            "Even + Even not closed: result rejected by is_even: ",
                            ("", " + ", ""),
                            pair,
                        );
                    }
                }
                None => core::panic!("typekin closure enumeration violated"),
            };
            #[doc(hidden)]
            const TYPEKIN_CLOSURE_PROOF_1: () = match Self::WITHIN_TABLE {
                Some(table) => {
                    if let Some(pair) = typekin_within_closed(
                        &table,
                        false,
                        TypekinWithinOp::BitAnd,
                        TypekinWithinPolicy::Wrapping,
                        TypekinWithinOperand::Every,
                    ) {
                        typekin_within_refute_pair(
                            "Even & u8 not closed: result rejected by is_even: ",
                            ("", " & ", ""),
                            pair,
                        );
                    }
                }
                None => core::panic!("typekin closure enumeration violated"),
            };
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = None;
            pub const WITHIN_NO_FORM: &'static str =
                "Even has valid = is_even, which is opaque to subdomain proofs";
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
            pub const fn within_read(value: u8) -> Option<Self> {
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value)
                {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: u8) -> Self {
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value)
                {
                    Self(value)
                }
                else {
                    core::panic!("Even: operation result rejected by is_even")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value)
                {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make_proven(value: u8) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl Even {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl AsRef<u8> for Even {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Even {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if {
                    #[allow(unused_imports)]
                    use super::*;
                    is_even
                }(value)
                {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Even> for usize {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_usize(value);
            }
        }
        impl From<Even> for isize {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_isize(value);
            }
        }
        impl From<Even> for u8 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_u8(value);
            }
        }
        impl From<Even> for u16 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_u16(value);
            }
        }
        impl From<Even> for u32 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_u32(value);
            }
        }
        impl From<Even> for u64 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_u64(value);
            }
        }
        impl From<Even> for u128 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_u128(value);
            }
        }
        impl From<Even> for i16 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_i16(value);
            }
        }
        impl From<Even> for i32 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_i32(value);
            }
        }
        impl From<Even> for i64 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_i64(value);
            }
        }
        impl From<Even> for i128 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_i128(value);
            }
        }
        impl From<Even> for f32 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_f32(value);
            }
        }
        impl From<Even> for f64 {
            #[inline(always)]
            fn from(value: Even) -> Self {
                return <Even>::into_f64(value);
            }
        }
        impl TryFrom<Even> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Even) -> Result<Self, Self::Error> {
                return <Even>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Even").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Even {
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
        impl Eq for Even {}
        impl Ord for Even {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Even {
            type Output = Even;
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs + rhs;
                let value = Even::_proven(value);
                return value;
            }
            type Value = Even;
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn checked_add(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Even::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<Even> for Even {
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self + rhs;
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs + rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_add(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl core::ops::AddAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self + rhs;
            }
        }
        impl SubRhs for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs - rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_sub(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<Even> for Even {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self - rhs;
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs - rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_sub(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl core::ops::SubAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self - rhs;
            }
        }
        impl MulRhs for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs * rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_mul(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<Even> for Even {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self * rhs;
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs * rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_mul(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl core::ops::MulAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self * rhs;
            }
        }
        impl DivRhs for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs / rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_div(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<Even> for Even {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self / rhs;
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs / rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_div(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl core::ops::DivAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self / rhs;
            }
        }
        impl RemRhs for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs % rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_rem(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<Even> for Even {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self % rhs;
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs % rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_rem(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl core::ops::RemAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self % rhs;
            }
        }
        impl BitAndRhs for Even {
            type Output = Even;
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn bitand(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs & rhs;
                let value = Even::_proven(value);
                return value;
            }
            type Value = Even;
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn checked_bitand(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Even::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Even> for Even {
            type Output = Even;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<Even> for Even {
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self & rhs;
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Even;
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn bitand(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs & rhs;
                let value = Even::_proven(value);
                return value;
            }
            type Value = Even;
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn checked_bitand(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Even::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u8> for Even {
            type Output = Even;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl core::ops::BitAndAssign<u8> for Even {
            #[doc = " Cannot fail validation: every result is accepted by `is_even` (proven by typekin for every valid operand, in a constant that `cargo check` evaluates)."]
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self & rhs;
            }
        }
        impl BitOrRhs for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs | rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_bitor(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<Even> for Even {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self | rhs;
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs | rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_bitor(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match Some(lhs | rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl core::ops::BitOrAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self | rhs;
            }
        }
        impl BitXorRhs for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Even,
                rhs: Even,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                let value = lhs ^ rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Even,
                rhs: Even,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Even::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Even> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Even,
            ) -> Self::Output {
                return <Even as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<Even> for Even {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: Even,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                lhs: Even,
                rhs: T,
            ) -> Self::Output {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                let value = lhs ^ rhs;
                let value = Even::_or_panic(value);
                return value;
            }
            type Value = Even;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Even,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Even::raw(lhs);
                let rhs = Seal::conv_even(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value) => Even::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u8> for Even {
            type Output = Even;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::BitXorAssign<u8> for Even {
            #[inline(always)]
            #[track_caller]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = *self ^ rhs;
            }
        }
        impl core::ops::Shl<u32> for Even {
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
        impl core::ops::ShlAssign<u32> for Even {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self << rhs;
            }
        }
        impl core::ops::Shr<u32> for Even {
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
        impl core::ops::ShrAssign<u32> for Even {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = *self >> rhs;
            }
        }
        impl core::ops::Not for Even {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
            }
        }
        impl core::fmt::Binary for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Even {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Even
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_even(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Even
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_even(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_even(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_even(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_even(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_even(*rhs);
            }
        }
        impl PartialOrd for Even {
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
pub use even::Even;
#[allow(unused_imports)]
pub use even::even;

fn main() {
    let half = Percent::try_make(50).unwrap();
    let third = Percent::try_make(33).unwrap();

    // Proven: these compile to the bare `u8` operations.
    let ratio = half / third;
    let middle = half.midpoint(third);

    let ssh = Port::try_make(22).unwrap();
    let dynamic = Port::try_make(50_000).unwrap();

    // `Port | Port` is proven; `Port | u16` still validates.
    let combined = ssh | dynamic;

    let low = Spread::try_make(-1000).unwrap();
    let seven = Spread::try_make(7).unwrap();
    let step = low / seven;

    let six = Even::try_make(6).unwrap();
    let sum = six + six;
    let masked = six & 0b11;

    println!("{} {}", ratio.raw(), middle.raw());
    println!("{}", combined.raw());
    println!("{}", step.raw());
    println!("{} {}", sum.raw(), masked.raw());
}
