#[doc(hidden)]
mod __percent {
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq)]
    pub(super) struct Percent(core::num::NonZeroU8);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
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
            fn try_make(self) -> Result<Percent, u8>;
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
        impl Make for Percent {
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Percent, u8> {
                let raw = <Self as Seal>::conv_percent(self);
                return match Percent::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_percent(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Math for u8 {}
        impl Rel for u8 {}
        impl Percent {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl Percent {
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
            #[track_caller]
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
            #[track_caller]
            pub fn checked_neg(self) -> Option<Self> {
                return match Self::raw(self).checked_neg() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            pub fn cast_signed(self) -> i8 {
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
            #[track_caller]
            pub fn checked_next_power_of_two(self) -> Option<Self> {
                return match Self::raw(self).checked_next_power_of_two() {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
        impl Percent {
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Percent, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0.get();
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
            #[track_caller]
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                return if value >= 1 && value <= 100 {
                    Ok(Self(match core::num::NonZeroU8::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "zero cannot be stored by this integral type"
                            )
                        }
                    }))
                }
                else {
                    Err(value)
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u8;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _add(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_add(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _sub(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_sub(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _mul(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_mul(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _div(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_div(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _rem(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_rem(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _bitand(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs & rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _bitor(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs | rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _bitxor(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs ^ rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _shl(
                &self,
                rhs: usize,
            ) -> Result<Self, Option<u8>> {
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
            #[track_caller]
            pub(self) fn _shr(
                &self,
                rhs: usize,
            ) -> Result<Self, Option<u8>> {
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
            #[track_caller]
            pub(self) fn _not(&self) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(!lhs);
                return Self::_or_err(it);
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) const fn _eq(
                self,
                rhs: u8,
            ) -> bool {
                let lhs = Self::raw(self);
                return lhs == rhs;
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) fn _cmp(
                self,
                rhs: u8,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(self);
                return PartialOrd::partial_cmp(&lhs, &rhs).unwrap();
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_make(it: u8) -> Result<Self, u8> {
                return if it >= 1 && it <= 100 {
                    Ok(Self(match core::num::NonZeroU8::new(it) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "zero cannot be stored by this integral type"
                            )
                        }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_err(it: Option<u8>) -> Result<Self, Option<u8>> {
                let Some(it) = it
                else {
                    return Err(None);
                };
                return if it >= 1 && it <= 100 {
                    Ok(Self(match core::num::NonZeroU8::new(it) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "zero cannot be stored by this integral type"
                            )
                        }
                    }))
                }
                else {
                    Err(Some(it))
                };
            }
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_RAW: (bool, u32) = (false, u8::BITS);
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 100u128)]));
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_WHY: &'static str = "";
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = value >= 1 && value <= 100;
                    index += 1;
                }
                Some(table)
            };
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_within_v1_raw(self) -> u8 {
                return self.0.get();
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _make(value: u8) -> Option<Self> {
                return if value >= 1 && value <= 100 {
                    Some(Self(match core::num::NonZeroU8::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "zero cannot be stored by this integral type"
                            )
                        }
                    }))
                }
                else {
                    None
                };
            }
        }
        #[allow(clippy::unnecessary_cast)]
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
                return if value >= 1 && value <= 100 {
                    Ok(Self(match core::num::NonZeroU8::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "zero cannot be stored by this integral type"
                            )
                        }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl Into<usize> for Percent {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Percent {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Percent {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Percent {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Percent {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Percent {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Percent {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i16> for Percent {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Percent {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Percent {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Percent {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Percent {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Percent {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<i8> for Percent {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl core::fmt::Debug for Percent {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Percent").field(&self.0.get()).finish();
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
                return core::hash::Hash::hash(&self.0.get(), state);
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
        impl core::ops::Add for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._add(rhs.0.get());
            }
        }
        impl<T> core::ops::Add<T> for Percent
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._add(it);
            }
        }
        impl core::ops::Sub for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._sub(rhs.0.get());
            }
        }
        impl<T> core::ops::Sub<T> for Percent
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._sub(it);
            }
        }
        impl core::ops::Mul for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._mul(rhs.0.get());
            }
        }
        impl<T> core::ops::Mul<T> for Percent
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._mul(it);
            }
        }
        impl core::ops::Div for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._div(rhs.0.get());
            }
        }
        impl<T> core::ops::Div<T> for Percent
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._div(it);
            }
        }
        impl core::ops::Rem for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._rem(rhs.0.get());
            }
        }
        impl<T> core::ops::Rem<T> for Percent
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._rem(it);
            }
        }
        impl core::ops::BitAnd for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitand(rhs.0.get());
            }
        }
        impl<T> core::ops::BitAnd<T> for Percent
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._bitand(it);
            }
        }
        impl core::ops::BitOr for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitor(rhs.0.get());
            }
        }
        impl<T> core::ops::BitOr<T> for Percent
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._bitor(it);
            }
        }
        impl core::ops::BitXor for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitxor(rhs.0.get());
            }
        }
        impl<T> core::ops::BitXor<T> for Percent
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_percent(rhs);
                return self._bitxor(it);
            }
        }
        impl core::ops::Shl<usize> for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shl(rhs);
            }
        }
        impl core::ops::Shr<usize> for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shr(rhs);
            }
        }
        impl core::ops::Not for Percent {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            #[track_caller]
            fn not(self) -> Self::Output {
                return self._not();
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
        impl<T> PartialEq<T> for Percent
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &T,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_percent(*rhs);
                return lhs == rhs;
            }
        }
        impl<T> PartialOrd<T> for Percent
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &T,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_percent(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) < Seal::conv_percent(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) <= Seal::conv_percent(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) > Seal::conv_percent(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) >= Seal::conv_percent(*rhs);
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
        impl PartialEq<Percent> for u8 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Percent,
            ) -> bool {
                return *self == Percent::raw(*rhs);
            }
        }
        impl PartialOrd<Percent> for u8 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Percent,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Percent::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Percent,
            ) -> bool {
                return *self < Percent::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Percent,
            ) -> bool {
                return *self <= Percent::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Percent,
            ) -> bool {
                return *self > Percent::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Percent,
            ) -> bool {
                return *self >= Percent::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
use __percent::Percent;

#[doc(hidden)]
mod __count {
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq)]
    pub(super) struct Count(u8);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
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
            fn try_make(self) -> Result<Count, u8>;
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
        impl Make for Count {
            #[inline(always)]
            fn try_make(self) -> Result<Count, u8> {
                let raw = <Self as Seal>::conv_count(self);
                return match Count::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_count(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Make for u8 {
            #[inline(always)]
            fn try_make(self) -> Result<Count, u8> {
                let raw = <Self as Seal>::conv_count(self);
                return match Count::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        impl Math for u8 {}
        impl Rel for u8 {}
        impl Count {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u8::BITS;
        }
        impl Count {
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
            pub fn cast_signed(self) -> i8 {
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
        impl Count {
            #[inline(always)]
            #[allow(private_bounds)]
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u8;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub(self) const fn _add(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_add(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _sub(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_sub(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _mul(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_mul(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _div(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_div(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _rem(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_rem(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _bitand(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs & rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _bitor(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs | rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _bitxor(
                &self,
                rhs: u8,
            ) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs ^ rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) const fn _shl(
                &self,
                rhs: usize,
            ) -> Result<Self, Option<u8>> {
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
            pub(self) const fn _shr(
                &self,
                rhs: usize,
            ) -> Result<Self, Option<u8>> {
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
            pub(self) const fn _not(&self) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(*self);
                let it = Some(!lhs);
                return Self::_or_err(it);
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) const fn _eq(
                self,
                rhs: u8,
            ) -> bool {
                let lhs = Self::raw(self);
                return lhs == rhs;
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) fn _cmp(
                self,
                rhs: u8,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(self);
                return PartialOrd::partial_cmp(&lhs, &rhs).unwrap();
            }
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
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_RAW: (bool, u32) = (false, u8::BITS);
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 255u128)]));
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_WHY: &'static str = "";
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_TABLE: Option<[bool; 256]> =
                Some([true; 256]);
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_within_v1_raw(self) -> u8 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub(self) fn _make(value: u8) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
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
        impl Into<usize> for Count {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Count {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Count {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Count {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Count {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Count {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Count {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i16> for Count {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Count {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Count {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Count {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Count {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Count {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<i8> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl core::fmt::Debug for Count {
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
        impl core::ops::Add for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn add(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._add(rhs.0);
            }
        }
        impl<T> core::ops::Add<T> for Count
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._add(it);
            }
        }
        impl core::ops::Sub for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._sub(rhs.0);
            }
        }
        impl<T> core::ops::Sub<T> for Count
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._sub(it);
            }
        }
        impl core::ops::Mul for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._mul(rhs.0);
            }
        }
        impl<T> core::ops::Mul<T> for Count
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._mul(it);
            }
        }
        impl core::ops::Div for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn div(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._div(rhs.0);
            }
        }
        impl<T> core::ops::Div<T> for Count
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._div(it);
            }
        }
        impl core::ops::Rem for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._rem(rhs.0);
            }
        }
        impl<T> core::ops::Rem<T> for Count
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._rem(it);
            }
        }
        impl core::ops::BitAnd for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitand(rhs.0);
            }
        }
        impl<T> core::ops::BitAnd<T> for Count
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._bitand(it);
            }
        }
        impl core::ops::BitOr for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitor(rhs.0);
            }
        }
        impl<T> core::ops::BitOr<T> for Count
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._bitor(it);
            }
        }
        impl core::ops::BitXor for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitxor(rhs.0);
            }
        }
        impl<T> core::ops::BitXor<T> for Count
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_count(rhs);
                return self._bitxor(it);
            }
        }
        impl core::ops::Shl<usize> for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shl(rhs);
            }
        }
        impl core::ops::Shr<usize> for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shr(rhs);
            }
        }
        impl core::ops::Not for Count {
            type Output = Result<Self, Option<u8>>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self._not();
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
        impl<T> PartialEq<T> for Count
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &T,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_count(*rhs);
                return lhs == rhs;
            }
        }
        impl<T> PartialOrd<T> for Count
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &T,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_count(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) < Seal::conv_count(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) <= Seal::conv_count(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) > Seal::conv_count(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) >= Seal::conv_count(*rhs);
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
        impl PartialEq<Count> for u8 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self == Count::raw(*rhs);
            }
        }
        impl PartialOrd<Count> for u8 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Count,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Count::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self < Count::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self <= Count::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self > Count::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self >= Count::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
