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

    #[doc = " Builds a [`ReplyPayloadLimit`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `reply_payload_limit!(value)` uses a `const` item, checked by `cargo check`; `reply_payload_limit!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! reply_payload_limit {
        (const $value: expr) => {
            const {
                match ReplyPayloadLimit::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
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
                    ::core::result::Result::Ok(__value @ _) => {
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
            #[inline(always)]
            #[track_caller]
            fn make(self) -> ReplyPayloadLimit
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_reply_payload_limit(self);
                return ReplyPayloadLimit::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<ReplyPayloadLimit, usize>
            where
                Self: Sized,
            {
                let raw = <Self as __Seal>::conv_reply_payload_limit(self);
                return ReplyPayloadLimit::_try_make(raw);
            }
        }
        trait __Rel: __Seal {}
        impl __Seal for ReplyPayloadLimit {
            #[inline(always)]
            fn conv_reply_payload_limit(self) -> usize {
                return Self::raw(self);
            }
        }
        impl __Make for ReplyPayloadLimit {}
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
            pub fn of<__T>(it: __T) -> ReplyPayloadLimit
            where
                __T: __Make,
            {
                return <__T as __Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<ReplyPayloadLimit, usize>
            where
                __T: __Make,
            {
                return <__T as __Make>::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> usize {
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
            #[track_caller]
            pub fn try_map<__F>(
                self,
                function: __F,
            ) -> Result<Self, usize>
            where
                __F: FnOnce(usize) -> usize,
            {
                let value = function(Self::raw(self));
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    }))
                }
                else {
                    Err(value)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Self
            where
                __F: FnOnce(usize) -> usize,
            {
                let value = function(Self::raw(self));
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    __typekin_domain_valid
                } {
                    Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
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
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("ReplyPayloadLimit: zero cannot be stored")
                }
                unsafe { core::num::NonZeroUsize::new_unchecked(value) }
            });
            #[cfg(target_pointer_width = "16")]
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let value = usize::MAX;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("ReplyPayloadLimit: zero cannot be stored")
                }
                unsafe { core::num::NonZeroUsize::new_unchecked(value) }
            });
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let value = 65535;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("ReplyPayloadLimit: zero cannot be stored")
                }
                unsafe { core::num::NonZeroUsize::new_unchecked(value) }
            });
            #[cfg(target_pointer_width = "16")]
            #[doc = " The value clamped into the domain `1..=65535`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: usize) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                });
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[doc = " The value clamped into the domain `1..=65535`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: usize) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 65535 {
                    65535
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                });
            }
            #[cfg(target_pointer_width = "16")]
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..=65535`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let raw = rounded as usize;
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                }));
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..=65535`; `None` only for NaN, and the infinities clamp to the ends."]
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
                let raw = rounded as usize;
                let raw = if raw < 1 {
                    1
                }
                else if raw > 65535 {
                    65535
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                }));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: usize) -> bool {
                return {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    __typekin_domain_valid
                };
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = (it >= 1) & (it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = (it >= 1) & (it <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: usize) -> Self {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = (it >= 1) & (it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = (it >= 1) & (it <= 65535);
                    __typekin_domain_valid
                } {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("ReplyPayloadLimit: value not in 1..=65535")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = (it >= 1) & (it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = (it >= 1) & (it <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: usize) -> Self {
                debug_assert!(
                    Self::__is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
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
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: usize) -> Option<Self> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    __typekin_domain_valid
                } {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: usize) -> Option<Self> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    __typekin_domain_valid
                } {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: usize) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        impl AsRef<usize> for ReplyPayloadLimit {
            #[doc = " Borrows out of `NonZero` storage by a pointer cast (typekin's `unsafe_code = allow`); once typekin's `rust-version` reaches 1.101, which stabilizes `impl From<&NonZero<T>> for &T`, this becomes that safe conversion."]
            #[inline(always)]
            fn as_ref(&self) -> &usize {
                return {
                    let non_zero: &core::num::NonZeroUsize = &self.0;
                    let raw = unsafe {
                        &*core::ptr::from_ref(non_zero).cast::<usize>()
                    };
                    debug_assert!(
                        *raw == non_zero.get(),
                        "typekin storage invariant violated",
                    );
                    raw
                };
            }
        }
        impl core::str::FromStr for ReplyPayloadLimit {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let value =
                    match <usize as core::str::FromStr>::from_str(__source) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid =
                        (value >= 1) & (value <= 65535);
                    __typekin_domain_valid
                } {
                    Ok(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                        unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                    }))
                }
                else {
                    Err(())
                };
            }
        }
        impl From<ReplyPayloadLimit> for usize {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_usize(value);
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<ReplyPayloadLimit> for isize {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_isize(value);
            }
        }
        impl From<ReplyPayloadLimit> for u16 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_u16(value);
            }
        }
        impl From<ReplyPayloadLimit> for u32 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_u32(value);
            }
        }
        impl From<ReplyPayloadLimit> for u64 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_u64(value);
            }
        }
        impl From<ReplyPayloadLimit> for u128 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_u128(value);
            }
        }
        impl From<ReplyPayloadLimit> for i32 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_i32(value);
            }
        }
        impl From<ReplyPayloadLimit> for i64 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_i64(value);
            }
        }
        impl From<ReplyPayloadLimit> for i128 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_i128(value);
            }
        }
        impl From<ReplyPayloadLimit> for f32 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_f32(value);
            }
        }
        impl From<ReplyPayloadLimit> for f64 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return <ReplyPayloadLimit>::into_f64(value);
            }
        }
        impl core::fmt::Debug for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("ReplyPayloadLimit")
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
        impl core::hash::Hash for ReplyPayloadLimit {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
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
        impl Eq for ReplyPayloadLimit {}
        impl Ord for ReplyPayloadLimit {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl core::fmt::Binary for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for ReplyPayloadLimit {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<usize> for ReplyPayloadLimit
        where
            usize: __Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &usize,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <usize as __Seal>::conv_reply_payload_limit(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<usize> for ReplyPayloadLimit
        where
            usize: __Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &usize,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <usize as __Seal>::conv_reply_payload_limit(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    < <usize as __Seal>::conv_reply_payload_limit(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    <= <usize as __Seal>::conv_reply_payload_limit(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    > <usize as __Seal>::conv_reply_payload_limit(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &usize,
            ) -> bool {
                return Self::raw(*self)
                    >= <usize as __Seal>::conv_reply_payload_limit(*rhs);
            }
        }
        impl PartialOrd for ReplyPayloadLimit {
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
        impl PartialEq<ReplyPayloadLimit> for usize {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self == ReplyPayloadLimit::raw(*rhs);
            }
        }
        impl PartialOrd<ReplyPayloadLimit> for usize {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &ReplyPayloadLimit,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = ReplyPayloadLimit::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self < ReplyPayloadLimit::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self <= ReplyPayloadLimit::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self > ReplyPayloadLimit::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &ReplyPayloadLimit,
            ) -> bool {
                return *self >= ReplyPayloadLimit::raw(*rhs);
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
