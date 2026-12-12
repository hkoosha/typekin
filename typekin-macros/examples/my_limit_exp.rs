//! Limits are compared and converted, never computed: no operator can leave
//! the domain at run time.

#[doc(hidden)]
mod __reply_payload_limit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=65535`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `NonZeroUsize`: the bit pattern 0 is invalid, and every read assumes `1..=65535` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `usize` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub(super) struct ReplyPayloadLimit(core::num::NonZeroUsize);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Builds a [`ReplyPayloadLimit`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `reply_payload_limit!(value)` uses a `const` item, checked by `cargo check`; `reply_payload_limit!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! reply_payload_limit {
        (const $value: expr) => {
            const {
                match ReplyPayloadLimit::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_ef36888a0f884537();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ReplyPayloadLimit: literal not in 1..=65535: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_EF36888A0F884537: ReplyPayloadLimit =
                match ReplyPayloadLimit::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_ef36888a0f884537();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ReplyPayloadLimit: literal not in 1..=65535: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_EF36888A0F884537
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use reply_payload_limit;
    impl ReplyPayloadLimit {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_ef36888a0f884537(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<ReplyPayloadLimit>() == size_of::<usize>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<ReplyPayloadLimit>() == align_of::<usize>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait __Seal {
            fn conv_reply_payload_limit(self) -> usize;
        }
        trait __Make: __Seal {
            fn make(self) -> ReplyPayloadLimit;

            fn try_make(self) -> Result<ReplyPayloadLimit, usize>;
        }
        trait __Rel: __Seal {}
        impl __Seal for ReplyPayloadLimit {
            #[inline(always)]
            fn conv_reply_payload_limit(self) -> usize {
                return Self::raw(self);
            }
        }
        impl __Make for ReplyPayloadLimit {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> ReplyPayloadLimit {
                let __raw = <Self as __Seal>::conv_reply_payload_limit(self);
                return ReplyPayloadLimit::_or_panic(__raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<ReplyPayloadLimit, usize> {
                let __raw = <Self as __Seal>::conv_reply_payload_limit(self);
                return ReplyPayloadLimit::_try_make(__raw);
            }
        }
        impl __Seal for usize {
            #[inline(always)]
            fn conv_reply_payload_limit(self) -> usize {
                return self as usize;
            }
        }
        impl __Rel for usize {}
        impl ReplyPayloadLimit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> ReplyPayloadLimit
            where
                __T: __Make,
            {
                return <__T as __Make>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<ReplyPayloadLimit, usize>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> usize {
                return {
                    let __raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let __held = (1 <= __raw) & (__raw <= 65535);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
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
            #[track_caller]
            pub fn try_map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, usize>
            where
                __F: FnOnce(usize) -> usize,
            {
                let __value = __function(Self::raw(self));
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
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
                __F: FnOnce(usize) -> usize,
            {
                let __value = __function(Self::raw(self));
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    __typekin_domain_valid
                } {
                    Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
                    })
                }
                else {
                    core::panic!(
                        "ReplyPayloadLimit: map result not in 1..=65535"
                    )
                };
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=65535";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let __value = 1;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("ReplyPayloadLimit: zero cannot be stored")
                }
                unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
            });
            #[cfg(target_pointer_width = "16")]
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let __value = usize::MAX;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("ReplyPayloadLimit: zero cannot be stored")
                }
                unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
            });
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let __value = 65535;
                if cfg!(debug_assertions) && __value == 0 {
                    core::panic!("ReplyPayloadLimit: zero cannot be stored")
                }
                unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
            });
            #[cfg(target_pointer_width = "16")]
            #[doc = " `__raw` clamped into the domain `1..=65535`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: usize) -> Self {
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!(
                    {
                        #[cfg(target_pointer_width = "16")]
                        let __typekin_domain_valid = (__raw >= (1));
                        #[cfg(target_pointer_width = "32")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        #[cfg(target_pointer_width = "64")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        __typekin_domain_valid
                    },
                    "typekin clamp violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
                });
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[doc = " `__raw` clamped into the domain `1..=65535`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: usize) -> Self {
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 65535 {
                    65535
                }
                else {
                    __raw
                };
                debug_assert!(
                    {
                        #[cfg(target_pointer_width = "16")]
                        let __typekin_domain_valid = (__raw >= (1));
                        #[cfg(target_pointer_width = "32")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        #[cfg(target_pointer_width = "64")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        __typekin_domain_valid
                    },
                    "typekin clamp violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
                });
            }
            #[cfg(target_pointer_width = "16")]
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..=65535`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = __rounded as usize;
                let __raw = if __raw < 1 { 1 } else { __raw };
                debug_assert!(
                    {
                        #[cfg(target_pointer_width = "16")]
                        let __typekin_domain_valid = (__raw >= (1));
                        #[cfg(target_pointer_width = "32")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        #[cfg(target_pointer_width = "64")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        __typekin_domain_valid
                    },
                    "typekin clamp violated",
                );
                return Some(Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
                }));
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..=65535`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let __raw = __rounded as usize;
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 65535 {
                    65535
                }
                else {
                    __raw
                };
                debug_assert!(
                    {
                        #[cfg(target_pointer_width = "16")]
                        let __typekin_domain_valid = (__raw >= (1));
                        #[cfg(target_pointer_width = "32")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        #[cfg(target_pointer_width = "64")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        __typekin_domain_valid
                    },
                    "typekin clamp violated",
                );
                return Some(Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(__it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = (__it >= 1) & (__it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = (__it >= 1) & (__it <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: usize) -> Self {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = (__it >= 1) & (__it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = (__it >= 1) & (__it <= 65535);
                    __typekin_domain_valid
                } {
                    Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
                    })
                }
                else {
                    core::panic!("ReplyPayloadLimit: value not in 1..=65535")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(__it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = (__it >= 1) & (__it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = (__it >= 1) & (__it <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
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
            pub(self) const fn _proven(__raw: usize) -> Self {
                debug_assert!(
                    {
                        #[cfg(target_pointer_width = "16")]
                        let __typekin_domain_valid = (__raw >= (1));
                        #[cfg(target_pointer_width = "32")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        #[cfg(target_pointer_width = "64")]
                        let __typekin_domain_valid =
                            ((__raw >= (1)) & (__raw <= (65535)));
                        __typekin_domain_valid
                    },
                    "typekin closure proof violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(__value) }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, usize::BITS);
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
            )> = Some((1u128, &[(0u128, false, 1u128, false, 65535u128)]));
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
            pub const fn within_read(__value: usize) -> Option<Self> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    __typekin_domain_valid
                } {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: usize) -> Option<Self> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    __typekin_domain_valid
                } {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: usize) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl ReplyPayloadLimit {}
        impl AsRef<usize> for ReplyPayloadLimit {
            #[doc = " Borrows out of `NonZero` storage by a pointer cast (typekin's `unsafe_code = allow`); once typekin's `rust-version` reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this becomes that safe conversion."]
            #[inline(always)]
            fn as_ref(&self) -> &usize {
                return {
                    let __non_zero: &core::num::NonZeroUsize = &self.0;
                    let __raw = unsafe {
                        &*core::ptr::from_ref(__non_zero).cast::<usize>()
                    };
                    debug_assert!(
                        *__raw == __non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    __raw
                };
            }
        }
        impl core::str::FromStr for ReplyPayloadLimit {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __value =
                    match <usize as core::str::FromStr>::from_str(__source) {
                        Ok(__value) => __value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = __value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (__value >= 1) & (__value <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe {
                            core::num::NonZeroUsize::new_unchecked(__value)
                        }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl Into<usize> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<isize> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u16> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i32> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("ReplyPayloadLimit")
                    .field(&{
                        let __raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let __held = (1 <= __raw) & (__raw <= 65535);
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
        impl core::hash::Hash for ReplyPayloadLimit {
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
                        let __held = (1 <= __raw) & (__raw <= 65535);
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
        impl Eq for ReplyPayloadLimit {}
        impl Ord for ReplyPayloadLimit {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl core::fmt::Binary for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<usize> for ReplyPayloadLimit
        where
            usize: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &usize,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs = <usize as __Seal>::conv_reply_payload_limit(*__rhs);
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<usize> for ReplyPayloadLimit
        where
            usize: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &usize,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs = <usize as __Seal>::conv_reply_payload_limit(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    < <usize as __Seal>::conv_reply_payload_limit(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    <= <usize as __Seal>::conv_reply_payload_limit(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    > <usize as __Seal>::conv_reply_payload_limit(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    >= <usize as __Seal>::conv_reply_payload_limit(*__rhs);
            }
        }
        impl PartialOrd for ReplyPayloadLimit {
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
        impl PartialEq<ReplyPayloadLimit> for usize {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self == ReplyPayloadLimit::raw(*__rhs);
            }
        }
        impl PartialOrd<ReplyPayloadLimit> for usize {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &ReplyPayloadLimit,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = *self;
                let __rhs = ReplyPayloadLimit::raw(*__rhs);
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self < ReplyPayloadLimit::raw(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self <= ReplyPayloadLimit::raw(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self > ReplyPayloadLimit::raw(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self >= ReplyPayloadLimit::raw(*__rhs);
            }
        }
    };
}
#[allow(unused_imports)]
use __reply_payload_limit::ReplyPayloadLimit;
#[allow(unused_imports)]
use __reply_payload_limit::reply_payload_limit;

fn main() {
    let limit = ReplyPayloadLimit::try_make(65535).unwrap();
    let payload = vec![0u8; 70_000];

    // Rejected by the types: `limit * 2usize`, `limit + limit`, `-limit`,
    // and `limit.try_into_u16()`.
    assert!(payload.len() > limit);
    assert!(limit == 65535usize);
    assert_eq!(limit.into_u64(), 65535);
    assert_eq!(ReplyPayloadLimit::try_make(65535 * 2), Err(131070));

    // The domain as constants: no restated range in messages or defaults.
    assert_eq!(ReplyPayloadLimit::MAX, limit);
    assert_eq!(ReplyPayloadLimit::MIN.raw(), 1);
    println!("payload limit in {}", ReplyPayloadLimit::DOMAIN);
}
