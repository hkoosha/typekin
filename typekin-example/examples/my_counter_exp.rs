// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Counters only step by one: `FIRST`, `next`, `saturating_next`, and
//! `checked_next`, with linear ordering and no arithmetic operators.

#![cfg_attr(
    feature = "nightly",
    feature(
        const_clone,
        const_cmp,
        const_convert,
        const_destruct,
        const_trait_impl,
        derive_const
    )
)]

use typekin::prelude::*;

#[doc(hidden)]
mod __control_revision {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..`, storage = `NonZeroU64`"]
    pub(super) struct ControlRevision(core::num::NonZeroU64);

    #[doc(hidden)]
    pub struct ControlRevisionItems;

    #[doc = " A compile-time checked [`ControlRevision`] literal."]
    #[allow(unused_macros)]
    macro_rules! control_revision {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let __value = match ControlRevision::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const _: () =  ::core::assert!(<ControlRevision as ::typekin::proof::IntKin> ::DOMAIN.declaration()==6326317685203395224u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("ControlRevision: literal not in 1..: ", ::core::stringify!($value)),),
                    };
                    __value
                }
            }
        };
        ($value: expr) => {
            {
                const __TYPEKIN_LIT_57CB986A9AD1E298: ControlRevision = {
                    #[allow(clippy::redundant_pattern)]let __value = match ControlRevision::try_make($value){
                        ::core::result::Result::Ok(__value@_) => {
                            const _: () =  ::core::assert!(<ControlRevision as ::typekin::proof::IntKin> ::DOMAIN.declaration()==6326317685203395224u64);
                            __value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("ControlRevision: literal not in 1..: ", ::core::stringify!($value)),),
                    };
                    __value
                };
                __TYPEKIN_LIT_57CB986A9AD1E298
            }
        };
    }
    #[allow(unused_imports)]
    pub(crate) use control_revision;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<ControlRevision, u64>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for ControlRevision {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl ControlRevision {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> ControlRevision
            where
                T: typekin::facet::Make<ControlRevision, Token>,
            {
                return<T as typekin::facet::Make<ControlRevision, Token> > ::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<ControlRevision, u64>
            where
                T: typekin::facet::TryMake<
                        ControlRevision,
                        Token,
                        Rejection = u64,
                    >,
            {
                return <T as typekin::facet::TryMake<
                    ControlRevision,
                    Token,
                >>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u64 {
                return self.0.get();
            }
            #[cfg(target_pointer_width = "64")]
            #[must_use]
            #[inline(always)]
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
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
            pub const fn into_i128(self) -> i128 {
                return Self::raw(self) as i128;
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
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
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let r = Self::raw(self);
                let t = r as usize;
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let r = Self::raw(self);
                let t = r as isize;
                return if t as u64 == r && t >= 0 {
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
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let r = Self::raw(self);
                let t = r as u16;
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let r = Self::raw(self);
                let t = r as u32;
                return if t as u64 == r { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                return if t as u64 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let r = Self::raw(self);
                let t = r as i16;
                return if t as u64 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let r = Self::raw(self);
                let t = r as i32;
                return if t as u64 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let r = Self::raw(self);
                let t = r as i64;
                return if t as u64 == r && t >= 0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let r = Self::raw(self);
                let t = r as f32;
                return if t as u64 == r && t < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                let r = Self::raw(self);
                let t = r as f64;
                return if t as u64 == r && t < 18446744073709551616.0 {
                    Ok(t)
                }
                else {
                    Err(())
                };
            }
            pub const FIRST: Self = Self(match core::num::NonZeroU64::new(1) {
                Some(value) => value,
                None => {
                    core::panic!("ControlRevision: zero cannot be stored")
                }
            });
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next(self) -> Self {
                let lhs = Self::raw(self);
                let rhs: u64 = 1;
                let it = match lhs.checked_add(rhs) {
                    Some(value) => value,
                    None => {
                        core::panic!("ControlRevision: arithmetic overflow")
                    }
                };
                return ControlRevisionItems::proven(it);
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_next(self) -> Self {
                let lhs = self.0.get();
                let rhs: u64 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return self;
                };
                return ControlRevisionItems::proven(it);
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next(self) -> Option<Self> {
                let lhs = Self::raw(self);
                let rhs: u64 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return None;
                };
                return Some(ControlRevisionItems::proven(it));
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u64) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::ControlRevisionItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(match core::num::NonZeroU64::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("ControlRevision: zero cannot be stored")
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
                let raw = rounded as u64;
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::ControlRevisionItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(match core::num::NonZeroU64::new(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("ControlRevision: zero cannot be stored")
                    }
                }));
            }
            #[inline(always)]
            pub const fn try_make(it: u64) -> Result<Self, u64> {
                if it >= 1 {
                    if let Some(value) = core::num::NonZeroU64::new(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl ControlRevisionItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u64) -> bool {
                return value >= 1;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn or_panic(it: u64) -> ControlRevision {
                if it >= 1 {
                    if let Some(value) = core::num::NonZeroU64::new(it) {
                        return ControlRevision(value);
                    }
                }
                core::panic!("ControlRevision: value not in 1..")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u64) -> ControlRevision {
                debug_assert!(
                    self::ControlRevisionItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return ControlRevision(
                    match core::num::NonZeroU64::new(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                    },
                );
            }
        }
        impl typekin::proof::IntKin for ControlRevision {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u64::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(1, 18446744073709551615),
                    ]))
                    .with_extremes(
                        Self(match core::num::NonZeroU64::new(1) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "ControlRevision: zero cannot be stored"
                                )
                            }
                        }),
                        Self(match core::num::NonZeroU64::new(u64::MAX) {
                            Some(value) => value,
                            None => {
                                core::panic!(
                                    "ControlRevision: zero cannot be stored"
                                )
                            }
                        }),
                    )
                    .with_domain_dsl("1..")
                    .with_declaration(6326317685203395224u64);
        }
        impl AsRef<u64> for ControlRevision {
            #[inline(always)]
            fn as_ref(&self) -> &u64 {
                return <&u64 as From<&core::num::NonZeroU64>>::from(&self.0);
            }
        }
        impl core::str::FromStr for ControlRevision {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u64 as core::str::FromStr>::from_str(source)
                {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                if value >= 1 {
                    if let Some(value) = core::num::NonZeroU64::new(value) {
                        return Ok(Self(value));
                    }
                }
                return Err(());
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<ControlRevision> for usize {
            #[inline(always)]
            fn from(value: ControlRevision) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ControlRevision> for u64 {
            #[inline(always)]
            fn from(value: ControlRevision) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ControlRevision> for u128 {
            #[inline(always)]
            fn from(value: ControlRevision) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ControlRevision> for i128 {
            #[inline(always)]
            fn from(value: ControlRevision) -> Self {
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<ControlRevision> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_usize(value);
            }
        }
        impl TryFrom<ControlRevision> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_isize(value);
            }
        }
        impl TryFrom<ControlRevision> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u8(value);
            }
        }
        impl TryFrom<ControlRevision> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u16(value);
            }
        }
        impl TryFrom<ControlRevision> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_u32(value);
            }
        }
        impl TryFrom<ControlRevision> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i8(value);
            }
        }
        impl TryFrom<ControlRevision> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i16(value);
            }
        }
        impl TryFrom<ControlRevision> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i32(value);
            }
        }
        impl TryFrom<ControlRevision> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_i64(value);
            }
        }
        impl TryFrom<ControlRevision> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f32(value);
            }
        }
        impl TryFrom<ControlRevision> for f64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: ControlRevision) -> Result<Self, Self::Error> {
                return typekin::facet::TryIntoPrim::try_into_f64(value);
            }
        }
        impl core::fmt::Debug for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("ControlRevision")
                    .field(&self.0.get())
                    .finish();
            }
        }
        impl core::hash::Hash for ControlRevision {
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
        impl core::fmt::Binary for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl typekin::facet::Typekin for ControlRevision {
            type Raw = u64;
            type Error = u64;
            type Conversions = typekin::facet::conversions::U64;
            const FAILURE_VALUE: &'static str =
                "ControlRevision: value not in 1..";
            const FAILURE_RESULT: &'static str =
                "ControlRevision: operation result not in 1..";
            const FAILURE_MAP: &'static str =
                "ControlRevision: map result not in 1..";
            const FAILURE_OVERFLOW: &'static str =
                "ControlRevision: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "ControlRevision: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "ControlRevision: text not a u64";
            #[inline(always)]
            fn try_construct(it: u64) -> Result<Self, u64> {
                if it >= 1 {
                    if let Some(value) = core::num::NonZeroU64::new(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[inline(always)]
            fn raw(self) -> u64 {
                return self.0.get();
            }
        }
        impl typekin::facet::TypekinCore for ControlRevision {
            type Operations = typekin::facet::CoreOps<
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
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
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
        impl typekin::facet::Counter for ControlRevision {
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn next(self) -> Self {
                let lhs = Self::raw(self);
                let rhs: u64 = 1;
                let it = match lhs.checked_add(rhs) {
                    Some(value) => value,
                    None => {
                        core::panic!("ControlRevision: arithmetic overflow")
                    }
                };
                return ControlRevisionItems::proven(it);
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn saturating_next(self) -> Self {
                let lhs = self.0.get();
                let rhs: u64 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return self;
                };
                return ControlRevisionItems::proven(it);
            }
            #[doc = " Cannot fail validation: every result lies in the type's domain."]
            #[inline(always)]
            #[track_caller]
            fn checked_next(self) -> Option<Self> {
                let lhs = Self::raw(self);
                let rhs: u64 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return None;
                };
                return Some(ControlRevisionItems::proven(it));
            }
        }
    };
}
#[allow(unused_imports)]
use __control_revision::ControlRevision;
#[allow(unused_imports)]
use __control_revision::control_revision;

#[doc(hidden)]
mod __retry {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `..=3`, storage = `u8`"]
    pub(super) struct Retry(u8);

    #[doc(hidden)]
    pub struct RetryItems;

    #[doc = " A compile-time checked [`Retry`] literal."]
    #[allow(unused_macros)]
    macro_rules! retry {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let __value = match Retry::try_make($value) {
                        ::core::result::Result::Ok(__value @ _) => {
                            const _: () = ::core::assert!(
                                <Retry as ::typekin::proof::IntKin>::DOMAIN
                                    .declaration()
                                    == 9577126522767923714u64
                            );
                            __value
                        }
                        ::core::result::Result::Err(_) => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Retry: literal not in ..=3: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    __value
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_84E8C9D4A68DDA02: Retry = {
                #[allow(clippy::redundant_pattern)]
                let __value = match Retry::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
                        const _: () = ::core::assert!(
                            <Retry as ::typekin::proof::IntKin>::DOMAIN
                                .declaration()
                                == 9577126522767923714u64
                        );
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Retry: literal not in ..=3: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
                __value
            };
            __TYPEKIN_LIT_84E8C9D4A68DDA02
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use retry;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(private_bounds)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    #[allow(clippy::question_mark)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::incompatible_msrv)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    #[allow(clippy::derive_ord_xor_partial_ord)]
    const _: () = {
        typekin::facet::assert_layout::<Retry, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Retry {
            type Rights =
                typekin::facet::Rights<true, false, false, false, false>;
        }
        impl Retry {
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Retry, u8>
            where
                T: typekin::facet::TryMake<Retry, Token, Rejection = u8>,
            {
                return <T as typekin::facet::TryMake<Retry, Token>>::try_make(
                    it,
                );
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
            pub const FIRST: Self = Self(u8::MIN);
            #[inline(always)]
            pub const fn next(self) -> Result<Self, Option<u8>> {
                let lhs = Self::raw(self);
                let rhs: u8 = 1;
                let it = lhs.checked_add(rhs);
                return RetryItems::or_err(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn saturating_next(self) -> Self {
                let lhs = self.0;
                let rhs: u8 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return self;
                };
                return if it <= 3 { Self(it) } else { self };
            }
            #[must_use]
            #[inline(always)]
            pub const fn checked_next(self) -> Option<Self> {
                let lhs = Self::raw(self);
                let rhs: u8 = 1;
                let Some(it) = lhs.checked_add(rhs)
                else {
                    return None;
                };
                return if it <= 3 { Some(Self(it)) } else { None };
            }
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw > 3 { 3 } else { raw };
                debug_assert!(
                    self::RetryItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self(raw);
            }
            #[doc = " Rounds half away from zero, then clamps to the type's domain. Returns `None` only for NaN."]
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
                let raw = rounded as u8;
                let raw = if raw > 3 { 3 } else { raw };
                debug_assert!(
                    self::RetryItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self(raw));
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return if it <= 3 { Ok(Self(it)) } else { Err(it) };
            }
        }
        impl RetryItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return value <= 3;
            }
            #[inline(always)]
            pub(self) const fn or_err(
                it: Option<u8>
            ) -> Result<Retry, Option<u8>> {
                let Some(it) = it
                else {
                    return Err(None);
                };
                return if it <= 3 {
                    Ok(Retry(it))
                }
                else {
                    Err(Some(it))
                };
            }
        }
        impl typekin::proof::IntKin for Retry {
            const DOMAIN: typekin::proof::IntDomain<Self> =
                typekin::proof::IntDomain::of_unsigned(u8::BITS)
                    .with_form(typekin::proof::IntForm::new(&[
                        typekin::proof::IntPiece::new(0, 3),
                    ]))
                    .with_table(
                        &const {
                            let mut table = [false; 256];
                            let mut index = 0;
                            while index < 256 {
                                let value: u8 = index as u8;
                                table[index] = RetryItems::is_valid(value);
                                index += 1;
                            }
                            table
                        },
                    )
                    .with_extremes(Self(u8::MIN), Self(3))
                    .with_domain_dsl("..=3")
                    .with_declaration(9577126522767923714u64);
        }
        impl AsRef<u8> for Retry {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Retry {
            type Err = ();
            #[inline(always)]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value = match <u8 as core::str::FromStr>::from_str(source) {
                    Ok(value) => value,
                    Err(_) => {
                        return Err(());
                    }
                };
                return if value <= 3 { Ok(Self(value)) } else { Err(()) };
            }
        }
        impl From<Retry> for usize {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for isize {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for u8 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for u16 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for u32 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for u64 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for u128 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for i8 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for i16 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for i32 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for i64 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for i128 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for f32 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<Retry> for f64 {
            #[inline(always)]
            fn from(value: Retry) -> Self {
                return value.raw() as Self;
            }
        }
        impl core::fmt::Debug for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Retry").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Retry {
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
        impl core::fmt::Binary for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl typekin::facet::Typekin for Retry {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::All;
            const FAILURE_VALUE: &'static str = "Retry: value not in ..=3";
            const FAILURE_RESULT: &'static str =
                "Retry: operation result not in ..=3";
            const FAILURE_MAP: &'static str = "Retry: map result not in ..=3";
            const FAILURE_OVERFLOW: &'static str = "Retry: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Retry: division by zero";
            const FAILURE_SYNTAX: &'static str = "Retry: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return if it <= 3 { Ok(Self(it)) } else { Err(it) };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl typekin::facet::TryIntoPrim for Retry {
            #[inline(always)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::facet::TypekinCore for Retry {
            type Operations = typekin::facet::CoreOps<
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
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
use __retry::Retry;
#[allow(unused_imports)]
use __retry::retry;

fn main() {
    let first = ControlRevision::FIRST;
    let second = first.next();

    // Rejected by the types: `first + 1u64`, `second - first`, `-first`.
    assert!(first < second);
    assert_eq!(second.raw(), 2);
    // A jump has to name the raw value.
    assert_eq!(second.map(|raw| raw + 8).raw(), 10);
    assert_eq!(size_of::<Option<ControlRevision>>(), size_of::<u64>());
    let newest = ControlRevision::try_make(u64::MAX).unwrap();
    assert_eq!(newest.checked_next(), None);

    let last = Retry::try_make(3).unwrap();
    assert_eq!(Retry::FIRST.next().map(Retry::raw), Ok(1));
    assert_eq!(last.next(), Err(Some(4)));
    assert_eq!(last.saturating_next(), last);
    assert_eq!(last.checked_next(), None);
}