use __count::Count;

#[doc(hidden)]
mod __permille {
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq)]
    pub(super) struct Permille(u16);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Permille>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Permille>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        pub(crate) type __TypekinWithinValue = (bool, u128);
        pub(crate) type __TypekinWithinPiece = (u128, bool, u128, bool, u128);
        pub(crate) type __TypekinWithinForm<'a> =
            (u128, &'a [__TypekinWithinPiece]);
        pub(crate) enum __TypekinWithin {
            Proven,
            Range(bool, u128),
            Domain(bool, u128),
            Budget(u128),
        }
        pub(crate) const __TYPEKIN_WITHIN_BUDGET: u128 = 65_536;
        pub(crate) const fn __typekin_within_subset(
            source: __TypekinWithinForm,
            target: __TypekinWithinForm,
            min: __TypekinWithinValue,
            max: __TypekinWithinValue,
        ) -> __TypekinWithin {
            if let Some(it) = __typekin_within_outside(source, min, max) {
                return __TypekinWithin::Range(it.0, it.1);
            }
            let (source_modulus, source_pieces) = source;
            let (target_modulus, target_pieces) = target;
            let divisor = __typekin_within_gcd(source_modulus, target_modulus);
            let step =
                match (source_modulus / divisor).checked_mul(target_modulus) {
                    Some(it) => it,
                    None => {
                        return __TypekinWithin::Budget(u128::MAX);
                    }
                };
            let progressions = step / source_modulus;
            let walks =
                match progressions.checked_mul(source_pieces.len() as u128) {
                    Some(it) => it,
                    None => {
                        return __TypekinWithin::Budget(u128::MAX);
                    }
                };
            let steps = match walks.checked_mul(target_pieces.len() as u128 + 1)
            {
                Some(it) => it,
                None => {
                    return __TypekinWithin::Budget(u128::MAX);
                }
            };
            if steps > __TYPEKIN_WITHIN_BUDGET {
                return __TypekinWithin::Budget(steps);
            }
            let mut least = None;
            let mut index = 0;
            while index < source_pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) =
                    source_pieces[index];
                let mut offset = 0;
                while offset < progressions {
                    if let Some(point) = __typekin_within_walk(
                        (lo_negative, lo),
                        offset * source_modulus,
                        (hi_negative, hi),
                        step,
                        target,
                    ) {
                        least = __typekin_within_least(least, point);
                    }
                    offset += 1;
                }
                index += 1;
            }
            return match least {
                Some(it) => __TypekinWithin::Domain(it.0, it.1),
                None => __TypekinWithin::Proven,
            };
        }
        const fn __typekin_within_outside(
            form: __TypekinWithinForm,
            min: __TypekinWithinValue,
            max: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            let (modulus, pieces) = form;
            let mut least = None;
            let mut index = 0;
            while index < pieces.len() {
                let (_, lo_negative, lo, hi_negative, hi) = pieces[index];
                let (lo, hi) = ((lo_negative, lo), (hi_negative, hi));
                if __typekin_within_less(lo, min) {
                    least = __typekin_within_least(least, lo);
                }
                else if __typekin_within_less(max, hi) {
                    let past = match __typekin_within_after(lo, max, modulus) {
                        Some(it) => it,
                        None => hi,
                    };
                    least = __typekin_within_least(least, past);
                }
                index += 1;
            }
            return least;
        }
        const fn __typekin_within_after(
            start: __TypekinWithinValue,
            bound: __TypekinWithinValue,
            step: u128,
        ) -> Option<__TypekinWithinValue> {
            if __typekin_within_less(bound, start) {
                return Some(start);
            }
            return match __typekin_within_gap(start, bound) {
                Some(gap) => __typekin_within_jump(start, gap, step),
                None => None,
            };
        }
        const fn __typekin_within_jump(
            start: __TypekinWithinValue,
            gap: u128,
            step: u128,
        ) -> Option<__TypekinWithinValue> {
            let jumps = match (gap / step).checked_add(1) {
                Some(it) => it,
                None => return None,
            };
            return match jumps.checked_mul(step) {
                Some(jump) => __typekin_within_add(start, jump),
                None => None,
            };
        }
        const fn __typekin_within_least(
            least: Option<__TypekinWithinValue>,
            value: __TypekinWithinValue,
        ) -> Option<__TypekinWithinValue> {
            return match least {
                Some(it) if !__typekin_within_less(value, it) => Some(it),
                _ => Some(value),
            };
        }
        const fn __typekin_within_walk(
            lo: __TypekinWithinValue,
            offset: u128,
            end: __TypekinWithinValue,
            step: u128,
            target: __TypekinWithinForm,
        ) -> Option<__TypekinWithinValue> {
            let mut point = match __typekin_within_add(lo, offset) {
                Some(it) => it,
                None => return None,
            };
            if __typekin_within_less(end, point) {
                return None;
            }
            let (target_modulus, pieces) = target;
            let residue = __typekin_within_residue(point, target_modulus);
            let mut index = 0;
            while index < pieces.len() && pieces[index].0 < residue {
                index += 1;
            }
            loop {
                while index < pieces.len()
                    && pieces[index].0 == residue
                    && __typekin_within_less(
                        (pieces[index].3, pieces[index].4),
                        point,
                    )
                {
                    index += 1;
                }
                if index == pieces.len()
                    || pieces[index].0 != residue
                    || __typekin_within_less(
                        point,
                        (pieces[index].1, pieces[index].2),
                    )
                {
                    return Some(point);
                }
                let gap = match __typekin_within_gap(
                    point,
                    (pieces[index].3, pieces[index].4),
                ) {
                    Some(it) => it,
                    None => {
                        return Some(point);
                    }
                };
                point = match __typekin_within_jump(point, gap, step) {
                    Some(it) => it,
                    None => {
                        return None;
                    }
                };
                if __typekin_within_less(end, point) {
                    return None;
                }
            }
        }
        const fn __typekin_within_less(
            left: __TypekinWithinValue,
            right: __TypekinWithinValue,
        ) -> bool {
            return match (left.0, right.0) {
                (true, false) => true,
                (false, true) => false,
                (false, false) => left.1 < right.1,
                (true, true) => left.1 > right.1,
            };
        }
        const fn __typekin_within_add(
            value: __TypekinWithinValue,
            delta: u128,
        ) -> Option<__TypekinWithinValue> {
            if !value.0 {
                return match value.1.checked_add(delta) {
                    Some(it) => Some((false, it)),
                    None => None,
                };
            }
            if delta >= value.1 {
                return Some((false, delta - value.1));
            }
            return Some((true, value.1 - delta));
        }
        const fn __typekin_within_gap(
            lo: __TypekinWithinValue,
            hi: __TypekinWithinValue,
        ) -> Option<u128> {
            return match (lo.0, hi.0) {
                (false, false) => hi.1.checked_sub(lo.1),
                (true, true) => lo.1.checked_sub(hi.1),
                (true, false) => lo.1.checked_add(hi.1),
                (false, true) => None,
            };
        }
        const fn __typekin_within_residue(
            value: __TypekinWithinValue,
            modulus: u128,
        ) -> u128 {
            let rest = value.1 % modulus;
            if value.0 && rest != 0 {
                return modulus - rest;
            }
            return rest;
        }
        const fn __typekin_within_gcd(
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
        pub(crate) struct __TypekinWithinText {
            bytes: [u8; 512],
            len: usize,
        }
        impl __TypekinWithinText {
            pub(crate) const fn new() -> Self {
                return Self {
                    bytes: [0; 512],
                    len: 0,
                };
            }
            pub(crate) const fn push(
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
            pub(crate) const fn push_value(
                &mut self,
                value: __TypekinWithinValue,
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
            pub(crate) const fn as_str(&self) -> &str {
                let (text, _) = self.bytes.split_at(self.len);
                return match core::str::from_utf8(text) {
                    Ok(it) => it,
                    Err(_) => "",
                };
            }
        }
        const fn __typekin_within_refute(
            head: &str,
            value: __TypekinWithinValue,
            tail: &str,
        ) -> ! {
            let mut text = __TypekinWithinText::new();
            text.push(head);
            text.push_value(value);
            text.push(tail);
            core::panic!("{}", text.as_str());
        }
        const fn __typekin_within_explain(
            head: &str,
            reason: &str,
        ) -> ! {
            let mut text = __TypekinWithinText::new();
            text.push(head);
            text.push(reason);
            core::panic!("{}", text.as_str());
        }
        const _: () = <Permille>::__TYPEKIN_WITHIN_PROOF_0;
        trait Seal {
            fn conv_permille(self) -> u16;
        }
        trait Make: Seal {
            fn try_make(self) -> Result<Permille, u16>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        trait Within: Seal {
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
                return <Percent>::__typekin_within_v1_raw(self) as u16;
            }
        }
        impl Make for Percent {
            #[inline(always)]
            fn try_make(self) -> Result<Permille, u16> {
                let raw = <Self as Seal>::conv_permille(self);
                return match Permille::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        impl Within for Percent {
            #[doc = " Cannot fail validation: every value of `Percent` lies in the domain of `Permille` (proven by rustc at compile time)."]
            #[inline(always)]
            fn make(self) -> Permille {
                let raw = <Self as Seal>::conv_permille(self);
                return Permille::_within(raw);
            }
        }
        impl Make for Permille {
            #[inline(always)]
            fn try_make(self) -> Result<Permille, u16> {
                let raw = <Self as Seal>::conv_permille(self);
                return match Permille::_or_err(Some(raw)) {
                    Ok(it) => Ok(it),
                    Err(_) => Err(raw),
                };
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_permille(self) -> u16 {
                return self as u16;
            }
        }
        impl Bit for u16 {}
        impl Math for u16 {}
        impl Rel for u16 {}
        impl Permille {
            #[doc = r" The number of bits in the wrapped primitive integer."]
            pub const BITS: u32 = u16::BITS;
        }
        impl Permille {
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
            pub fn cast_signed(self) -> i16 {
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
        impl Permille {
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Permille, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Permille
            where
                T: Within,
            {
                return <T as Within>::make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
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
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as u16;
                return if s == r && true { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                let s = t as u16;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub(self) fn _add(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_add(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _sub(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_sub(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _mul(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_mul(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _div(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_div(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _rem(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = lhs.checked_rem(rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _bitand(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs & rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _bitor(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs | rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _bitxor(
                &self,
                rhs: u16,
            ) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = Some(lhs ^ rhs);
                return Self::_or_err(it);
            }
            #[inline(always)]
            pub(self) fn _shl(
                &self,
                rhs: usize,
            ) -> Result<Self, Option<u16>> {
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
            ) -> Result<Self, Option<u16>> {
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
            pub(self) fn _not(&self) -> Result<Self, Option<u16>> {
                let lhs = Self::raw(*self);
                let it = Some(!lhs);
                return Self::_or_err(it);
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) const fn _eq(
                self,
                rhs: u16,
            ) -> bool {
                let lhs = Self::raw(self);
                return lhs == rhs;
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) fn _cmp(
                self,
                rhs: u16,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(self);
                return PartialOrd::partial_cmp(&lhs, &rhs).unwrap();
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
            #[doc = r" Builds a value from a `Within` friend, whose every value"]
            #[doc = r" lies in the domain (proven at compile time); debug builds"]
            #[doc = r" still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub(self) fn _within(raw: u16) -> Self {
                debug_assert!((raw <= (1000)), "typekin within proof violated",);
                return Self(raw);
            }
            #[doc(hidden)]
            const __TYPEKIN_WITHIN_PROOF_0: () = {
                if let Some(table) = <Percent>::__TYPEKIN_WITHIN_V1_TABLE {
                    let signed: bool = <Percent>::__TYPEKIN_WITHIN_V1_RAW.0;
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
                                __typekin_within_refute(
                                    "`Percent` is not within `Permille`: ",
                                    counterexample,
                                    " does not fit `u16`",
                                );
                            }
                            let value = raw as u16;
                            if !(value <= 1000) {
                                __typekin_within_refute(
                                    "`Percent` is not within `Permille`: ",
                                    counterexample,
                                    " is outside the domain of `Permille`",
                                );
                            }
                        }
                        index += 1;
                    }
                }
                else {
                    match <Percent>::__TYPEKIN_WITHIN_V1_FORM {
                        Some(source) => {
                            match __typekin_within_subset(
                                source,
                                (
                                    1u128,
                                    &[(0u128, false, 0u128, false, 1000u128)],
                                ),
                                (false, 0u128),
                                (false, u16::MAX as u128),
                            ) {
                                __TypekinWithin::Proven => {}
                                __TypekinWithin::Range(negative, magnitude) => {
                                    __typekin_within_refute(
                                        "`Percent` is not within `Permille`: ",
                                        (negative, magnitude),
                                        " does not fit `u16`",
                                    )
                                }
                                __TypekinWithin::Domain(
                                    negative,
                                    magnitude,
                                ) => __typekin_within_refute(
                                    "`Percent` is not within `Permille`: ",
                                    (negative, magnitude),
                                    " is outside the domain of `Permille`",
                                ),
                                __TypekinWithin::Budget(needed) => {
                                    __typekin_within_refute(
                                        "cannot prove `Percent` within `Permille`: the check needs ",
                                        (false, needed),
                                        " steps, above the subdomain proof budget of 65536",
                                    )
                                }
                            }
                        }
                        None => __typekin_within_explain(
                            "cannot prove `Percent` within `Permille`: ",
                            <Percent>::__TYPEKIN_WITHIN_V1_WHY,
                        ),
                    }
                }
            };
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_RAW: (bool, u32) = (false, u16::BITS);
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
            pub const fn __typekin_within_v1_raw(self) -> u16 {
                return self.0;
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
        #[allow(clippy::unnecessary_cast)]
        impl Permille {
            #[must_use]
            #[inline(always)]
            pub const fn lo8(self) -> u8 {
                return self.byte0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi8(self) -> u8 {
                return self.byte1();
            }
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
                    Ok(value) => value,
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
        impl Into<usize> for Permille {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<isize> for Permille {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u16> for Permille {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Permille {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Permille {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Permille {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i32> for Permille {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Permille {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Permille {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Permille {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Permille {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<isize> for Permille {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return Self::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Permille {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<i8> for Permille {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return Self::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Permille {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return Self::try_into_i16(self);
            }
        }
        impl core::fmt::Debug for Permille {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Permille").field(&self.0).finish();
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
                return core::hash::Hash::hash(&self.0, state);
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
        impl core::ops::Add for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn add(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._add(rhs.0);
            }
        }
        impl<T> core::ops::Add<T> for Permille
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._add(it);
            }
        }
        impl core::ops::Sub for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._sub(rhs.0);
            }
        }
        impl<T> core::ops::Sub<T> for Permille
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._sub(it);
            }
        }
        impl core::ops::Mul for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._mul(rhs.0);
            }
        }
        impl<T> core::ops::Mul<T> for Permille
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._mul(it);
            }
        }
        impl core::ops::Div for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn div(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._div(rhs.0);
            }
        }
        impl<T> core::ops::Div<T> for Permille
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._div(it);
            }
        }
        impl core::ops::Rem for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._rem(rhs.0);
            }
        }
        impl<T> core::ops::Rem<T> for Permille
        where
            T: Math + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn rem(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._rem(it);
            }
        }
        impl core::ops::BitAnd for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitand(rhs.0);
            }
        }
        impl<T> core::ops::BitAnd<T> for Permille
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._bitand(it);
            }
        }
        impl core::ops::BitOr for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitor(rhs.0);
            }
        }
        impl<T> core::ops::BitOr<T> for Permille
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._bitor(it);
            }
        }
        impl core::ops::BitXor for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Self,
            ) -> Self::Output {
                return self._bitxor(rhs.0);
            }
        }
        impl<T> core::ops::BitXor<T> for Permille
        where
            T: Bit + Seal,
        {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let it = Seal::conv_permille(rhs);
                return self._bitxor(it);
            }
        }
        impl core::ops::Shl<usize> for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shl(rhs);
            }
        }
        impl core::ops::Shr<usize> for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self._shr(rhs);
            }
        }
        impl core::ops::Not for Permille {
            type Output = Result<Self, Option<u16>>;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self._not();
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
        impl<T> PartialEq<T> for Permille
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &T,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_permille(*rhs);
                return lhs == rhs;
            }
        }
        impl<T> PartialOrd<T> for Permille
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &T,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_permille(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) < Seal::conv_permille(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) <= Seal::conv_permille(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) > Seal::conv_permille(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) >= Seal::conv_permille(*rhs);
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
        impl PartialEq<Permille> for u16 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Permille,
            ) -> bool {
                return *self == Permille::raw(*rhs);
            }
        }
        impl PartialOrd<Permille> for u16 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Permille,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Permille::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Permille,
            ) -> bool {
                return *self < Permille::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Permille,
            ) -> bool {
                return *self <= Permille::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Permille,
            ) -> bool {
                return *self > Permille::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Permille,
            ) -> bool {
                return *self >= Permille::raw(*rhs);
            }
        }
    };
}
#[allow(unused_imports)]
use __permille::Permille;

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
