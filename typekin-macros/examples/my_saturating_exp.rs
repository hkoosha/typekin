//! Saturating arithmetic stops at the ends of the domain, not of the
//! primitive: no result is ever rejected, so no operator panics on one.

#[doc(hidden)]
mod __volume {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=100`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `1..=100`: only the bit patterns of `1..=100` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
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
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (1 <= __raw) & (__raw <= 100) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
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
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_1869cced74f175d0();
                        __value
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
            const __TYPEKIN_LIT_1869CCED74F175D0: Volume =
                match Volume::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_1869cced74f175d0();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Volume: literal not in 1..=100: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_1869CCED74F175D0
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
        trait __Seal {
            fn conv_volume(self) -> u8;
        }
        trait __Make: __Seal {
            fn make(self) -> Volume;

            fn try_make(self) -> Result<Volume, u8>;
        }
        trait __Math: __Seal {}
        impl __Seal for Volume {
            #[inline(always)]
            fn conv_volume(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for Volume {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Volume {
                let __raw = <Self as __Seal>::conv_volume(self);
                return Volume::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Volume, u8> {
                let __raw = <Self as __Seal>::conv_volume(self);
                return Volume::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __AddRhs {
            type Output;
            fn add(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __DivRhs {
            type Output;
            fn div(
                __lhs: Volume,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Volume,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Volume {
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
        }
        impl Volume {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Volume
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Volume, u8>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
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
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_isize(self) -> isize {
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u8(self) -> u8 {
                let __it = Self::raw(self);
                return __it as u8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let __it = Self::raw(self);
                return __it as u16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u32(self) -> u32 {
                let __it = Self::raw(self);
                return __it as u32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u64(self) -> u64 {
                let __it = Self::raw(self);
                return __it as u64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u128(self) -> u128 {
                let __it = Self::raw(self);
                return __it as u128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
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
            ) -> Result<Self, u8>
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if (__value >= 1) & (__value <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u8) -> u8,
            {
                let __value = __function(Self::raw(self));
                if (__value >= 1) & (__value <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Self(__value);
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
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __VolumeStorage::__typekin_store(100) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `1..=100`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 100 {
                    100
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (100))),
                    "typekin clamp violated",
                );
                return Self(match __VolumeStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..=100`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
                    let __fraction = __value - __whole;
                    if __fraction >= 0.5 {
                        __whole + 1.0
                    }
                    else if __fraction <= -0.5 {
                        __whole - 1.0
                    }
                    else {
                        __whole
                    }
                }
                else {
                    __value
                };
                let __raw = __rounded as u8;
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 100 {
                    100
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (100))),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __VolumeStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Volume: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                if (__it >= 1) & (__it <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Volume: value not in 1..=100")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u8) -> Self {
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (100))),
                    "typekin closure proof violated",
                );
                return Self(match __VolumeStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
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
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = (__value >= 1) & (__value <= 100);
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: u8) -> Option<Self> {
                if (__value >= 1) & (__value <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                if (__value >= 1) & (__value <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u8) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Volume {}
        impl core::str::FromStr for Volume {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u8 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if (__value >= 1) & (__value <= 100) {
                    if let Some(__value) =
                        __VolumeStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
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
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Volume")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Volume {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), __state);
            }
        }
        impl Eq for Volume {}
        impl Ord for Volume {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_add(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_add(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        impl __SubRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_sub(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_sub(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        impl __MulRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_mul(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_mul(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        impl __DivRhs for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_div(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Volume,
                __rhs: Volume,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = Volume::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Volume> for Volume {
            type Output = Volume;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Volume,
            ) -> Self::Output {
                return <Volume as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Volume> for Volume {
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Volume,
            ) {
                *self = <Volume as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the domain `1..=100` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Volume,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_div(__rhs);
                    let __raw = if __raw < 1 {
                        1
                    }
                    else if __raw > 100 {
                        100
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Volume::_proven(__value);
                return __value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Volume,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Volume::raw(__lhs);
                let __rhs = __Seal::conv_volume(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Volume::_make(__value),
                    None => None,
                };
            }
        }
        impl core::fmt::Binary for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Volume {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialOrd for Volume {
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
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `-50..=50`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(i16)]` enum over `-50..=50`: only the bit patterns of `-50..=50` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `i16` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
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
        const fn __typekin_store(__raw: i16) -> Option<Self> {
            if (-50 <= __raw) & (__raw <= 50) {
                return Some(unsafe {
                    core::mem::transmute::<i16, Self>(__raw)
                });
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
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_bae56eff79dcc134();
                        __value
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
            const __TYPEKIN_LIT_BAE56EFF79DCC134: Balance =
                match Balance::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_bae56eff79dcc134();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Balance: literal not in -50..=50: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_BAE56EFF79DCC134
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
        trait __Seal {
            fn conv_balance(self) -> i16;
        }
        trait __Make: __Seal {
            fn make(self) -> Balance;

            fn try_make(self) -> Result<Balance, i16>;
        }
        trait __Math: __Seal {}
        impl __Seal for Balance {
            #[inline(always)]
            fn conv_balance(self) -> i16 {
                return Self::raw(self);
            }
        }
        impl __Make for Balance {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Balance {
                let __raw = <Self as __Seal>::conv_balance(self);
                return Balance::_or_panic(__raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Balance, i16> {
                let __raw = <Self as __Seal>::conv_balance(self);
                return Balance::_try_make(__raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __AddRhs {
            type Output;
            fn add(
                __lhs: Balance,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                __lhs: Balance,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __SubRhs {
            type Output;
            fn sub(
                __lhs: Balance,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                __lhs: Balance,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __MulRhs {
            type Output;
            fn mul(
                __lhs: Balance,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                __lhs: Balance,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait __DivRhs {
            type Output;
            fn div(
                __lhs: Balance,
                __rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                __lhs: Balance,
                __rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Balance {
            #[must_use]
            #[inline(always)]
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[track_caller]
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
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_neg(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                return match __lhs.checked_neg() {
                    Some(__value) => Self::_make_proven(__value),
                    None => None,
                };
            }
        }
        impl Balance {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Balance
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Balance, i16>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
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
                let __it = Self::raw(self);
                return __it as isize;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i8(self) -> i8 {
                let __it = Self::raw(self);
                return __it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let __it = Self::raw(self);
                return __it as i16;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let __it = Self::raw(self);
                return __it as i32;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i64(self) -> i64 {
                let __it = Self::raw(self);
                return __it as i64;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let __it = Self::raw(self);
                return __it as f32;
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
            ) -> Result<Self, i16>
            where
                __F: FnOnce(i16) -> i16,
            {
                let __value = __function(Self::raw(self));
                if (__value >= -50) & (__value <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(i16) -> i16,
            {
                let __value = __function(Self::raw(self));
                if (__value >= -50) & (__value <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__value)
                    {
                        return Self(__value);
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
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as i16;
                return if __s == __r && __r >= 0 {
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
                let __s = __t as i16;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as i16;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                let __s = __t as i16;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let __r = Self::raw(self);
                let __t = __r as u64;
                let __s = __t as i16;
                return if __s == __r && __r >= 0 {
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
                let __s = __t as i16;
                return if __s == __r && __r >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "-50..=50";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __BalanceStorage::__typekin_store(-50) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __BalanceStorage::__typekin_store(50) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `-50..=50`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: i16) -> Self {
                let __raw = if __raw < -50 {
                    -50
                }
                else if __raw > 50 {
                    50
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (-50)) & (__raw <= (50))),
                    "typekin clamp violated",
                );
                return Self(match __BalanceStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `-50..=50`; `None` only for NaN, and the infinities clamp to the ends."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn from_f64_clamped(__value: f64) -> Option<Self> {
                if __value.is_nan() {
                    return None;
                }
                let __rounded = if __value > -4503599627370496.0
                    && __value < 4503599627370496.0
                {
                    let __whole = __value as i64 as f64;
                    let __fraction = __value - __whole;
                    if __fraction >= 0.5 {
                        __whole + 1.0
                    }
                    else if __fraction <= -0.5 {
                        __whole - 1.0
                    }
                    else {
                        __whole
                    }
                }
                else {
                    __value
                };
                let __raw = __rounded as i16;
                let __raw = if __raw < -50 {
                    -50
                }
                else if __raw > 50 {
                    50
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (-50)) & (__raw <= (50))),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __BalanceStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Balance: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: i16) -> Result<Self, i16> {
                if (__it >= -50) & (__it <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: i16) -> Self {
                if (__it >= -50) & (__it <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Balance: value not in -50..=50")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: i16) -> Result<Self, i16> {
                if (__it >= -50) & (__it <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: i16) -> Self {
                debug_assert!(
                    ((__raw >= (-50)) & (__raw <= (50))),
                    "typekin closure proof violated",
                );
                return Self(match __BalanceStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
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
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(__value: i16) -> Option<Self> {
                if (__value >= -50) & (__value <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: i16) -> Option<Self> {
                if (__value >= -50) & (__value <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: i16) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Balance {}
        impl core::str::FromStr for Balance {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <i16 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                if (__value >= -50) & (__value <= 50) {
                    if let Some(__value) =
                        __BalanceStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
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
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Balance")
                    .field(&(self.0 as i16))
                    .finish();
            }
        }
        impl core::hash::Hash for Balance {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as i16), __state);
            }
        }
        impl Eq for Balance {}
        impl Ord for Balance {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl __AddRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_add(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Balance::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Balance> for Balance {
            type Output = Balance;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Balance,
            ) -> Self::Output {
                return <Balance as __AddRhs>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Balance,
            ) {
                *self = <Balance as __AddRhs>::add(*self, __rhs);
            }
        }
        impl<__T> __AddRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn add(
                __lhs: Balance,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_add(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                __lhs: Balance,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                return match __lhs.checked_add(__rhs) {
                    Some(__value) => Balance::_make(__value),
                    None => None,
                };
            }
        }
        impl __SubRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_sub(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Balance::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Balance> for Balance {
            type Output = Balance;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Balance,
            ) -> Self::Output {
                return <Balance as __SubRhs>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Balance,
            ) {
                *self = <Balance as __SubRhs>::sub(*self, __rhs);
            }
        }
        impl<__T> __SubRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                __lhs: Balance,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_sub(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                __lhs: Balance,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                return match __lhs.checked_sub(__rhs) {
                    Some(__value) => Balance::_make(__value),
                    None => None,
                };
            }
        }
        impl __MulRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_mul(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Balance::_make(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Balance> for Balance {
            type Output = Balance;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Balance,
            ) -> Self::Output {
                return <Balance as __MulRhs>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Balance,
            ) {
                *self = <Balance as __MulRhs>::mul(*self, __rhs);
            }
        }
        impl<__T> __MulRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                __lhs: Balance,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_mul(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                __lhs: Balance,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                return match __lhs.checked_mul(__rhs) {
                    Some(__value) => Balance::_make(__value),
                    None => None,
                };
            }
        }
        impl __DivRhs for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_div(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Balance,
                __rhs: Balance,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = Balance::raw(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Balance::_make_proven(__value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Balance> for Balance {
            type Output = Balance;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Balance,
            ) -> Self::Output {
                return <Balance as __DivRhs>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Balance> for Balance {
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Balance,
            ) {
                *self = <Balance as __DivRhs>::div(*self, __rhs);
            }
        }
        impl<__T> __DivRhs for __T
        where
            __T: __Math + __Seal,
        {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn div(
                __lhs: Balance,
                __rhs: __T,
            ) -> Self::Output {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                let __value = {
                    let __raw = __lhs.saturating_div(__rhs);
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                let __value = Balance::_proven(__value);
                return __value;
            }
            type Value = Balance;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                __lhs: Balance,
                __rhs: __T,
            ) -> Option<Self::Value> {
                let __lhs = Balance::raw(__lhs);
                let __rhs = __Seal::conv_balance(__rhs);
                return match __lhs.checked_div(__rhs) {
                    Some(__value) => Balance::_make_proven(__value),
                    None => None,
                };
            }
        }
        impl core::ops::Neg for Balance {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the domain `-50..=50` at every pointer width (proven by typekin at expansion)."]
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let __lhs = Self::raw(self);
                let __value = {
                    let __raw = __lhs.saturating_neg();
                    let __raw = if __raw < -50 {
                        -50
                    }
                    else if __raw > 50 {
                        50
                    }
                    else {
                        __raw
                    };
                    __raw
                };
                return Self::_proven(__value);
            }
        }
        impl core::fmt::Binary for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Balance {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialOrd for Balance {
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
