#[doc(hidden)]
mod percent {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n\ndomain = `1..=100`, storage = `#[repr(u8)]` enum"]
    pub(super) struct Percent(PercentStorage);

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
            if (1 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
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
            fn try_make(self) -> Result<Percent, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_percent(self);
                return match Percent::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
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
        pub(super) trait AddRhs {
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
        pub(super) trait SubRhs {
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
        pub(super) trait MulRhs {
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
        pub(super) trait DivRhs {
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
        pub(super) trait RemRhs {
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
        pub(super) trait BitAndRhs {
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
        pub(super) trait BitOrRhs {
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
        pub(super) trait BitXorRhs {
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            pub fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            ) -> u8 {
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
            #[track_caller]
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
            pub fn cast_signed(self) -> i8 {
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
            #[track_caller]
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
        impl Percent {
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
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(value);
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
            pub const MIN: Self =
                Self(match PercentStorage::typekin_store(1) {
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
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn make_clamped(raw: u8) -> Self {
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
                return Self(match PercentStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Percent: value outside the stored range")
                    }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
                return (value >= 1) & (value <= 100);
            }
            #[inline(always)]
            pub fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = PercentStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            pub(self) fn _or_err(it: Option<u8>) -> Result<Self, Option<u8>> {
                let Some(it) = it
                else {
                    return Err(None);
                };
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = PercentStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(Some(it));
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
            pub fn within_read(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _make(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = PercentStorage::typekin_store(value) {
                        return Some(Self(value));
                    }
                }
                return None;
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
                if (value >= 1) & (value <= 100) {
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn add(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs.checked_add(rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn add(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as AddRhs>::add(self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn add(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs.checked_add(rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl SubRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn sub(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Percent> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as SubRhs>::sub(self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn sub(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl MulRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn mul(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as MulRhs>::mul(self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn mul(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl DivRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn div(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs.checked_div(rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Percent> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn div(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as DivRhs>::div(self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn div(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs.checked_div(rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl RemRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn rem(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Percent> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as RemRhs>::rem(self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn rem(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_rem(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl BitAndRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitand(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = Some(lhs & rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Percent,
                rhs: Percent,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Percent> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitand(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = Some(lhs & rhs);
                let value = Percent::_or_err(value);
                return value;
            }
            type Value = Percent;
            #[inline(always)]
            #[track_caller]
            fn checked_bitand(
                lhs: Percent,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                return match Some(lhs & rhs) {
                    Some(value) => Percent::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u8> for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl BitOrRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitor(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = Some(lhs | rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitor(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = Some(lhs | rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl BitXorRhs for Percent {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                lhs: Percent,
                rhs: Percent,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Percent::raw(rhs);
                let value = Some(lhs ^ rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Percent,
            ) -> Self::Output {
                return <Percent as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                lhs: Percent,
                rhs: T,
            ) -> Self::Output {
                let lhs = Percent::raw(lhs);
                let rhs = Seal::conv_percent(rhs);
                let value = Some(lhs ^ rhs);
                let value = Percent::_or_err(value);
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
            type Output = Result<Percent, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::Shl<u32> for Percent {
            type Output = Result<Self, Option<u8>>;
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
        impl core::ops::Shr<u32> for Percent {
            type Output = Result<Self, Option<u8>>;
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
        impl core::ops::Not for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = Some(!lhs);
                return Self::_or_err(value);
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
        impl typekin::proof::Published for Percent {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for Percent {}
    };
}
#[allow(unused_imports)]
use percent::Percent;

#[doc(hidden)]
mod count {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct Count(u8);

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
        if !(size_of::<Count>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Count>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_count(self) -> u8;
        }
        trait Make: Seal {
            #[inline(always)]
            fn try_make(self) -> Result<Count, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_count(self);
                return match Count::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Count {
            #[inline(always)]
            fn conv_count(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Count {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_count(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Make for u8 {}
        impl Math for u8 {}
        impl Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;
        }
        impl Count {
            pub const BITS: u32 = u8::BITS;
        }
        impl Count {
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
            pub fn rotate_left(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_left(n));
            }
            #[must_use]
            #[inline(always)]
            pub fn rotate_right(
                self,
                n: u32,
            ) -> Self {
                return Self::_result_or_panic(Self::raw(self).rotate_right(n));
            }
            #[must_use]
            #[inline(always)]
            pub fn swap_bytes(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).swap_bytes());
            }
            #[must_use]
            #[inline(always)]
            pub fn reverse_bits(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).reverse_bits());
            }
            #[must_use]
            #[inline(always)]
            pub fn isolate_highest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_highest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn isolate_lowest_one(self) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).isolate_lowest_one(),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn unbounded_shl(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shl(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn unbounded_shr(
                self,
                rhs: u32,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).unbounded_shr(rhs),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn bit_width(self) -> u32 {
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
            pub fn to_be(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_be());
            }
            #[must_use]
            #[inline(always)]
            pub fn to_le(self) -> Self {
                return Self::_result_or_panic(Self::raw(self).to_le());
            }
            #[must_use]
            #[inline(always)]
            pub fn from_be(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_be(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le(value: Self) -> Self {
                return Self::_result_or_panic(u8::from_le(Self::raw(value)));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_ne_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_ne_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_be_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_be_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn from_le_bytes(bytes: [u8; size_of::<u8>()]) -> Self {
                return Self::_result_or_panic(u8::from_le_bytes(bytes));
            }
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                rhs: Self,
            ) -> u8 {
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
            pub fn midpoint(
                self,
                rhs: Self,
            ) -> Self {
                return Self::_result_or_panic(
                    Self::raw(self).midpoint(Self::raw(rhs)),
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i8 {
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
        }
        impl Count {
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Count, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u8) -> Count {
                return Self::_or_panic(it);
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
                return Ok(Self(value));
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
            pub const MIN: Self = Self(u8::MIN);
            pub const MAX: Self = Self(u8::MAX);
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u8) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _or_err(
                it: Option<u8>
            ) -> Result<Self, Option<u8>> {
                let Some(it) = it
                else {
                    return Err(None);
                };
                return Ok(Self(it));
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 255u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = Some([true; 256]);
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u8) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _result_or_panic(value: u8) -> Self {
                return Self(value);
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                return Some(Self(value));
            }
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl AsRef<u8> for Count {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Count {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(value));
            }
        }
        impl From<Count> for usize {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_usize(value);
            }
        }
        impl From<Count> for isize {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_isize(value);
            }
        }
        impl From<Count> for u8 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_u8(value);
            }
        }
        impl From<Count> for u16 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_u16(value);
            }
        }
        impl From<Count> for u32 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_u32(value);
            }
        }
        impl From<Count> for u64 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_u64(value);
            }
        }
        impl From<Count> for u128 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_u128(value);
            }
        }
        impl From<Count> for i16 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_i16(value);
            }
        }
        impl From<Count> for i32 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_i32(value);
            }
        }
        impl From<Count> for i64 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_i64(value);
            }
        }
        impl From<Count> for i128 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_i128(value);
            }
        }
        impl From<Count> for f32 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_f32(value);
            }
        }
        impl From<Count> for f64 {
            #[inline(always)]
            fn from(value: Count) -> Self {
                return <Count>::into_f64(value);
            }
        }
        impl TryFrom<Count> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Count").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Count {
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
        impl Eq for Count {}
        impl Ord for Count {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn add(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs.checked_add(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_add(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn add(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as AddRhs>::add(self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn add(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs.checked_add(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_add(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        impl SubRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn sub(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_sub(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as SubRhs>::sub(self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn sub(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_sub(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        impl MulRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn mul(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_mul(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as MulRhs>::mul(self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn mul(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_mul(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        impl DivRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn div(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs.checked_div(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_div(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn div(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as DivRhs>::div(self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn div(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs.checked_div(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_div(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        impl RemRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn rem(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_rem(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as RemRhs>::rem(self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn rem(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Count::_or_err(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_rem(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        impl BitAndRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitand(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = Some(lhs & rhs);
                let value = Count::_or_err(value);
                return value;
            }
        }
        impl core::ops::BitAnd<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitand(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = Some(lhs & rhs);
                let value = Count::_or_err(value);
                return value;
            }
        }
        impl core::ops::BitAnd<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl BitOrRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitor(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = Some(lhs | rhs);
                let value = Count::_or_err(value);
                return value;
            }
        }
        impl core::ops::BitOr<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitor(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = Some(lhs | rhs);
                let value = Count::_or_err(value);
                return value;
            }
        }
        impl core::ops::BitOr<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl BitXorRhs for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = Some(lhs ^ rhs);
                let value = Count::_or_err(value);
                return value;
            }
        }
        impl core::ops::BitXor<Count> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = Some(lhs ^ rhs);
                let value = Count::_or_err(value);
                return value;
            }
        }
        impl core::ops::BitXor<u8> for Count {
            type Output = Result<Count, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::Shl<u32> for Count {
            type Output = Result<Self, Option<u8>>;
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
        impl core::ops::Shr<u32> for Count {
            type Output = Result<Self, Option<u8>>;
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
        impl core::ops::Not for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = Some(!lhs);
                return Self::_or_err(value);
            }
        }
        impl core::fmt::Binary for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Count
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_count(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Count
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_count(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_count(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_count(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_count(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_count(*rhs);
            }
        }
        impl PartialOrd for Count {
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
        impl typekin::proof::Published for Count {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for Count {}
    };
}
#[allow(unused_imports)]
use count::Count;

#[doc(hidden)]
mod permille {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = "\n\ndomain = `..=1000`, storage = `u16`"]
    pub(super) struct Permille(u16);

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
        #[allow(unused_imports)]
        use super::*;
        if !(size_of::<Permille>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Permille>() == align_of::<u16>()) {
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
        const _: () = <Permille>::TYPEKIN_WITHIN_PROOF_0;
        trait Seal {
            fn conv_permille(self) -> u16;
        }
        trait Make: Seal {
            #[inline(always)]
            fn try_make(self) -> Result<Permille, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_permille(self);
                return match Permille::_or_err(Some(raw)) {
                    Ok(it @ _) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        trait _Within: Seal {
            fn make(self) -> Permille;
        }
        impl Seal for Permille {
            #[inline(always)]
            fn conv_permille(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Seal for Percent {
            #[inline(always)]
            fn conv_permille(self) -> u16 {
                return <Percent>::raw(self) as u16;
            }
        }
        impl Make for Percent {}
        impl _Within for Percent {
            #[doc = " Cannot fail validation: every value of the source lies in the target's domain."]
            #[inline(always)]
            fn make(self) -> Permille {
                let raw = <Self as Seal>::conv_permille(self);
                return Permille::_within(raw);
            }
        }
        impl Make for Permille {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_permille(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitand(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitor(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Permille,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_bitxor(
                lhs: Permille,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Permille {
            pub const BITS: u32 = u16::BITS;
        }
        impl Permille {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_swap_bytes(self) -> Option<Self> {
                return match Some(Self::raw(self).swap_bytes()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_reverse_bits(self) -> Option<Self> {
                return match Some(Self::raw(self).reverse_bits()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_isolate_highest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_highest_one()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_isolate_lowest_one(self) -> Option<Self> {
                return match Some(Self::raw(self).isolate_lowest_one()) {
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
            pub fn checked_to_be(self) -> Option<Self> {
                return match Some(Self::raw(self).to_be()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_to_le(self) -> Option<Self> {
                return match Some(Self::raw(self).to_le()) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn abs_diff(
                self,
                rhs: Self,
            ) -> u16 {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn cast_signed(self) -> i16 {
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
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
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_not(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(!lhs) {
                    Some(value @ _) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Permille {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> Permille
            where
                T: _Within,
            {
                return <T as _Within>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Permille, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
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
                return if value <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(value)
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
            pub const DOMAIN: &'static str = "..=1000";
            pub const MIN: Self = Self(u16::MIN);
            pub const MAX: Self = Self(1000);
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            pub fn make_clamped(raw: u16) -> Self {
                let raw = if raw > 1000 { 1000 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Self(raw);
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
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
                let raw = rounded as u16;
                let raw = if raw > 1000 { 1000 } else { raw };
                debug_assert!(Self::is_valid(raw), "typekin clamp violated",);
                return Some(Self(raw));
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u16) -> bool {
                return value <= 1000;
            }
            #[inline(always)]
            pub fn try_make(it: u16) -> Result<Self, u16> {
                return if it <= 1000 { Ok(Self(it)) } else { Err(it) };
            }
            #[inline(always)]
            pub(self) fn _or_err(it: Option<u16>) -> Result<Self, Option<u16>> {
                let Some(it) = it
                else {
                    return Err(None);
                };
                return if it <= 1000 {
                    Ok(Self(it))
                }
                else {
                    Err(Some(it))
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) fn _within(raw: u16) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin within proof violated",
                );
                return Self(raw);
            }
            #[doc(hidden)]
            const TYPEKIN_WITHIN_PROOF_0: () = {
                if !typekin::proof::vouched::<Percent>() {
                    core::panic!(
                        "Percent not within Permille: published domain not vouched for"
                    )
                }
                Self::within_check(
                    <Percent>::WITHIN_TABLE,
                    <Percent>::WITHIN_RAW.0,
                    <Percent>::WITHIN_FORM,
                    <Percent>::WITHIN_NO_FORM,
                    (
                        "Percent not within Permille: value outside u16: ",
                        "Percent not within Permille: value not in ..=1000: ",
                        "cannot prove Percent within Permille: ",
                        "cannot prove Percent within Permille: steps above the subdomain proof budget of 65536: ",
                    ),
                )
            };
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
                                    &[(0u128, false, 0u128, false, 1000u128)],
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 1000u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub fn within_read(value: u16) -> Option<Self> {
                return if value <= 1000 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _make(value: u16) -> Option<Self> {
                return if value <= 1000 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
        }
        impl Permille {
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
        impl AsRef<u16> for Permille {
            #[inline(always)]
            fn as_ref(&self) -> &u16 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Permille {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value @ _) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 1000 {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<Permille> for usize {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_usize(value);
            }
        }
        impl From<Permille> for isize {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_isize(value);
            }
        }
        impl From<Permille> for u16 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_u16(value);
            }
        }
        impl From<Permille> for u32 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_u32(value);
            }
        }
        impl From<Permille> for u64 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_u64(value);
            }
        }
        impl From<Permille> for u128 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_u128(value);
            }
        }
        impl From<Permille> for i16 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_i16(value);
            }
        }
        impl From<Permille> for i32 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_i32(value);
            }
        }
        impl From<Permille> for i64 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_i64(value);
            }
        }
        impl From<Permille> for i128 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_i128(value);
            }
        }
        impl From<Permille> for f32 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_f32(value);
            }
        }
        impl From<Permille> for f64 {
            #[inline(always)]
            fn from(value: Permille) -> Self {
                return <Permille>::into_f64(value);
            }
        }
        impl TryFrom<Permille> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Permille) -> Result<Self, Self::Error> {
                return <Permille>::try_into_u8(value);
            }
        }
        impl TryFrom<Permille> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Permille) -> Result<Self, Self::Error> {
                return <Permille>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for Permille {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Permille")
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
        impl core::hash::Hash for Permille {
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
        impl Eq for Permille {}
        impl Ord for Permille {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl AddRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn add(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = lhs.checked_add(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_add(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn add(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as AddRhs>::add(self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn add(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = lhs.checked_add(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_add(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Add<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn add(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as AddRhs>::add(self, rhs);
            }
        }
        impl SubRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn sub(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_sub(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as SubRhs>::sub(self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn sub(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = lhs.checked_sub(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_sub(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Sub<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as SubRhs>::sub(self, rhs);
            }
        }
        impl MulRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn mul(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_mul(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as MulRhs>::mul(self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn mul(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = lhs.checked_mul(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_mul(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Mul<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as MulRhs>::mul(self, rhs);
            }
        }
        impl DivRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn div(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = lhs.checked_div(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_div(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn div(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as DivRhs>::div(self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn div(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = lhs.checked_div(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_div(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Div<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn div(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as DivRhs>::div(self, rhs);
            }
        }
        impl RemRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn rem(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_rem(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as RemRhs>::rem(self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn rem(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = lhs.checked_rem(rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_rem(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::Rem<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as RemRhs>::rem(self, rhs);
            }
        }
        impl BitAndRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitand(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = Some(lhs & rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_bitand(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitand(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = Some(lhs & rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_bitand(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match Some(lhs & rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitAnd<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitAndRhs>::bitand(self, rhs);
            }
        }
        impl BitOrRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitor(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = Some(lhs | rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_bitor(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitor(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = Some(lhs | rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_bitor(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match Some(lhs | rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitOr<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitOrRhs>::bitor(self, rhs);
            }
        }
        impl BitXorRhs for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitxor(
                lhs: Permille,
                rhs: Permille,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                let value = Some(lhs ^ rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Permille,
                rhs: Permille,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Permille::raw(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<Permille> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Permille,
            ) -> Self::Output {
                return <Permille as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitxor(
                lhs: Permille,
                rhs: T,
            ) -> Self::Output {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                let value = Some(lhs ^ rhs);
                let value = Permille::_or_err(value);
                return value;
            }
            type Value = Permille;
            #[inline(always)]
            fn checked_bitxor(
                lhs: Permille,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Permille::raw(lhs);
                let rhs = Seal::conv_permille(rhs);
                return match Some(lhs ^ rhs) {
                    Some(value @ _) => Permille::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::BitXor<u16> for Permille {
            type Output = Result<Permille, Option<u16>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u16,
            ) -> Self::Output {
                return <u16 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        impl core::ops::Shl<u32> for Permille {
            type Output = Result<Self, Option<u16>>;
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
        impl core::ops::Shr<u32> for Permille {
            type Output = Result<Self, Option<u16>>;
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
        impl core::ops::Not for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = Some(!lhs);
                return Self::_or_err(value);
            }
        }
        impl core::fmt::Binary for Permille {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Permille {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Permille {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Permille {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u16> for Permille
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u16,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_permille(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u16> for Permille
        where
            u16: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u16,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u16 as Seal>::conv_permille(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) < <u16 as Seal>::conv_permille(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) <= <u16 as Seal>::conv_permille(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) > <u16 as Seal>::conv_permille(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u16,
            ) -> bool {
                return Self::raw(*self) >= <u16 as Seal>::conv_permille(*rhs);
            }
        }
        impl PartialOrd for Permille {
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
        impl typekin::proof::Published for Permille {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for Permille {}
    };
}
#[allow(unused_imports)]
use permille::Permille;

fn main() {
    let ten = Percent::try_make(10).unwrap();
    let ninety = Percent::try_make(90).unwrap();
    assert_eq!((ten + ten).map(Percent::raw), Ok(20));
    // An invalid result reports its raw value.
    assert_eq!((ninety + ninety).map(Percent::raw), Err(Some(180)));

    // A result that does not exist reports none.
    let quotient = Count::make(1) / Count::make(0);
    assert_eq!(quotient.map(Count::raw), Err(None));
    let sum = Count::make(u8::MAX) + Count::make(1);
    assert_eq!(sum.map(Count::raw), Err(None));

    // A `Within` friend is proven valid at compile time, so `of` stays.
    assert_eq!(Permille::of(ten).raw(), 10);
}
