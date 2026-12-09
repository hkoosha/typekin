//! Saturating arithmetic stops at the ends of the domain, not of the
//! primitive: no result is ever rejected, so no operator panics on one.

#[doc(hidden)]
mod __volume {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct Volume(__VolumeStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum __VolumeStorage {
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
    impl __VolumeStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " Builds a [`Volume`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `volume!(value)` uses a `const` item, checked by `cargo check`; `volume!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! volume {
        (const $value: expr) => {
            const {
                match Volume::try_make($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_1869cced74f175d0();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Volume: literal not in 1..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: Volume = match Volume::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_1869cced74f175d0();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Volume: literal not in 1..=100: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use volume;
    impl Volume {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_1869cced74f175d0(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Volume>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Volume>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_volume(self) -> u8;
        }
        trait Make: Seal {
            fn make(self) -> Volume;

            fn try_make(self) -> Result<Volume, u8>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Volume {
            #[inline(always)]
            fn conv_volume(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Volume {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Volume {
                let raw = <Self as Seal>::conv_volume(self);
                return Volume::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Volume, u8> {
                let raw = <Self as Seal>::conv_volume(self);
                return Volume::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: Volume,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Volume,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: Volume,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Volume,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: Volume,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Volume,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: Volume,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Volume,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Volume {
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
        }
        impl Volume {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Volume
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Volume, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, u8>
            where
                F: FnOnce(u8) -> u8,
            {
                let value = function(Self::raw(self));
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = __VolumeStorage::__typekin_store(value)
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
                    if let Some(value) = __VolumeStorage::__typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("Volume: map result not in 1..=100")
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
            pub const DOMAIN: &'static str = "1..=100";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __VolumeStorage::__typekin_store(1) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __VolumeStorage::__typekin_store(100) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            #[doc = " `raw` clamped into the domain `1..=100`: `raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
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
                debug_assert!(
                    ((raw >= (1)) & (raw <= (100))),
                    "typekin clamp violated",
                );
                return Self(match __VolumeStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            }
            #[doc = " `value` rounded half away from zero, then clamped into the domain `1..=100`; `None` only for NaN, and the infinities clamp to the ends."]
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
                else if raw > 100 {
                    100
                }
                else {
                    raw
                };
                debug_assert!(
                    ((raw >= (1)) & (raw <= (100))),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __VolumeStorage::__typekin_store(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "Volume: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = __VolumeStorage::__typekin_store(it) {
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
                    if let Some(value) = __VolumeStorage::__typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Volume: value not in 1..=100")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = __VolumeStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    ((raw >= (1)) & (raw <= (100))),
                    "typekin closure proof violated",
                );
                return Self(match __VolumeStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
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
            )> = Some((1u128, &[(0u128, false, 1u128, false, 100u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = (value >= 1) & (value <= 100);
                    index += 1;
                }
                Some(table)
            };
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = __VolumeStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = __VolumeStorage::__typekin_store(value)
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
        impl Volume {}
        impl core::str::FromStr for Volume {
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
                    if let Some(value) = __VolumeStorage::__typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl Into<usize> for Volume {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Volume {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Volume {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Volume {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Volume {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Volume {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Volume {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Volume {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Volume {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Volume {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Volume {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Volume {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Volume {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Volume {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Volume {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Volume").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for Volume {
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
        impl Eq for Volume {}
        impl Ord for Volume {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Add<T> for Volume
        where
            T: AddRhs,
        {
            type Output = <T as AddRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as AddRhs>::add(self, rhs);
            }
        }
        impl AddRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Volume,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                let value = {
                    let raw = lhs.saturating_add(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Volume,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::AddAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Volume,
            ) {
                *self = <Volume as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Volume,
                rhs: T,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                let value = {
                    let raw = lhs.saturating_add(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Volume,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::AddAssign<T> for Volume
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as AddRhs>::add(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Sub<T> for Volume
        where
            T: SubRhs,
        {
            type Output = <T as SubRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as SubRhs>::sub(self, rhs);
            }
        }
        impl SubRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Volume,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                let value = {
                    let raw = lhs.saturating_sub(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Volume,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::SubAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Volume,
            ) {
                *self = <Volume as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Volume,
                rhs: T,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                let value = {
                    let raw = lhs.saturating_sub(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Volume,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::SubAssign<T> for Volume
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as SubRhs>::sub(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Mul<T> for Volume
        where
            T: MulRhs,
        {
            type Output = <T as MulRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as MulRhs>::mul(self, rhs);
            }
        }
        impl MulRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Volume,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                let value = {
                    let raw = lhs.saturating_mul(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Volume,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::MulAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Volume,
            ) {
                *self = <Volume as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Volume,
                rhs: T,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                let value = {
                    let raw = lhs.saturating_mul(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Volume,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::MulAssign<T> for Volume
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as MulRhs>::mul(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Div<T> for Volume
        where
            T: DivRhs,
        {
            type Output = <T as DivRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as DivRhs>::div(self, rhs);
            }
        }
        impl DivRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Volume,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                let value = {
                    let raw = lhs.saturating_div(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Volume,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::DivAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Volume,
            ) {
                *self = <Volume as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Volume,
                rhs: T,
            ) -> Self::Output {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                let value = {
                    let raw = lhs.saturating_div(rhs);
                    let raw = if raw < 1 {
                        1
                    }
                    else if raw > 100 {
                        100
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Volume::_proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Volume,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(lhs);
                let rhs = Seal::conv_volume(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Volume::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::DivAssign<T> for Volume
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as DivRhs>::div(*self, rhs);
            }
        }
        impl core::fmt::Binary for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialOrd for Volume {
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
use __volume::Volume;
#[allow(unused_imports)]
use __volume::volume;

#[doc(hidden)]
mod __balance {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct Balance(__BalanceStorage);

    #[allow(unused_imports)]
    use super::*;
    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(i16)]
    enum __BalanceStorage {
        M50 = -50,
        M49 = -49,
        M48 = -48,
        M47 = -47,
        M46 = -46,
        M45 = -45,
        M44 = -44,
        M43 = -43,
        M42 = -42,
        M41 = -41,
        M40 = -40,
        M39 = -39,
        M38 = -38,
        M37 = -37,
        M36 = -36,
        M35 = -35,
        M34 = -34,
        M33 = -33,
        M32 = -32,
        M31 = -31,
        M30 = -30,
        M29 = -29,
        M28 = -28,
        M27 = -27,
        M26 = -26,
        M25 = -25,
        M24 = -24,
        M23 = -23,
        M22 = -22,
        M21 = -21,
        M20 = -20,
        M19 = -19,
        M18 = -18,
        M17 = -17,
        M16 = -16,
        M15 = -15,
        M14 = -14,
        M13 = -13,
        M12 = -12,
        M11 = -11,
        M10 = -10,
        M9 = -9,
        M8 = -8,
        M7 = -7,
        M6 = -6,
        M5 = -5,
        M4 = -4,
        M3 = -3,
        M2 = -2,
        M1 = -1,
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
    }
    impl __BalanceStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(raw: i16) -> Option<Self> {
            if (-50 <= raw) & (raw <= 50) {
                return Some(unsafe { core::mem::transmute::<i16, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " Builds a [`Balance`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `balance!(value)` uses a `const` item, checked by `cargo check`; `balance!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! balance {
        (const $value: expr) => {
            const {
                match Balance::try_make($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_bae56eff79dcc134();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Balance: literal not in -50..=50: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: Balance = match Balance::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_bae56eff79dcc134();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Balance: literal not in -50..=50: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use balance;
    impl Balance {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_bae56eff79dcc134(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Balance>() == size_of::<i16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Balance>() == align_of::<i16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_balance(self) -> i16;
        }
        trait Make: Seal {
            fn make(self) -> Balance;

            fn try_make(self) -> Result<Balance, i16>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Balance {
            #[inline(always)]
            fn conv_balance(self) -> i16 {
                return Self::raw(self);
            }
        }
        impl Make for Balance {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Balance {
                let raw = <Self as Seal>::conv_balance(self);
                return Balance::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Balance, i16> {
                let raw = <Self as Seal>::conv_balance(self);
                return Balance::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: Balance,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Balance,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: Balance,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Balance,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: Balance,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Balance,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: Balance,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Balance,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Balance {
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_neg() {
                    Some(value) => Self::_make_proven(value),
                    None => None,
                };
            }
        }
        impl Balance {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Balance
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Balance, i16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i16 {
                return self.0 as i16;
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
            pub fn try_map<F>(
                self,
                function: F,
            ) -> Result<Self, i16>
            where
                F: FnOnce(i16) -> i16,
            {
                let value = function(Self::raw(self));
                if (value >= -50) & (value <= 50) {
                    if let Some(value) =
                        __BalanceStorage::__typekin_store(value)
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
                F: FnOnce(i16) -> i16,
            {
                let value = function(Self::raw(self));
                if (value >= -50) & (value <= 50) {
                    if let Some(value) =
                        __BalanceStorage::__typekin_store(value)
                    {
                        return Self(value);
                    }
                }
                core::panic!("Balance: map result not in -50..=50")
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                let s = t as i16;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                let s = t as i16;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                let s = t as i16;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                let s = t as i16;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                let s = t as i16;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                let s = t as i16;
                return if s == r && r >= 0 { Ok(t) } else { Err(()) };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "-50..=50";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __BalanceStorage::__typekin_store(-50) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __BalanceStorage::__typekin_store(50) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            #[doc = " `raw` clamped into the domain `-50..=50`: `raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: i16) -> Self {
                let raw = if raw < -50 {
                    -50
                }
                else if raw > 50 {
                    50
                }
                else {
                    raw
                };
                debug_assert!(
                    ((raw >= (-50)) & (raw <= (50))),
                    "typekin clamp violated",
                );
                return Self(match __BalanceStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            }
            #[doc = " `value` rounded half away from zero, then clamped into the domain `-50..=50`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let raw = rounded as i16;
                let raw = if raw < -50 {
                    -50
                }
                else if raw > 50 {
                    50
                }
                else {
                    raw
                };
                debug_assert!(
                    ((raw >= (-50)) & (raw <= (50))),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __BalanceStorage::__typekin_store(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "Balance: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(it: i16) -> Result<Self, i16> {
                if (it >= -50) & (it <= 50) {
                    if let Some(value) = __BalanceStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: i16) -> Self {
                if (it >= -50) & (it <= 50) {
                    if let Some(value) = __BalanceStorage::__typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Balance: value not in -50..=50")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: i16) -> Result<Self, i16> {
                if (it >= -50) & (it <= 50) {
                    if let Some(value) = __BalanceStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: i16) -> Self {
                debug_assert!(
                    ((raw >= (-50)) & (raw <= (50))),
                    "typekin closure proof violated",
                );
                return Self(match __BalanceStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (true, i16::BITS);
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
            )> = Some((1u128, &[(0u128, true, 50u128, false, 50u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: i16) -> Option<Self> {
                if (value >= -50) & (value <= 50) {
                    if let Some(value) =
                        __BalanceStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: i16) -> Option<Self> {
                if (value >= -50) & (value <= 50) {
                    if let Some(value) =
                        __BalanceStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: i16) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Balance {}
        impl core::str::FromStr for Balance {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <i16 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if (value >= -50) & (value <= 50) {
                    if let Some(value) =
                        __BalanceStorage::__typekin_store(value)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl Into<isize> for Balance {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<i8> for Balance {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Balance {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Balance {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Balance {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Balance {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Balance {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Balance {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<usize> for Balance {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return Self::try_into_usize(self);
            }
        }
        impl TryInto<u8> for Balance {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return Self::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Balance {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return Self::try_into_u16(self);
            }
        }
        impl TryInto<u32> for Balance {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return Self::try_into_u32(self);
            }
        }
        impl TryInto<u64> for Balance {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return Self::try_into_u64(self);
            }
        }
        impl TryInto<u128> for Balance {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return Self::try_into_u128(self);
            }
        }
        impl core::fmt::Debug for Balance {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Balance")
                    .field(&(self.0 as i16))
                    .finish();
            }
        }
        impl core::hash::Hash for Balance {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as i16), state);
            }
        }
        impl Eq for Balance {}
        impl Ord for Balance {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Add<T> for Balance
        where
            T: AddRhs,
        {
            type Output = <T as AddRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as AddRhs>::add(self, rhs);
            }
        }
        impl AddRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Balance,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                let value = {
                    let raw = lhs.saturating_add(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Balance,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Balance::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::AddAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Balance,
            ) {
                *self = <Balance as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Balance,
                rhs: T,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                let value = {
                    let raw = lhs.saturating_add(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                lhs: Balance,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Balance::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::AddAssign<T> for Balance
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as AddRhs>::add(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Sub<T> for Balance
        where
            T: SubRhs,
        {
            type Output = <T as SubRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as SubRhs>::sub(self, rhs);
            }
        }
        impl SubRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Balance,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                let value = {
                    let raw = lhs.saturating_sub(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Balance,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Balance::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::SubAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Balance,
            ) {
                *self = <Balance as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Balance,
                rhs: T,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                let value = {
                    let raw = lhs.saturating_sub(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                lhs: Balance,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Balance::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::SubAssign<T> for Balance
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as SubRhs>::sub(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Mul<T> for Balance
        where
            T: MulRhs,
        {
            type Output = <T as MulRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as MulRhs>::mul(self, rhs);
            }
        }
        impl MulRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Balance,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                let value = {
                    let raw = lhs.saturating_mul(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Balance,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Balance::_make(value),
                    None => None,
                };
            }
        }
        impl core::ops::MulAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Balance,
            ) {
                *self = <Balance as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Balance,
                rhs: T,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                let value = {
                    let raw = lhs.saturating_mul(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                lhs: Balance,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Balance::_make(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::MulAssign<T> for Balance
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as MulRhs>::mul(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl<T> core::ops::Div<T> for Balance
        where
            T: DivRhs,
        {
            type Output = <T as DivRhs>::Output;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return <T as DivRhs>::div(self, rhs);
            }
        }
        impl DivRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Balance,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                let value = {
                    let raw = lhs.saturating_div(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Balance,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Balance::_make_proven(value),
                    None => None,
                };
            }
        }
        impl core::ops::DivAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Balance,
            ) {
                *self = <Balance as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Balance,
                rhs: T,
            ) -> Self::Output {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                let value = {
                    let raw = lhs.saturating_div(rhs);
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                let value = Balance::_proven(value);
                return value;
            }
            type Value = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                lhs: Balance,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(lhs);
                let rhs = Seal::conv_balance(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Balance::_make_proven(value),
                    None => None,
                };
            }
        }
        impl<T> core::ops::DivAssign<T> for Balance
        where
            T: Math + Seal,
        {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = <T as DivRhs>::div(*self, rhs);
            }
        }
        impl core::ops::Neg for Balance {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = {
                    let raw = lhs.saturating_neg();
                    let raw = if raw < -50 {
                        -50
                    }
                    else if raw > 50 {
                        50
                    }
                    else {
                        raw
                    };
                    raw
                };
                return Self::_proven(value);
            }
        }
        impl core::fmt::Binary for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialOrd for Balance {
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
use __balance::Balance;
#[allow(unused_imports)]
use __balance::balance;

fn main() {
    let loud = Volume::try_make(90).unwrap();
    let quiet = Volume::try_make(5).unwrap();
    let step = Volume::try_make(20).unwrap();

    assert_eq!(loud + step, Volume::MAX);
    assert_eq!(quiet - Volume::try_make(10).unwrap(), Volume::MIN);
    assert_eq!((quiet + step).raw(), 25);
    assert_eq!(loud * step, Volume::MAX);
    assert_eq!((loud / step).raw(), 4);

    // `checked_*` keeps core's meaning: `None` where `+` would saturate.
    assert_eq!(loud.checked_add(step), None);

    let mut volume = quiet;
    volume += step;
    volume *= step;
    assert_eq!(volume, Volume::MAX);

    let left = Balance::try_make(-40).unwrap();
    let right = Balance::try_make(30).unwrap();
    assert_eq!(left - right, Balance::MIN);
    assert_eq!(-left + right, Balance::MAX);
    println!(
        "volume in {}, balance in {}",
        Volume::DOMAIN,
        Balance::DOMAIN
    );
}
