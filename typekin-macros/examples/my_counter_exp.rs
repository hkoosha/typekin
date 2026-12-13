//! Counters only step by one: `FIRST`, `next`, `saturating_next`, and
//! `checked_next`, with linear ordering and no arithmetic operators.

#[doc(hidden)]
mod __control_revision {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `NonZeroU64`: the bit pattern 0 is invalid, and every read assumes `1..=18446744073709551615` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u64` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub(super) struct ControlRevision(core::num::NonZeroU64);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Builds a [`ControlRevision`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `control_revision!(value)` uses a `const` item, checked by `cargo check`; `control_revision!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! control_revision {
        (const $value: expr) => {
            const {
                match ControlRevision::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_57cb986a9ad1e298();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ControlRevision: literal not in 1..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_57CB986A9AD1E298: ControlRevision =
                match ControlRevision::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_57cb986a9ad1e298();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ControlRevision: literal not in 1..: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_57CB986A9AD1E298
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use control_revision;
    impl ControlRevision {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_57cb986a9ad1e298(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<ControlRevision>() == size_of::<u64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<ControlRevision>() == align_of::<u64>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_control_revision(self) -> u64;
        }
        trait __Make: __Seal {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> ControlRevision
            where
                Self: Sized,
            {
                let __raw = <Self as __Seal>::conv_control_revision(self);
                return ControlRevision::_or_panic(__raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<ControlRevision, u64>
            where
                Self: Sized,
            {
                let __raw = <Self as __Seal>::conv_control_revision(self);
                return ControlRevision::_try_make(__raw);
            }
        }
        impl __Seal for ControlRevision {
            #[inline(always)]
            fn conv_control_revision(self) -> u64 {
                return Self::raw(self);
            }
        }
        impl __Make for ControlRevision {}
        impl ControlRevision {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> ControlRevision
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<ControlRevision, u64>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u64 {
                return {
                    let __raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let __held = (1 <= __raw) & (__raw <= 18446744073709551615);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
            }
            #[cfg(target_pointer_width = "64")]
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
            pub const fn into_i128(self) -> i128 {
                let __it = Self::raw(self);
                return __it as i128;
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, u64>
            where
                __F: FnOnce(u64) -> u64,
            {
                let __value = __function(Self::raw(self));
                return if __value >= 1 {
                    Ok(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Self
            where
                __F: FnOnce(u64) -> u64,
            {
                let __value = __function(Self::raw(self));
                return if __value >= 1 {
                    Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("ControlRevision: map result not in 1..")
                };
            }
            #[cfg(target_pointer_width = "64")]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                return Ok(Self::raw(self) as usize);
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
            pub const fn try_into_i128(self) -> Result<i128, ()> {
                return Ok(Self::raw(self) as i128);
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_usize(self) -> Result<usize, ()> {
                let __r = Self::raw(self);
                let __t = __r as usize;
                let __s = __t as u64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_isize(self) -> Result<isize, ()> {
                let __r = Self::raw(self);
                let __t = __r as isize;
                let __s = __t as u64;
                return if __s == __r && __t >= 0 {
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
                let __s = __t as u64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u16(self) -> Result<u16, ()> {
                let __r = Self::raw(self);
                let __t = __r as u16;
                let __s = __t as u64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_u32(self) -> Result<u32, ()> {
                let __r = Self::raw(self);
                let __t = __r as u32;
                let __s = __t as u64;
                return if __s == __r && true { Ok(__t) } else { Err(()) };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let __r = Self::raw(self);
                let __t = __r as i8;
                let __s = __t as u64;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i16(self) -> Result<i16, ()> {
                let __r = Self::raw(self);
                let __t = __r as i16;
                let __s = __t as u64;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i32(self) -> Result<i32, ()> {
                let __r = Self::raw(self);
                let __t = __r as i32;
                let __s = __t as u64;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_i64(self) -> Result<i64, ()> {
                let __r = Self::raw(self);
                let __t = __r as i64;
                let __s = __t as u64;
                return if __s == __r && __t >= 0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f32(self) -> Result<f32, ()> {
                let __r = Self::raw(self);
                let __t = __r as f32;
                return if __t as u64 == __r && __t < 18446744073709551616.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn try_into_f64(self) -> Result<f64, ()> {
                let __r = Self::raw(self);
                let __t = __r as f64;
                return if __t as u64 == __r && __t < 18446744073709551616.0 {
                    Ok(__t)
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let __value = 1;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("ControlRevision: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU64::new_unchecked(__value) }
            });
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let __value = u64::MAX;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("ControlRevision: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU64::new_unchecked(__value) }
            });
            #[doc = " The lowest valid value."]
            pub const FIRST: Self = Self({
                let __value = 1;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("ControlRevision: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU64::new_unchecked(__value) }
            });
            #[doc = r" The value after this one: `self + 1`, which never wraps."]
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn next(self) -> Self {
                let __lhs = Self::raw(self);
                let __rhs: u64 = 1;
                let __it = match __lhs.checked_add(__rhs) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("ControlRevision: arithmetic overflow")
                    }
                };
                return Self::_proven(__it);
            }
            #[doc = r" The value after this one, or this one where there is none:"]
            #[doc = r" at the type's maximum or before a value validation rejects."]
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn saturating_next(self) -> Self {
                let __lhs = {
                    let __raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let __held = (1 <= __raw) & (__raw <= 18446744073709551615);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
                let __rhs: u64 = 1;
                let Some(__it) = __lhs.checked_add(__rhs)
                else {
                    return self;
                };
                return Self::_proven(__it);
            }
            #[doc = r" The value after this one, or `None` where there is none: at"]
            #[doc = r" the type's maximum or before a value validation rejects."]
            #[doc = " Cannot fail validation: every result lies in the domain `1..` at every pointer width (proven by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn checked_next(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                let __rhs: u64 = 1;
                let Some(__it) = __lhs.checked_add(__rhs)
                else {
                    return None;
                };
                return Some(Self::_proven(__it));
            }
            #[doc = " `__raw` clamped into the domain `1..`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u64) -> Self {
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!(
                    Self::__is_valid(__raw),
                    "typekin clamp violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ControlRevision: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = __rounded as u64;
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!(
                    Self::__is_valid(__raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ControlRevision: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(__value: u64) -> bool {
                return __value >= 1;
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(__it: u64) -> Result<Self, u64> {
                return if __it >= 1 {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _or_panic(__it: u64) -> Self {
                return if __it >= 1 {
                    Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("ControlRevision: value not in 1..")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _try_make(__it: u64) -> Result<Self, u64> {
                return if __it >= 1 {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(__raw: u64) -> Self {
                debug_assert!(
                    Self::__is_valid(__raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ControlRevision: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u64::BITS);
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
            )> = Some((
                1u128,
                &[(0u128, false, 1u128, false, 18446744073709551615u128)],
            ));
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
            pub const fn within_read(__value: u64) -> Option<Self> {
                return if __value >= 1 {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u64) -> Option<Self> {
                return if __value >= 1 {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u64) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        impl AsRef<u64> for ControlRevision {
            #[doc = " Borrows out of `NonZero` storage by a pointer cast (typekin's `unsafe_code = allow`); once typekin's `rust-version` reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this becomes that safe conversion."]
            #[inline(always)]
            fn as_ref(&self) -> &u64 {
                return {
                    let __non_zero: &core::num::NonZeroU64 = &self.0;
                    let __raw = unsafe {
                        &*core::ptr::from_ref(__non_zero).cast::<u64>()
                    };
                    debug_assert!(
                        *__raw == __non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    __raw
                };
            }
        }
        impl core::str::FromStr for ControlRevision {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <u64 as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if __value >= 1 {
                    Ok(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ControlRevision: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroU64::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl From<ControlRevision> for usize {
            #[inline(always)]
            fn from(__value: ControlRevision) -> Self {
                return <ControlRevision>::into_usize(__value);
            }
        }
        impl From<ControlRevision> for u64 {
            #[inline(always)]
            fn from(__value: ControlRevision) -> Self {
                return <ControlRevision>::into_u64(__value);
            }
        }
        impl From<ControlRevision> for u128 {
            #[inline(always)]
            fn from(__value: ControlRevision) -> Self {
                return <ControlRevision>::into_u128(__value);
            }
        }
        impl From<ControlRevision> for i128 {
            #[inline(always)]
            fn from(__value: ControlRevision) -> Self {
                return <ControlRevision>::into_i128(__value);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<ControlRevision> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_usize(__value);
            }
        }
        impl TryFrom<ControlRevision> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_isize(__value);
            }
        }
        impl TryFrom<ControlRevision> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_u8(__value);
            }
        }
        impl TryFrom<ControlRevision> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_u16(__value);
            }
        }
        impl TryFrom<ControlRevision> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_u32(__value);
            }
        }
        impl TryFrom<ControlRevision> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_i8(__value);
            }
        }
        impl TryFrom<ControlRevision> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_i16(__value);
            }
        }
        impl TryFrom<ControlRevision> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_i32(__value);
            }
        }
        impl TryFrom<ControlRevision> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_i64(__value);
            }
        }
        impl TryFrom<ControlRevision> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_f32(__value);
            }
        }
        impl TryFrom<ControlRevision> for f64 {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: ControlRevision) -> Result<Self, Self::Error> {
                return <ControlRevision>::try_into_f64(__value);
            }
        }
        impl core::fmt::Debug for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("ControlRevision")
                    .field(&{
                        let __raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let __held =
                            (1 <= __raw) & (__raw <= 18446744073709551615);
                        debug_assert!(
                            __held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(__held) };
                        __raw
                    })
                    .finish();
            }
        }
        impl core::hash::Hash for ControlRevision {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &{
                        let __raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let __held =
                            (1 <= __raw) & (__raw <= 18446744073709551615);
                        debug_assert!(
                            __held,
                            "typekin storage invariant violated"
                        );
                        unsafe { core::hint::assert_unchecked(__held) };
                        __raw
                    },
                    __state,
                );
            }
        }
        impl Eq for ControlRevision {}
        impl Ord for ControlRevision {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl core::fmt::Binary for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for ControlRevision {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialOrd for ControlRevision {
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
use __control_revision::ControlRevision;
#[allow(unused_imports)]
use __control_revision::control_revision;

#[doc(hidden)]
mod __retry {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `..=3`. Under the `checked` profile no generated operation panics: each one that can fail returns a `Result`."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `0..=3`: only the bit patterns of `0..=3` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub(super) struct Retry(__RetryStorage);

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
    enum __RetryStorage {
        V0 = 0,
        V1 = 1,
        V2 = 2,
        V3 = 3,
    }
    impl __RetryStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (0 <= __raw) & (__raw <= 3) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc = " Builds a [`Retry`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `retry!(value)` uses a `const` item, checked by `cargo check`; `retry!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! retry {
        (const $value: expr) => {
            const {
                match Retry::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_84e8c9d4a68dda02();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Retry: literal not in ..=3: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_84E8C9D4A68DDA02: Retry =
                match Retry::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_84e8c9d4a68dda02();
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
            __TYPEKIN_LIT_84E8C9D4A68DDA02
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use retry;
    impl Retry {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_84e8c9d4a68dda02(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Retry>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Retry>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_retry(self) -> u8;
        }
        trait __Make: __Seal {
            #[inline(always)]
            fn try_make(self) -> Result<Retry, u8>
            where
                Self: Sized,
            {
                let __raw = <Self as __Seal>::conv_retry(self);
                return match Retry::_or_err(Some(__raw)) {
                    Ok(__it) => Ok(__it),
                    Err(_) => Err(__raw),
                };
            }
        }
        impl __Seal for Retry {
            #[inline(always)]
            fn conv_retry(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl __Make for Retry {}
        impl Retry {
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Retry, u8>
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
                if __value <= 3 {
                    if let Some(__value) =
                        __RetryStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__value);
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
            pub const DOMAIN: &'static str = "..=3";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __RetryStorage::__typekin_store(u8::MIN) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retry: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __RetryStorage::__typekin_store(3) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retry: value outside the stored range")
                    }
                });
            #[doc = " The lowest valid value."]
            pub const FIRST: Self =
                Self(match __RetryStorage::__typekin_store(u8::MIN) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retry: value outside the stored range")
                    }
                });
            #[doc = r" The value after this one: `self + 1`, which never wraps."]
            #[inline(always)]
            pub const fn next(self) -> Result<Self, Option<u8>> {
                let __lhs = Self::raw(self);
                let __rhs: u8 = 1;
                let __it = __lhs.checked_add(__rhs);
                return Self::_or_err(__it);
            }
            #[doc = r" The value after this one, or this one where there is none:"]
            #[doc = r" at the type's maximum or before a value validation rejects."]
            #[must_use]
            #[inline(always)]
            pub const fn saturating_next(self) -> Self {
                let __lhs = self.0 as u8;
                let __rhs: u8 = 1;
                let Some(__it) = __lhs.checked_add(__rhs)
                else {
                    return self;
                };
                if __it <= 3 {
                    if let Some(__value) = __RetryStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                return self;
            }
            #[doc = r" The value after this one, or `None` where there is none: at"]
            #[doc = r" the type's maximum or before a value validation rejects."]
            #[must_use]
            #[inline(always)]
            pub const fn checked_next(self) -> Option<Self> {
                let __lhs = Self::raw(self);
                let __rhs: u8 = 1;
                let Some(__it) = __lhs.checked_add(__rhs)
                else {
                    return None;
                };
                if __it <= 3 {
                    if let Some(__value) = __RetryStorage::__typekin_store(__it)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
            #[doc = " `__raw` clamped into the domain `..=3`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw > 3 { 3 } else { __raw };
                debug_assert!(
                    Self::__is_valid(__raw),
                    "typekin clamp violated",
                );
                return Self(match __RetryStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retry: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `..=3`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = if __raw > 3 { 3 } else { __raw };
                debug_assert!(
                    Self::__is_valid(__raw),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __RetryStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Retry: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(__value: u8) -> bool {
                return __value <= 3;
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if __it <= 3 {
                    if let Some(__value) = __RetryStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[inline(always)]
            pub(self) const fn _or_err(
                __it: Option<u8>
            ) -> Result<Self, Option<u8>> {
                let Some(__it) = __it
                else {
                    return Err(None);
                };
                if __it <= 3 {
                    if let Some(__value) = __RetryStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(Some(__it));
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 3u128)]));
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
                    __table[__index] = Self::__is_valid(__value);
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
                if __value <= 3 {
                    if let Some(__value) =
                        __RetryStorage::__typekin_store(__value)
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
                if __value <= 3 {
                    if let Some(__value) =
                        __RetryStorage::__typekin_store(__value)
                    {
                        return Some(Self(__value));
                    }
                }
                return None;
            }
        }
        impl core::str::FromStr for Retry {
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
                if __value <= 3 {
                    if let Some(__value) =
                        __RetryStorage::__typekin_store(__value)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(());
            }
        }
        impl From<Retry> for usize {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_usize(__value);
            }
        }
        impl From<Retry> for isize {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_isize(__value);
            }
        }
        impl From<Retry> for u8 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_u8(__value);
            }
        }
        impl From<Retry> for u16 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_u16(__value);
            }
        }
        impl From<Retry> for u32 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_u32(__value);
            }
        }
        impl From<Retry> for u64 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_u64(__value);
            }
        }
        impl From<Retry> for u128 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_u128(__value);
            }
        }
        impl From<Retry> for i8 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_i8(__value);
            }
        }
        impl From<Retry> for i16 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_i16(__value);
            }
        }
        impl From<Retry> for i32 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_i32(__value);
            }
        }
        impl From<Retry> for i64 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_i64(__value);
            }
        }
        impl From<Retry> for i128 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_i128(__value);
            }
        }
        impl From<Retry> for f32 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_f32(__value);
            }
        }
        impl From<Retry> for f64 {
            #[inline(always)]
            fn from(__value: Retry) -> Self {
                return <Retry>::into_f64(__value);
            }
        }
        impl core::fmt::Debug for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Retry")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Retry {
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
        impl Eq for Retry {}
        impl Ord for Retry {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl core::fmt::Binary for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Retry {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialOrd for Retry {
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
use __retry::Retry;
#[allow(unused_imports)]
use __retry::retry;

fn main() {
    let first = ControlRevision::FIRST;
    let second = first.next();

    // Rejected by the types: `first + 1u64`, `second - first`, `-first`.
    assert!(first < second);
    assert_eq!(second.raw(), 2);
    assert_eq!(size_of::<Option<ControlRevision>>(), size_of::<u64>());
    let newest = ControlRevision::try_make(u64::MAX).unwrap();
    assert_eq!(newest.checked_next(), None);

    let last = Retry::try_make(3).unwrap();
    assert_eq!(Retry::FIRST.next().map(Retry::raw), Ok(1));
    assert_eq!(last.next(), Err(Some(4)));
    assert_eq!(last.saturating_next(), last);
    assert_eq!(last.checked_next(), None);
}
