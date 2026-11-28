//! Limits are compared and converted, never computed: no operator can leave
//! the domain at run time.

#[doc(hidden)]
mod __reply_payload_limit {
    #[repr(transparent)]
    #[derive(Copy, Clone, PartialEq)]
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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_ef36888a0f884537();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ReplyPayloadLimit: `",
                            ::core::stringify!($value),
                            "` not in 1..=65535"
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: ReplyPayloadLimit =
                match ReplyPayloadLimit::try_make($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_ef36888a0f884537();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "ReplyPayloadLimit: `",
                            ::core::stringify!($value),
                            "` not in 1..=65535"
                        ),
                    ),
                };
            VALUE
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
        trait Seal {
            fn conv_reply_payload_limit(self) -> usize;
        }
        trait Make: Seal {
            fn make(self) -> ReplyPayloadLimit;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for ReplyPayloadLimit {
            #[inline(always)]
            fn conv_reply_payload_limit(self) -> usize {
                return Self::raw(self);
            }
        }
        impl Make for ReplyPayloadLimit {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> ReplyPayloadLimit {
                let raw = <Self as Seal>::conv_reply_payload_limit(self);
                return ReplyPayloadLimit::_or_panic(raw);
            }
        }
        impl Seal for usize {
            #[inline(always)]
            fn conv_reply_payload_limit(self) -> usize {
                return self as usize;
            }
        }
        impl Rel for usize {}
        impl ReplyPayloadLimit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> ReplyPayloadLimit
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> usize {
                return self.0.get();
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(target_pointer_width = "16")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_u16(self) -> u16 {
                let it = Self::raw(self);
                return it as u16;
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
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
            #[cfg(target_pointer_width = "16")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i32(self) -> i32 {
                let it = Self::raw(self);
                return it as i32;
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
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
            #[cfg(target_pointer_width = "16")]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f32(self) -> f32 {
                let it = Self::raw(self);
                return it as f32;
            }
            #[cfg(any(
                target_pointer_width = "16",
                target_pointer_width = "32"
            ))]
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
            ) -> Result<Self, usize>
            where
                F: FnOnce(usize) -> usize,
            {
                let value = function(Self::raw(self));
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = value >= 1 && value <= 65535;
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = value >= 1 && value <= 65535;
                    __typekin_domain_valid
                } {
                    Ok(Self(match core::num::NonZeroUsize::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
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
                F: FnOnce(usize) -> usize,
            {
                return match self.try_map(function) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "ReplyPayloadLimit: map result not in 1..=65535"
                        )
                    }
                };
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) const fn _eq(
                self,
                rhs: usize,
            ) -> bool {
                let lhs = Self::raw(self);
                return lhs == rhs;
            }
            #[must_use]
            #[inline(always)]
            #[doc(hidden)]
            pub(self) fn _cmp(
                self,
                rhs: usize,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(self);
                return PartialOrd::partial_cmp(&lhs, &rhs).unwrap();
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = it >= 1 && it <= 65535;
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = it >= 1 && it <= 65535;
                    __typekin_domain_valid
                } {
                    Ok(Self(match core::num::NonZeroUsize::new(it) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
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
                    let __typekin_domain_valid = it >= 1 && it <= 65535;
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = it >= 1 && it <= 65535;
                    __typekin_domain_valid
                } {
                    Self(match core::num::NonZeroUsize::new(it) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
                        }
                    })
                }
                else {
                    core::panic!("ReplyPayloadLimit: value not in 1..=65535")
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(it: usize) -> Self {
                debug_assert!(
                    {
                        #[cfg(target_pointer_width = "16")]
                        let __typekin_domain_valid = (it >= (1));
                        #[cfg(target_pointer_width = "32")]
                        let __typekin_domain_valid =
                            ((it >= (1)) && (it <= (65535)));
                        #[cfg(target_pointer_width = "64")]
                        let __typekin_domain_valid =
                            ((it >= (1)) && (it <= (65535)));
                        __typekin_domain_valid
                    },
                    "typekin closure proof violated",
                );
                return Self(match core::num::NonZeroUsize::new(it) {
                    Some(value) => value,
                    None => {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                });
            }
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_RAW: (bool, u32) =
                (false, usize::BITS);
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 1u128, false, 65535u128)]));
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_WHY: &'static str = "";
            #[doc(hidden)]
            pub const __TYPEKIN_WITHIN_V1_TABLE: Option<[bool; 256]> = None;
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_within_v1_raw(self) -> usize {
                return self.0.get();
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl ReplyPayloadLimit {}
        impl core::str::FromStr for ReplyPayloadLimit {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let value =
                    match <usize as core::str::FromStr>::from_str(source) {
                        Ok(value) => value,
                        Err(_) => {
                            return Err(());
                        }
                    };
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let __typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let __typekin_domain_valid = value >= 1 && value <= 65535;
                    #[cfg(target_pointer_width = "64")]
                    let __typekin_domain_valid = value >= 1 && value <= 65535;
                    __typekin_domain_valid
                } {
                    Ok(Self(match core::num::NonZeroUsize::new(value) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "ReplyPayloadLimit: zero cannot be stored"
                            )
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
        #[cfg(target_pointer_width = "16")]
        impl Into<u16> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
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
        #[cfg(target_pointer_width = "16")]
        impl Into<i32> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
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
        #[cfg(target_pointer_width = "16")]
        impl Into<f32> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Into<f64> for ReplyPayloadLimit {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for ReplyPayloadLimit {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("ReplyPayloadLimit")
                    .field(&self.0.get())
                    .finish();
            }
        }
        impl core::hash::Hash for ReplyPayloadLimit {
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
        impl<T> PartialEq<T> for ReplyPayloadLimit
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &T,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_reply_payload_limit(*rhs);
                return lhs == rhs;
            }
        }
        impl<T> PartialOrd<T> for ReplyPayloadLimit
        where
            T: Rel + Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &T,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = Seal::conv_reply_payload_limit(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) < Seal::conv_reply_payload_limit(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self)
                    <= Seal::conv_reply_payload_limit(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self) > Seal::conv_reply_payload_limit(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &T,
            ) -> bool {
                return Self::raw(*self)
                    >= Seal::conv_reply_payload_limit(*rhs);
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
}
