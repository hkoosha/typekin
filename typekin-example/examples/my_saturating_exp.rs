// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Saturating arithmetic stops at the ends of the domain, not of the
//! primitive: no result is ever rejected, so no operator panics on one.

use typekin::prelude::*;

#[doc(hidden)]
mod volume {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=100`, storage = `#[repr(u8)]` enum"]
    pub(super) struct Volume(VolumeStorage);

    #[doc(hidden)]
    pub struct VolumeItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(u8)]
    enum VolumeStorage {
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
    impl VolumeStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 100) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " A compile-time checked [`Volume`] literal."]
    #[allow(unused_macros)]
    macro_rules! volume {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Volume::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Volume as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 1759162449706186192u64
                            );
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
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_1869CCED74F175D0: Volume = {
                #[allow(clippy::redundant_pattern)]
                let value = match Volume::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Volume as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 1759162449706186192u64
                        );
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
                value
            };
            TYPEKIN_LIT_1869CCED74F175D0
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use volume;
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
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Volume, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Volume {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
        {
        }
        impl MathRhs<Volume> for Volume {}
        impl Volume {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Volume
            where
                T: typekin::facet::Make<Volume, Token>,
            {
                return <T as typekin::facet::Make<Volume, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Volume, u8>
            where
                T: typekin::facet::TryMake<Volume, Token, Rejection = u8>,
            {
                return <T as typekin::facet::TryMake<Volume, Token>>::try_make(
                    it,
                );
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
            #[doc = " Clamps the value to the type's domain."]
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
                    self::VolumeItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match VolumeStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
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
                    self::VolumeItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match VolumeStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = VolumeStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl VolumeItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 100);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> Volume {
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = VolumeStorage::store(it) {
                        return Volume(value);
                    }
                }
                core::panic!("Volume: value not in 1..=100")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> Volume {
                debug_assert!(
                    self::VolumeItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Volume(match VolumeStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Volume: value outside the stored range")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn make(value: u8) -> Option<Volume> {
                if (value >= 1) & (value <= 100) {
                    if let Some(value) = VolumeStorage::store(value) {
                        return Some(Volume(value));
                    }
                }
                return None;
            }
        }
        impl typekin::proof::IntKin for Volume {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 100),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = VolumeItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(
                        Self(match VolumeStorage::store(1) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Volume: value outside the stored range"
                                )
                            }
                        }),
                        Self(match VolumeStorage::store(100) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Volume: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("1..=100")
                    .with_declaration(1759162449706186192u64);
                unsafe { domain.vouched() }
            };
        }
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
                    if let Some(value) = VolumeStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Volume> for usize {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for isize {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for u8 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for u16 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for u32 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for u64 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for u128 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for i8 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for i16 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for i32 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for i64 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for i128 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for f32 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Volume> for f64 {
            #[inline(always)]
            fn from(value: Volume) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Volume {
            #[inline(always)]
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
        impl typekin::facet::AddRhs<Volume, Token> for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(self);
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
                let value = VolumeItems::proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(self);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => VolumeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Volume {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Volume {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Volume, Token> for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(self);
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
                let value = VolumeItems::proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(self);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => VolumeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Volume {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Volume {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<Volume, Token> for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(self);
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
                let value = VolumeItems::proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(self);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => VolumeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Volume {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Volume {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Volume, Token> for Volume {
            type Output = Volume;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Volume,
            ) -> Self::Output {
                let lhs = Volume::raw(self);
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
                let value = VolumeItems::proven(value);
                return value;
            }
            type Value = Volume;
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Volume,
            ) -> Option<Self::Value> {
                let lhs = Volume::raw(self);
                let rhs = Volume::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => VolumeItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Volume {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Volume {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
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
        impl typekin::facet::Typekin for Volume {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Volume: value not in 1..=100";
            const FAILURE_RESULT: &'static str =
                "Volume: operation result not in 1..=100";
            const FAILURE_MAP: &'static str =
                "Volume: map result not in 1..=100";
            const FAILURE_OVERFLOW: &'static str =
                "Volume: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Volume: division by zero";
            const FAILURE_SYNTAX: &'static str = "Volume: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 100) {
                    if let Some(value) = VolumeStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl typekin::facet::TryIntoPrim for Volume {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::TypekinCore for Volume {
            type Operations = typekin::facet::MapOps;
        }
        impl typekin::facet::Aspects for Volume {
            type Arith = typekin::facet::Saturating;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::Saturation for Volume {
            const FLOOR: u8 = 1;
            const CEILING: u8 = 100;
        }
        impl typekin::facet::TypekinMath<Token> for Volume {
            type Operations = typekin::facet::MathOps<
                false,
                false,
                true,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
    };
}
#[allow(unused_imports)]
use volume::Volume;
#[allow(unused_imports)]
use volume::volume;

#[doc(hidden)]
mod balance {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `-50..=50`, storage = `#[repr(i16)]` enum"]
    pub(super) struct Balance(BalanceStorage);

    #[doc(hidden)]
    pub struct BalanceItems;

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[repr(i16)]
    enum BalanceStorage {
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
    impl BalanceStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn store(raw: i16) -> Option<Self> {
            if (-50 <= raw) & (raw <= 50) {
                return Some(unsafe { core::mem::transmute::<i16, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " A compile-time checked [`Balance`] literal."]
    #[allow(unused_macros)]
    macro_rules! balance {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match Balance::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            const _: () = ::core::assert!(
                                <Balance as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 13467292304261562676u64
                            );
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
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_BAE56EFF79DCC134: Balance = {
                #[allow(clippy::redundant_pattern)]
                let value = match Balance::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        const _: () = ::core::assert!(
                            <Balance as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 13467292304261562676u64
                        );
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
                value
            };
            TYPEKIN_LIT_BAE56EFF79DCC134
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use balance;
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
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Balance, i16>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Balance {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        trait MathRhs<W: typekin::facet::Aspects>:
            typekin::facet::ApplyAdd<W, Token>
            + typekin::facet::ApplySub<W, Token>
            + typekin::facet::ApplyMul<W, Token>
            + typekin::facet::ApplyDiv<W, Token>
        {
        }
        impl MathRhs<Balance> for Balance {}
        impl Balance {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match lhs.checked_neg() {
                    Some(value) => BalanceItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl Balance {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> Balance
            where
                T: typekin::facet::Make<Balance, Token>,
            {
                return <T as typekin::facet::Make<Balance, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Balance, i16>
            where
                T: typekin::facet::TryMake<Balance, Token, Rejection = i16>,
            {
                return<T as typekin::facet::TryMake<Balance, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> i16 {
                return self.0 as i16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_isize(self) -> isize {
                return Self::raw(self) as isize;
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
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                return Ok(Self::raw(self) as isize);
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
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as i16 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u8(self) -> Result<u8, ()> {
                let r = Self::raw(self);
                let t = r as u8;
                return if t as i16 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as i16 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as i16 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u64(self) -> Result<u64, ()> {
                let r = Self::raw(self);
                let t = r as u64;
                return if t as i16 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_u128(self) -> Result<u128, ()> {
                let r = Self::raw(self);
                let t = r as u128;
                return if t as i16 == r && r >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[doc = " Clamps the value to the type's domain."]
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
                    self::BalanceItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match BalanceStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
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
                    self::BalanceItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match BalanceStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: i16) -> Result<Self, i16> {
                if (it >= -50) & (it <= 50) {
                    if let Some(value) = BalanceStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl BalanceItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: i16) -> bool {
                return (value >= -50) & (value <= 50);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: i16) -> Balance {
                if (it >= -50) & (it <= 50) {
                    if let Some(value) = BalanceStorage::store(it) {
                        return Balance(value);
                    }
                }
                core::panic!("Balance: value not in -50..=50")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: i16) -> Balance {
                debug_assert!(
                    self::BalanceItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Balance(match BalanceStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Balance: value outside the stored range")
                    }
                });
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn make(value: i16) -> Option<Balance> {
                if (value >= -50) & (value <= 50) {
                    if let Some(value) = BalanceStorage::store(value) {
                        return Some(Balance(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn make_proven(value: i16) -> Option<Balance> {
                return Some(BalanceItems::proven(value));
            }
        }
        impl typekin::proof::IntKin for Balance {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_signed(i16::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(-50, 50),
                    ]))
                    .with_extremes(
                        Self(match BalanceStorage::store(-50) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Balance: value outside the stored range"
                                )
                            }
                        }),
                        Self(match BalanceStorage::store(50) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "Balance: value outside the stored range"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("-50..=50")
                    .with_declaration(13467292304261562676u64);
                unsafe { domain.vouched() }
            };
        }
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
                    if let Some(value) = BalanceStorage::store(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        impl From<Balance> for isize {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for i8 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for i16 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for i32 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for i64 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for i128 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for f32 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Balance> for f64 {
            #[inline(always)]
            fn from(value: Balance) -> Self {
                return value.raw() as Self;
            }
        }
        impl TryFrom<Balance> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Balance) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<Balance> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Balance) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<Balance> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Balance) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<Balance> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Balance) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<Balance> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Balance) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u64(value);
            }
        }
        impl TryFrom<Balance> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Balance) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u128(value);
            }
        }
        impl core::fmt::Debug for Balance {
            #[inline(always)]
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
        impl typekin::facet::AddRhs<Balance, Token> for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(self);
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
                let value = BalanceItems::proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_add(
                self,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(self);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => BalanceItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Add<T> for Balance {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_add(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::AddAssign<T> for Balance {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self + rhs;
            }
        }
        impl typekin::facet::SubRhs<Balance, Token> for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(self);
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
                let value = BalanceItems::proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_sub(
                self,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(self);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => BalanceItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Sub<T> for Balance {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_sub(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::SubAssign<T> for Balance {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self - rhs;
            }
        }
        impl typekin::facet::MulRhs<Balance, Token> for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(self);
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
                let value = BalanceItems::proven(value);
                return value;
            }
            type Value = Balance;
            #[inline(always)]
            #[track_caller]
            fn checked_mul(
                self,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(self);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => BalanceItems::make(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Mul<T> for Balance {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_mul(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::MulAssign<T> for Balance {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self * rhs;
            }
        }
        impl typekin::facet::DivRhs<Balance, Token> for Balance {
            type Output = Balance;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Balance,
            ) -> Self::Output {
                let lhs = Balance::raw(self);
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
                let value = BalanceItems::proven(value);
                return value;
            }
            type Value = Balance;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_div(
                self,
                rhs: Balance,
            ) -> Option<Self::Value> {
                let lhs = Balance::raw(self);
                let rhs = Balance::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => BalanceItems::make_proven(value),
                    None => None,
                };
            }
        }
        impl<T: MathRhs<Self>> core::ops::Div<T> for Balance {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: T,
            ) -> Self::Output {
                return T::apply_div(self, rhs);
            }
        }
        impl<T: MathRhs<Self>> core::ops::DivAssign<T> for Balance {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: T,
            ) {
                *self = *self / rhs;
            }
        }
        impl core::ops::Neg for Balance {
            type Output = Self;
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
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
                return BalanceItems::proven(value);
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
        impl typekin::facet::Typekin for Balance {
            type Raw = i16;
            type Error = i16;
            type Conversions = typekin::facet::conversions::I8;
            const FAILURE_VALUE: &'static str =
                "Balance: value not in -50..=50";
            const FAILURE_RESULT: &'static str =
                "Balance: operation result not in -50..=50";
            const FAILURE_MAP: &'static str =
                "Balance: map result not in -50..=50";
            const FAILURE_OVERFLOW: &'static str =
                "Balance: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Balance: division by zero";
            const FAILURE_SYNTAX: &'static str = "Balance: text not an i16";
            #[inline(always)]
            fn try_construct(it: i16) -> Result<Self, i16> {
                if (it >= -50) & (it <= 50) {
                    if let Some(value) = BalanceStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> i16 {
                return self.0 as i16;
            }
        }
        impl typekin::facet::TryIntoPrim for Balance {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::TypekinCore for Balance {
            type Operations = typekin::facet::MapOps;
        }
        impl typekin::facet::Aspects for Balance {
            type Arith = typekin::facet::Saturating;
            type Level = typekin::facet::Panics;
            type Produce = typekin::facet::Validated;
        }
        impl typekin::facet::Saturation for Balance {
            const FLOOR: i16 = -50;
            const CEILING: i16 = 50;
        }
        impl typekin::facet::TypekinMath<Token> for Balance {
            type Operations = typekin::facet::MathOps<
                false,
                false,
                true,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
            >;
        }
    };
}
#[allow(unused_imports)]
use balance::Balance;
#[allow(unused_imports)]
use balance::balance;

fn main() {
    let loud = Volume::try_make(90).unwrap();
    let quiet = Volume::try_make(5).unwrap();
    let step = Volume::try_make(20).unwrap();

    assert_eq!(loud + step, Volume::DOMAIN.max().unwrap());
    assert_eq!(
        quiet - Volume::try_make(10).unwrap(),
        Volume::DOMAIN.min().unwrap()
    );
    assert_eq!((quiet + step).raw(), 25);
    assert_eq!(loud * step, Volume::DOMAIN.max().unwrap());
    assert_eq!((loud / step).raw(), 4);

    // `checked_*` keeps core's meaning: `None` where `+` would saturate.
    assert_eq!(loud.checked_add(step), None);

    let mut volume = quiet;
    volume += step;
    volume *= step;
    assert_eq!(volume, Volume::DOMAIN.max().unwrap());

    let left = Balance::try_make(-40).unwrap();
    let right = Balance::try_make(30).unwrap();
    assert_eq!(left - right, Balance::DOMAIN.min().unwrap());
    assert_eq!(-left + right, Balance::DOMAIN.max().unwrap());
    println!(
        "volume in {}, balance in {}",
        Volume::DOMAIN.domain_dsl().unwrap(),
        Balance::DOMAIN.domain_dsl().unwrap()
    );
}
