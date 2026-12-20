// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Limits are compared and converted, never computed: no operator can leave
//! the domain at run time.

use typekin::prelude::*;

#[doc(hidden)]
mod reply_payload_limit {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = "\n\ndomain = `1..=65535`, storage = `NonZeroUsize`"]
    pub(super) struct ReplyPayloadLimit(core::num::NonZeroUsize);

    #[doc(hidden)]
    pub struct ReplyPayloadLimitItems;

    #[doc = " A compile-time checked [`ReplyPayloadLimit`] literal."]
    #[allow(unused_macros)]
    macro_rules! reply_payload_limit {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]let value = match ReplyPayloadLimit::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<ReplyPayloadLimit as ::typekin::proof::IntKin> ::DOMAIN.declaration()==17237114750354605367u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("ReplyPayloadLimit: literal not in 1..=65535: ", ::core::stringify!($value)),),
                    };
                    value
                }
            }
        };
        ($value: expr) => {
            {
                const TYPEKIN_LIT_EF36888A0F884537: ReplyPayloadLimit = {
                    #[allow(clippy::redundant_pattern)]let value = match ReplyPayloadLimit::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<ReplyPayloadLimit as ::typekin::proof::IntKin> ::DOMAIN.declaration()==17237114750354605367u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("ReplyPayloadLimit: literal not in 1..=65535: ", ::core::stringify!($value)),),
                    };
                    value
                };
                TYPEKIN_LIT_EF36888A0F884537
            }
        };
    }
    #[allow(unused_imports)]
    pub(crate) use reply_payload_limit;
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
        typekin::facet::assert_layout::<ReplyPayloadLimit, usize>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for ReplyPayloadLimit {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, usize)> for ReplyPayloadLimit {
            type Rights =
                typekin::facet::Rights<false, false, false, false, true>;
        }
        impl ReplyPayloadLimit {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> ReplyPayloadLimit
            where
                T: typekin::facet::Make<ReplyPayloadLimit, Token>,
            {
                return<T as typekin::facet::Make<ReplyPayloadLimit, Token> > ::make(it);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_of<T>(it: T) -> Result<ReplyPayloadLimit, usize>
            where
                T: typekin::facet::TryMake<ReplyPayloadLimit, Token>,
            {
                return <T as typekin::facet::TryMake<
                    ReplyPayloadLimit,
                    Token,
                >>::try_make(it);
            }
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
            pub const fn into_usize(self) -> usize {
                return Self::raw(self) as usize;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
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
            #[cfg(target_pointer_width = "16")]
            #[doc = " Clamps the value to the type's domain."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: usize) -> Self {
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::ReplyPayloadLimitItems::is_valid(raw),
                    "typekin clamp violated",
                );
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
            #[doc = " Clamps the value to the type's domain."]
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
                debug_assert!(
                    self::ReplyPayloadLimitItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                });
            }
            #[cfg(target_pointer_width = "16")]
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
                let raw = rounded as usize;
                let raw = if raw < 1 { 1 } else { raw };
                debug_assert!(
                    self::ReplyPayloadLimitItems::is_valid(raw),
                    "typekin clamp violated",
                );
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
                debug_assert!(
                    self::ReplyPayloadLimitItems::is_valid(raw),
                    "typekin clamp violated",
                );
                return Some(Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                }));
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let typekin_domain_valid = (it >= 1) & (it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let typekin_domain_valid = (it >= 1) & (it <= 65535);
                    typekin_domain_valid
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
        }
        impl ReplyPayloadLimitItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: usize) -> bool {
                return {
                    #[cfg(target_pointer_width = "16")]
                    let typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let typekin_domain_valid = (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let typekin_domain_valid = (value >= 1) & (value <= 65535);
                    typekin_domain_valid
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: usize) -> ReplyPayloadLimit {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let typekin_domain_valid = (it >= 1) & (it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let typekin_domain_valid = (it >= 1) & (it <= 65535);
                    typekin_domain_valid
                } {
                    ReplyPayloadLimit({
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
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: usize) -> ReplyPayloadLimit {
                debug_assert!(
                    self::ReplyPayloadLimitItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return ReplyPayloadLimit({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("ReplyPayloadLimit: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroUsize::new_unchecked(value) }
                });
            }
        }
        impl typekin::proof::IntKin for ReplyPayloadLimit {
            #[cfg(target_pointer_width = "16")]
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, usize::BITS)
                    .with_form(typekin::proof::Form::new(
                        1u128,
                        &[(0u128, false, 1u128, false, 65535u128)],
                    ))
                    .with_extremes(
                        Self({
                            let value = 1;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "ReplyPayloadLimit: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroUsize::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = usize::MAX;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "ReplyPayloadLimit: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroUsize::new_unchecked(value)
                            }
                        }),
                        "1..=65535",
                    )
                    .with_declaration(17237114750354605367u64);
                unsafe { domain.vouched() }
            };
            #[cfg(target_pointer_width = "32")]
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, usize::BITS)
                    .with_form(typekin::proof::Form::new(
                        1u128,
                        &[(0u128, false, 1u128, false, 65535u128)],
                    ))
                    .with_extremes(
                        Self({
                            let value = 1;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "ReplyPayloadLimit: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroUsize::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = 65535;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "ReplyPayloadLimit: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroUsize::new_unchecked(value)
                            }
                        }),
                        "1..=65535",
                    )
                    .with_declaration(17237114750354605367u64);
                unsafe { domain.vouched() }
            };
            #[cfg(target_pointer_width = "64")]
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::new(false, usize::BITS)
                    .with_form(typekin::proof::Form::new(
                        1u128,
                        &[(0u128, false, 1u128, false, 65535u128)],
                    ))
                    .with_extremes(
                        Self({
                            let value = 1;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "ReplyPayloadLimit: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroUsize::new_unchecked(value)
                            }
                        }),
                        Self({
                            let value = 65535;
                            if cfg!(debug_assertions) && value == 0 {
                                core::panic!(
                                    "ReplyPayloadLimit: zero cannot be stored"
                                )
                            }
                            unsafe {
                                core::num::NonZeroUsize::new_unchecked(value)
                            }
                        }),
                        "1..=65535",
                    )
                    .with_declaration(17237114750354605367u64);
                unsafe { domain.vouched() }
            };
        }
        impl AsRef<usize> for ReplyPayloadLimit {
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
                    let typekin_domain_valid = value >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let typekin_domain_valid = (value >= 1) & (value <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let typekin_domain_valid = (value >= 1) & (value <= 65535);
                    typekin_domain_valid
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
                return value.raw() as Self;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<ReplyPayloadLimit> for isize {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for u16 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for u32 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for u64 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for u128 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for i32 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for i64 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for i128 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for f32 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
            }
        }
        impl From<ReplyPayloadLimit> for f64 {
            #[inline(always)]
            fn from(value: ReplyPayloadLimit) -> Self {
                return value.raw() as Self;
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
            usize: Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &usize,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <usize as typekin::facet::Seal<
                    ReplyPayloadLimit,
                    Token,
                >>::conversion(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<usize> for ReplyPayloadLimit
        where
            usize: Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &usize,
            ) -> Option<core::cmp::Ordering> {
                return<Self as typekin::facet::Compare<Token> > ::compare_friend(self, rhs);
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
                return<ReplyPayloadLimit as typekin::facet::Compare<Token> > ::compare_raw_left(self, rhs);
            }
        }
        impl typekin::facet::Typekin for ReplyPayloadLimit {
            type Raw = usize;
            type Error = usize;
            type Conversions = typekin::facet::conversions::U16;
            const FAILURE_VALUE: &'static str =
                "ReplyPayloadLimit: value not in 1..=65535";
            const FAILURE_RESULT: &'static str =
                "ReplyPayloadLimit: operation result not in 1..=65535";
            const FAILURE_MAP: &'static str =
                "ReplyPayloadLimit: map result not in 1..=65535";
            const FAILURE_OVERFLOW: &'static str =
                "ReplyPayloadLimit: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "ReplyPayloadLimit: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "ReplyPayloadLimit: text not a usize";
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: usize) -> Result<Self, usize> {
                return if {
                    #[cfg(target_pointer_width = "16")]
                    let typekin_domain_valid = it >= 1;
                    #[cfg(target_pointer_width = "32")]
                    let typekin_domain_valid = (it >= 1) & (it <= 65535);
                    #[cfg(target_pointer_width = "64")]
                    let typekin_domain_valid = (it >= 1) & (it <= 65535);
                    typekin_domain_valid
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
            #[inline(always)]
            fn raw(self) -> usize {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 65535);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
        }
        impl typekin::facet::TypekinCore for ReplyPayloadLimit {
            type Operations = typekin::facet::MapOps;
        }
    };
}
#[allow(unused_imports)]
use reply_payload_limit::ReplyPayloadLimit;
#[allow(unused_imports)]
use reply_payload_limit::reply_payload_limit;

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
    assert_eq!(ReplyPayloadLimit::DOMAIN.max().unwrap(), limit);
    assert_eq!(ReplyPayloadLimit::DOMAIN.min().unwrap().raw(), 1);
    println!(
        "payload limit in {}",
        ReplyPayloadLimit::DOMAIN.text().unwrap()
    );
}
