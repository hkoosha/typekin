//! `with = rt`: the type implements the runtime traits of `typekin::rt`
//! (`typekin`'s `rt` feature; `rt_std` and `rt_alloc` for float math and
//! text), so generic code can build and read any typekin wrapper. `make`,
//! `try_make`, and `raw` stay inherent `const fn`s; what the runtime
//! provides, such as `map`, the `core_int` functions, `try_into_*`, a
//! counter's `next`, a text's edits, a duration's checked operations, the
//! hex codec, and a bitflag's set algebra, is a trait method, in scope
//! through the prelude.

use core::time::Duration;

use typekin::rt::prelude::*;
use typekin::rt::{
    Limit,
    Nominal,
};

#[doc(hidden)]
mod __port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=1023`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as `NonZeroU16`: the bit pattern 0 is invalid, and every read assumes `1..=1023` (`unsafe_code = allow`). Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u16` across FFI and build it with `try_make`. `without = non_zero` keeps the primitive; `unsafe_code = deny` drops the read assumption."]
    pub(super) struct Port(core::num::NonZeroU16);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Builds a [`Port`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `port!(value)` uses a `const` item, checked by `cargo check`; `port!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! port {
        (const $value: expr) => {
            const {
                match Port::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_3b9cf883dc2108c3();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_3B9CF883DC2108C3: Port =
                match Port::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_3b9cf883dc2108c3();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Port: literal not in 1..=1023: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_3B9CF883DC2108C3
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use port;
    impl Port {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_3b9cf883dc2108c3(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Port>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Port>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<Port, __Token> for Port {
            #[inline(always)]
            fn conversion(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::TryMake<Port, __Token> for Port {}
        impl typekin::rt::Make<Port, __Token> for Port {}
        impl Port {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Port
            where
                __T: typekin::rt::Make<Port, __Token>,
            {
                return <__T as typekin::rt::Make<Port, __Token>>::make(__it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Port, u16>
            where
                __T: typekin::rt::TryMake<Port, __Token>,
            {
                return <__T as typekin::rt::TryMake<Port, __Token>>::try_make(
                    __it,
                );
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let __raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let __held = (1 <= __raw) & (__raw <= 1023);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(__it: u16) -> Result<Self, u16> {
                return if (__it >= 1) & (__it <= 1023) {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u16) -> Self {
                return if (__it >= 1) & (__it <= 1023) {
                    Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    })
                }
                else {
                    core::panic!("Port: value not in 1..=1023")
                };
            }
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(__it: u16) -> Result<Self, u16> {
                return if (__it >= 1) & (__it <= 1023) {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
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
            pub(self) const fn _proven(__raw: u16) -> Self {
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (1023))),
                    "typekin closure proof violated",
                );
                return Self({
                    let __value = __raw;
                    if cfg!(debug_assertions) && __value == 0 {
                        core::panic!("Port: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                });
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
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
            )> = Some((1u128, &[(0u128, false, 1u128, false, 1023u128)]));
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
            pub const fn within_read(__value: u16) -> Option<Self> {
                return if (__value >= 1) & (__value <= 1023) {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(__value: u16) -> Option<Self> {
                return if (__value >= 1) & (__value <= 1023) {
                    Some(Self({
                        let __value = __value;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(__value: u16) -> Option<Self> {
                return Some(Self::_proven(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Port {}
        impl core::fmt::Debug for Port {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Port")
                    .field(&{
                        let __raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let __held = (1 <= __raw) & (__raw <= 1023);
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
        impl core::hash::Hash for Port {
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
                        let __held = (1 <= __raw) & (__raw <= 1023);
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
        impl Eq for Port {}
        impl Typekin for Port {
            type Raw = u16;
            type Error = u16;
            const FAILURE_VALUE: &'static str = "Port: value not in 1..=1023";
            const FAILURE_RESULT: &'static str =
                "Port: operation result not in 1..=1023";
            const FAILURE_MAP: &'static str =
                "Port: map result not in 1..=1023";
            const FAILURE_OVERFLOW: &'static str = "Port: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Port: division by zero";
            const FAILURE_SYNTAX: &'static str = "Port: text not a u16";
            const FAILURE_HEX_DIGIT: &'static str =
                "Port: character not a hex digit";
            #[inline(always)]
            #[track_caller]
            fn try_construct(__it: u16) -> Result<Self, u16> {
                return if (__it >= 1) & (__it <= 1023) {
                    Ok(Self({
                        let __value = __it;
                        if cfg!(debug_assertions) && __value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(__value) }
                    }))
                }
                else {
                    Err(__it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return {
                    let __raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let __held = (1 <= __raw) & (__raw <= 1023);
                    debug_assert!(__held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(__held) };
                    __raw
                };
            }
        }
    };
}
#[allow(unused_imports)]
use __port::Port;
#[allow(unused_imports)]
use __port::port;

#[doc(hidden)]
mod __count {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct Count(u32);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Count>() == size_of::<u32>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Count>() == align_of::<u32>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<Count, __Token> for Count {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::TryMake<Count, __Token> for Count {}
        impl typekin::rt::Make<Count, __Token> for Count {}
        impl typekin::rt::Seal<Count, __Token> for u16 {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        impl typekin::rt::TryMake<Count, __Token> for u16 {}
        impl typekin::rt::Make<Count, __Token> for u16 {}
        impl typekin::rt::Seal<Count, __Token> for u32 {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        impl typekin::rt::Bit<Count, __Token> for u32 {}
        impl typekin::rt::TryMake<Count, __Token> for u32 {}
        impl typekin::rt::Make<Count, __Token> for u32 {}
        impl typekin::rt::Math<Count, __Token> for u32 {}
        impl typekin::rt::Rel<Count, __Token> for u32 {}
        impl typekin::rt::Seal<Count, __Token> for u8 {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        impl typekin::rt::TryMake<Count, __Token> for u8 {}
        impl typekin::rt::Make<Count, __Token> for u8 {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Seal<Count, __Token> for usize {
            #[inline(always)]
            fn conversion(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::TryMake<Count, __Token> for usize {
            #[inline(always)]
            fn try_make(self) -> Result<Count, u32> {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    return Err(__raw);
                }
                return Count::_try_make(__raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Make<Count, __Token> for usize {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Count {
                let __wide = self;
                let __raw = __wide as u32;
                if !(__wide as u128 <= u32::MAX as u128) {
                    core::panic!("Count: value rejected")
                }
                return Count::_or_panic(__raw);
            }
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::AddRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::AddRhs<__T, __Token>,
            {
                return<Self as typekin::rt::AddRhs<__T, __Token> > ::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::SubRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::SubRhs<__T, __Token>,
            {
                return<Self as typekin::rt::SubRhs<__T, __Token> > ::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::MulRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::MulRhs<__T, __Token>,
            {
                return<Self as typekin::rt::MulRhs<__T, __Token> > ::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::DivRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::DivRhs<__T, __Token>,
            {
                return<Self as typekin::rt::DivRhs<__T, __Token> > ::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::RemRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::RemRhs<__T, __Token>,
            {
                return<Self as typekin::rt::RemRhs<__T, __Token> > ::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                return <Self as typekin::rt::Shift<__Token>>::checked_shl(
                    self,
                    __rhs,
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                return <Self as typekin::rt::Shift<__Token>>::checked_shr(
                    self,
                    __rhs,
                );
            }
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Count
            where
                __T: typekin::rt::Make<Count, __Token>,
            {
                return <__T as typekin::rt::Make<Count, __Token>>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Count, u32>
            where
                __T: typekin::rt::TryMake<Count, __Token>,
            {
                return <__T as typekin::rt::TryMake<Count, __Token>>::try_make(
                    __it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u32) -> Count {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
            }
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let __it = Self::raw(self);
                return __it as usize;
            }
            #[cfg(target_pointer_width = "64")]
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
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[inline(always)]
            pub const fn try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u32) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[doc = r" Whether the raw type is signed, and its bits, for typekin's"]
            #[doc = r" proofs."]
            pub const WITHIN_RAW: (bool, u32) = (false, u32::BITS);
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 4294967295u128)]));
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
            pub const fn within_read(__value: u32) -> Option<Self> {
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u32) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Count {
            #[must_use]
            #[inline(always)]
            pub const fn lo16(self) -> u16 {
                return self.word0();
            }
            #[must_use]
            #[inline(always)]
            pub const fn hi16(self) -> u16 {
                return self.word1();
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte1(self) -> u8 {
                return (Self::raw(self) >> 8 * 1usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte2(self) -> u8 {
                return (Self::raw(self) >> 8 * 2usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn byte3(self) -> u8 {
                return (Self::raw(self) >> 8 * 3usize & 0xFF as u32) as u8;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word0(self) -> u16 {
                return (Self::raw(self) >> 16 * 0usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn word1(self) -> u16 {
                return (Self::raw(self) >> 16 * 1usize & 0xFFFF as u32) as u16;
            }
            #[must_use]
            #[inline(always)]
            pub const fn dword0(self) -> u32 {
                return (Self::raw(self) >> 32 * 0usize & 0xFFFFFFFF as u32)
                    as u32;
            }
        }
        impl AsRef<u32> for Count {
            #[inline(always)]
            fn as_ref(&self) -> &u32 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Count {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(__it) => Ok(__it),
                    None => Err(()),
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl Into<usize> for Count {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl Into<isize> for Count {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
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
        impl Into<f64> for Count {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl TryInto<usize> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return <Self as TryIntoPrim>::try_into_usize(self);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryInto<isize> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return <Self as TryIntoPrim>::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u16(self);
            }
        }
        impl TryInto<i8> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i32(self);
            }
        }
        impl TryInto<f32> for Count {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return <Self as TryIntoPrim>::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Count {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("Count").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Count {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        impl Eq for Count {}
        impl Ord for Count {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl typekin::rt::AddSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::Add<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return <Count as typekin::rt::AddRhs<Count, __Token>>::add(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self = <Count as typekin::rt::AddRhs<Count, __Token>>::add(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::AddSlot<__T, __Token> for Count where
            __T: typekin::rt::Math<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::AddRhs<u32, __Token>>::add(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::AddRhs<u32, __Token>>::add(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::SubSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::Sub<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return <Count as typekin::rt::SubRhs<Count, __Token>>::sub(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self = <Count as typekin::rt::SubRhs<Count, __Token>>::sub(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::SubSlot<__T, __Token> for Count where
            __T: typekin::rt::Math<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::SubRhs<u32, __Token>>::sub(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::SubRhs<u32, __Token>>::sub(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::MulSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::Mul<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return <Count as typekin::rt::MulRhs<Count, __Token>>::mul(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self = <Count as typekin::rt::MulRhs<Count, __Token>>::mul(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::MulSlot<__T, __Token> for Count where
            __T: typekin::rt::Math<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::MulRhs<u32, __Token>>::mul(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::MulRhs<u32, __Token>>::mul(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::DivSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::Div<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return <Count as typekin::rt::DivRhs<Count, __Token>>::div(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self = <Count as typekin::rt::DivRhs<Count, __Token>>::div(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::DivSlot<__T, __Token> for Count where
            __T: typekin::rt::Math<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::DivRhs<u32, __Token>>::div(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::DivRhs<u32, __Token>>::div(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::RemSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::Rem<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return <Count as typekin::rt::RemRhs<Count, __Token>>::rem(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self = <Count as typekin::rt::RemRhs<Count, __Token>>::rem(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::RemSlot<__T, __Token> for Count where
            __T: typekin::rt::Math<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::RemRhs<u32, __Token>>::rem(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::RemRhs<u32, __Token>>::rem(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::BitAndSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Count> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return<Count as typekin::rt::BitAndRhs<Count, __Token> > ::bitand(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Count> for Count {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self =
                    <Count as typekin::rt::BitAndRhs<Count, __Token>>::bitand(
                        *self,
                        __rhs,
                    );
            }
        }
        impl<__T> typekin::rt::BitAndSlot<__T, __Token> for Count where
            __T: typekin::rt::Bit<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::BitAndRhs<u32, __Token>>::bitand(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for Count {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::BitAndRhs<u32, __Token>>::bitand(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::BitOrSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::BitOr<Count> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return <Count as typekin::rt::BitOrRhs<Count, __Token>>::bitor(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Count> for Count {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self = <Count as typekin::rt::BitOrRhs<Count, __Token>>::bitor(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::BitOrSlot<__T, __Token> for Count where
            __T: typekin::rt::Bit<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::BitOrRhs<u32, __Token>>::bitor(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for Count {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::BitOrRhs<u32, __Token>>::bitor(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::BitXorSlot<Count, __Token> for Count {}
        #[allow(private_bounds)]
        impl core::ops::BitXor<Count> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: Count,
            ) -> Self::Output {
                return<Count as typekin::rt::BitXorRhs<Count, __Token> > ::bitxor(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Count> for Count {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: Count,
            ) {
                *self =
                    <Count as typekin::rt::BitXorRhs<Count, __Token>>::bitxor(
                        *self,
                        __rhs,
                    );
            }
        }
        impl<__T> typekin::rt::BitXorSlot<__T, __Token> for Count where
            __T: typekin::rt::Bit<Count, __Token>
                + typekin::rt::Seal<Count, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: u32,
            ) -> Self::Output {
                return <Count as typekin::rt::BitXorRhs<u32, __Token>>::bitxor(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for Count {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: u32,
            ) {
                *self = <Count as typekin::rt::BitXorRhs<u32, __Token>>::bitxor(
                    *self,
                    __rhs,
                );
            }
        }
        impl core::ops::Shl<usize> for Count {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shl(self, __rhs);
            }
        }
        impl core::ops::ShlAssign<usize> for Count {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                *self =
                    <Self as typekin::rt::Shift<__Token>>::shl(*self, __rhs);
            }
        }
        impl core::ops::Shr<usize> for Count {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shr(self, __rhs);
            }
        }
        impl core::ops::ShrAssign<usize> for Count {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                *self =
                    <Self as typekin::rt::Shift<__Token>>::shr(*self, __rhs);
            }
        }
        impl core::ops::Not for Count {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return <Self as typekin::rt::Unary<__Token>>::not(self);
            }
        }
        impl core::fmt::Binary for Count {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Count {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u32> for Count
        where
            u32: typekin::rt::Seal<Count, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u32,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *__rhs,
                    );
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u32> for Count
        where
            u32: typekin::rt::Seal<Count, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *__rhs,
                    );
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *__rhs,
                    );
            }
        }
        impl PartialOrd for Count {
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
        impl Typekin for Count {
            type Raw = u32;
            type Error = u32;
            const FAILURE_VALUE: &'static str = "Count: value rejected";
            const FAILURE_RESULT: &'static str =
                "Count: operation result rejected";
            const FAILURE_MAP: &'static str = "Count: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "Count: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Count: division by zero";
            const FAILURE_SYNTAX: &'static str = "Count: text not a u32";
            const FAILURE_HEX_DIGIT: &'static str =
                "Count: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(__it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl Construct for Count {
            #[inline(always)]
            fn construct(__it: u32) -> Self {
                return Self::_or_panic(__it);
            }
        }
        impl TryMap for Count {}
        impl Map for Count {}
        impl CoreInt for Count {}
        impl UnsignedCoreInt for Count {}
        impl UnsignedCoreIntNonConst for Count {}
        impl TryIntoPrim for Count {}
        impl typekin::rt::Aspects for Count {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Unary<__Token> for Count {}
        impl typekin::rt::Shift<__Token> for Count {}
    };
}
#[allow(unused_imports)]
use __count::Count;

#[doc(hidden)]
mod __retries {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=10`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `1..=10`: only the bit patterns of `1..=10` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub(super) struct Retries(__RetriesStorage);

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
    enum __RetriesStorage {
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
    }
    impl __RetriesStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (1 <= __raw) & (__raw <= 10) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc = " Builds a [`Retries`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `retries!(value)` uses a `const` item, checked by `cargo check`; `retries!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! retries {
        (const $value: expr) => {
            const {
                match Retries::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_e6f08a1c17d686c6();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Retries: literal not in 1..=10: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_E6F08A1C17D686C6: Retries =
                match Retries::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_e6f08a1c17d686c6();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Retries: literal not in 1..=10: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_E6F08A1C17D686C6
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use retries;
    impl Retries {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_e6f08a1c17d686c6(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Retries>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Retries>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<Retries, __Token> for Retries {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::TryMake<Retries, __Token> for Retries {}
        impl typekin::rt::Make<Retries, __Token> for Retries {}
        impl typekin::rt::Seal<Retries, __Token> for u8 {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return self as u8;
            }
        }
        impl typekin::rt::Rel<Retries, __Token> for u8 {}
        impl Retries {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Retries
            where
                __T: typekin::rt::Make<Retries, __Token>,
            {
                return <__T as typekin::rt::Make<Retries, __Token>>::make(
                    __it,
                );
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Retries, u8>
            where
                __T: typekin::rt::TryMake<Retries, __Token>,
            {
                return<__T as typekin::rt::TryMake<Retries, __Token> > ::try_make(__it);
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
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=10";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __RetriesStorage::__typekin_store(1) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __RetriesStorage::__typekin_store(10) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `1..=10`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 10 {
                    10
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (10))),
                    "typekin clamp violated",
                );
                return Self(match __RetriesStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..=10`; `None` only for NaN, and the infinities clamp to the ends."]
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
                else if __raw > 10 {
                    10
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (10))),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __RetriesStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Retries: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 10) {
                    if let Some(__value) =
                        __RetriesStorage::__typekin_store(__it)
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
                if (__it >= 1) & (__it <= 10) {
                    if let Some(__value) =
                        __RetriesStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Retries: value not in 1..=10")
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 10) {
                    if let Some(__value) =
                        __RetriesStorage::__typekin_store(__it)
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
                    ((__raw >= (1)) & (__raw <= (10))),
                    "typekin closure proof violated",
                );
                return Self(match __RetriesStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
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
            )> = Some((1u128, &[(0u128, false, 1u128, false, 10u128)]));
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
                    __table[__index] = (__value >= 1) & (__value <= 10);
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
                if (__value >= 1) & (__value <= 10) {
                    if let Some(__value) =
                        __RetriesStorage::__typekin_store(__value)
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
                if (__value >= 1) & (__value <= 10) {
                    if let Some(__value) =
                        __RetriesStorage::__typekin_store(__value)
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
        impl Retries {}
        impl core::str::FromStr for Retries {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(__it) => Ok(__it),
                    None => Err(()),
                };
            }
        }
        impl Into<usize> for Retries {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Retries {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Retries {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Retries {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Retries {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Retries {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Retries {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Retries {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Retries {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Retries {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Retries {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Retries {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Retries {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Retries {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Retries")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Retries {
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
        impl Eq for Retries {}
        impl Ord for Retries {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl core::fmt::Binary for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for Retries
        where
            u8: typekin::rt::Seal<Retries, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *__rhs,
                    );
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for Retries
        where
            u8: typekin::rt::Seal<Retries, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *__rhs,
                    );
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    < <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    > <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *__rhs,
                    );
            }
        }
        impl PartialOrd for Retries {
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
        impl Typekin for Retries {
            type Raw = u8;
            type Error = u8;
            const FAILURE_VALUE: &'static str = "Retries: value not in 1..=10";
            const FAILURE_RESULT: &'static str =
                "Retries: operation result not in 1..=10";
            const FAILURE_MAP: &'static str =
                "Retries: map result not in 1..=10";
            const FAILURE_OVERFLOW: &'static str =
                "Retries: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Retries: division by zero";
            const FAILURE_SYNTAX: &'static str = "Retries: text not a u8";
            const FAILURE_HEX_DIGIT: &'static str =
                "Retries: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 10) {
                    if let Some(__value) =
                        __RetriesStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl Bounded for Retries {
            const DOMAIN: &'static str = "1..=10";
            const MIN: Self =
                Self(match __RetriesStorage::__typekin_store(1) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            const MAX: Self =
                Self(match __RetriesStorage::__typekin_store(10) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
        }
        impl TryMap for Retries {}
        impl Map for Retries {}
    };
}
#[allow(unused_imports)]
use __retries::Retries;
#[allow(unused_imports)]
use __retries::retries;

#[doc(hidden)]
mod __ticket {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `1..=3`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    #[doc = ""]
    #[doc = " # Layout"]
    #[doc = ""]
    #[doc = " Stored as a `#[repr(u8)]` enum over `1..=3`: only the bit patterns of `1..=3` are valid. Building it from other bits (`transmute`, FFI, `bytemuck`) is undefined behavior, and rustc's `improper_ctypes` lints do not flag this type: pass the raw `u8` across FFI and build it with `try_make`. `storage = default` keeps the primitive."]
    pub(super) struct Ticket(__TicketStorage);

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
    enum __TicketStorage {
        V1 = 1,
        V2 = 2,
        V3 = 3,
    }
    impl __TicketStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(__raw: u8) -> Option<Self> {
            if (1 <= __raw) & (__raw <= 3) {
                return Some(unsafe {
                    core::mem::transmute::<u8, Self>(__raw)
                });
            }
            return None;
        }
    }
    #[doc = " Builds a [`Ticket`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `ticket!(value)` uses a `const` item, checked by `cargo check`; `ticket!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! ticket {
        (const $value: expr) => {
            const {
                match Ticket::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_3e296b39d6aaf4d6();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Ticket: literal not in 1..=3: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_3E296B39D6AAF4D6: Ticket =
                match Ticket::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_3e296b39d6aaf4d6();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Ticket: literal not in 1..=3: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_3E296B39D6AAF4D6
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use ticket;
    impl Ticket {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_3e296b39d6aaf4d6(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Ticket>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Ticket>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<Ticket, __Token> for Ticket {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::TryMake<Ticket, __Token> for Ticket {}
        impl typekin::rt::Make<Ticket, __Token> for Ticket {}
        impl Ticket {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Ticket
            where
                __T: typekin::rt::Make<Ticket, __Token>,
            {
                return <__T as typekin::rt::Make<Ticket, __Token>>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Ticket, u8>
            where
                __T: typekin::rt::TryMake<Ticket, __Token>,
            {
                return<__T as typekin::rt::TryMake<Ticket, __Token> > ::try_make(__it);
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
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=3";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __TicketStorage::__typekin_store(1) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __TicketStorage::__typekin_store(3) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            #[doc = " The lowest valid value."]
            pub const FIRST: Self =
                Self(match __TicketStorage::__typekin_store(1) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            #[doc = " `__raw` clamped into the domain `1..=3`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: u8) -> Self {
                let __raw = if __raw < 1 {
                    1
                }
                else if __raw > 3 {
                    3
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (3))),
                    "typekin clamp violated",
                );
                return Self(match __TicketStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            }
            #[doc = " `__value` rounded half away from zero, then clamped into the domain `1..=3`; `None` only for NaN, and the infinities clamp to the ends."]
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
                else if __raw > 3 {
                    3
                }
                else {
                    __raw
                };
                debug_assert!(
                    ((__raw >= (1)) & (__raw <= (3))),
                    "typekin clamp violated",
                );
                return Some(Self(
                    match __TicketStorage::__typekin_store(__raw) {
                        Some(__value) => __value,
                        None => {
                            core::panic!(
                                "Ticket: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 3) {
                    if let Some(__value) =
                        __TicketStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _or_panic(__it: u8) -> Self {
                if (__it >= 1) & (__it <= 3) {
                    if let Some(__value) =
                        __TicketStorage::__typekin_store(__it)
                    {
                        return Self(__value);
                    }
                }
                core::panic!("Ticket: value not in 1..=3")
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 3) {
                    if let Some(__value) =
                        __TicketStorage::__typekin_store(__it)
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
                    ((__raw >= (1)) & (__raw <= (3))),
                    "typekin closure proof violated",
                );
                return Self(match __TicketStorage::__typekin_store(__raw) {
                    Some(__value) => __value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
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
            )> = Some((1u128, &[(0u128, false, 1u128, false, 3u128)]));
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
                    __table[__index] = (__value >= 1) & (__value <= 3);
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
                if (__value >= 1) & (__value <= 3) {
                    if let Some(__value) =
                        __TicketStorage::__typekin_store(__value)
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
                if (__value >= 1) & (__value <= 3) {
                    if let Some(__value) =
                        __TicketStorage::__typekin_store(__value)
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
        impl Ticket {}
        impl core::str::FromStr for Ticket {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(__it) => Ok(__it),
                    None => Err(()),
                };
            }
        }
        impl Into<usize> for Ticket {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for Ticket {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for Ticket {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for Ticket {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for Ticket {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for Ticket {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for Ticket {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i8> for Ticket {
            #[inline(always)]
            fn into(self) -> i8 {
                return Self::into_i8(self);
            }
        }
        impl Into<i16> for Ticket {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for Ticket {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for Ticket {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for Ticket {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for Ticket {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for Ticket {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl core::fmt::Debug for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_tuple("Ticket")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Ticket {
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
        impl Eq for Ticket {}
        impl Ord for Ticket {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl core::fmt::Binary for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialOrd for Ticket {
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
        impl Typekin for Ticket {
            type Raw = u8;
            type Error = u8;
            const FAILURE_VALUE: &'static str = "Ticket: value not in 1..=3";
            const FAILURE_RESULT: &'static str =
                "Ticket: operation result not in 1..=3";
            const FAILURE_MAP: &'static str = "Ticket: map result not in 1..=3";
            const FAILURE_OVERFLOW: &'static str =
                "Ticket: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Ticket: division by zero";
            const FAILURE_SYNTAX: &'static str = "Ticket: text not a u8";
            const FAILURE_HEX_DIGIT: &'static str =
                "Ticket: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: u8) -> Result<Self, u8> {
                if (__it >= 1) & (__it <= 3) {
                    if let Some(__value) =
                        __TicketStorage::__typekin_store(__it)
                    {
                        return Ok(Self(__value));
                    }
                }
                return Err(__it);
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0 as u8;
            }
        }
        impl Bounded for Ticket {
            const DOMAIN: &'static str = "1..=3";
            const MIN: Self = Self(match __TicketStorage::__typekin_store(1) {
                Some(__value) => __value,
                None => {
                    core::panic!("Ticket: value outside the stored range")
                }
            });
            const MAX: Self = Self(match __TicketStorage::__typekin_store(3) {
                Some(__value) => __value,
                None => {
                    core::panic!("Ticket: value outside the stored range")
                }
            });
        }
        impl TryMap for Ticket {}
        impl Map for Ticket {}
        impl TryIntoPrim for Ticket {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl Counter for Ticket {}
    };
}
#[allow(unused_imports)]
use __ticket::Ticket;
#[allow(unused_imports)]
use __ticket::ticket;

#[doc(hidden)]
mod __share {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = ""]
    #[doc = " # Domain"]
    #[doc = ""]
    #[doc = " Valid values: `0.0..=1.0`. An operation whose result would leave the domain panics; the fallible forms (`try_*`, `checked_*`) report it instead."]
    pub(super) struct Share(f64);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Builds a [`Share`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `share!(value)` uses a `const` item, checked by `cargo check`; `share!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! share {
        (const $value: expr) => {
            const {
                match Share::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_1be46a9ad2ec4e1d();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Share: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_1BE46A9AD2EC4E1D: Share =
                match Share::try_make($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_1be46a9ad2ec4e1d();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Share: literal not in 0.0..=1.0: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_1BE46A9AD2EC4E1D
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use share;
    impl Share {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_1be46a9ad2ec4e1d(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Share>() == size_of::<f64>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Share>() == align_of::<f64>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<Share, __Token> for Share {
            #[inline(always)]
            fn conversion(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::TryMake<Share, __Token> for Share {}
        impl typekin::rt::Make<Share, __Token> for Share {}
        impl typekin::rt::Seal<Share, __Token> for f64 {
            #[inline(always)]
            fn conversion(self) -> f64 {
                return self as f64;
            }
        }
        impl typekin::rt::Math<Share, __Token> for f64 {}
        impl typekin::rt::Rel<Share, __Token> for f64 {}
        impl Share {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::AddRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::AddRhs<__T, __Token>,
            {
                return<Self as typekin::rt::AddRhs<__T, __Token> > ::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::SubRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::SubRhs<__T, __Token>,
            {
                return<Self as typekin::rt::SubRhs<__T, __Token> > ::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::MulRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::MulRhs<__T, __Token>,
            {
                return<Self as typekin::rt::MulRhs<__T, __Token> > ::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::DivRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::DivRhs<__T, __Token>,
            {
                return<Self as typekin::rt::DivRhs<__T, __Token> > ::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::RemRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::RemRhs<__T, __Token>,
            {
                return<Self as typekin::rt::RemRhs<__T, __Token> > ::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_neg(self) -> Option<Self> {
                return <Self as typekin::rt::Unary<__Token>>::checked_neg(
                    self,
                );
            }
        }
        impl Share {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> Share
            where
                __T: typekin::rt::Make<Share, __Token>,
            {
                return <__T as typekin::rt::Make<Share, __Token>>::make(__it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<Share, f64>
            where
                __T: typekin::rt::TryMake<Share, __Token>,
            {
                return <__T as typekin::rt::TryMake<Share, __Token>>::try_make(
                    __it,
                );
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_f64(self) -> f64 {
                let __it = Self::raw(self);
                return __it as f64;
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "0.0..=1.0";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(0.0);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(1.0);
            #[doc = " `__raw` clamped into the domain `0.0..=1.0`: `__raw` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation for a number: the domain is one interval (decided by typekin at expansion)."]
            #[doc = ""]
            #[doc = " # Panics"]
            #[doc = ""]
            #[doc = " On NaN, which has no nearest valid value, as `of` does."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(__raw: f64) -> Self {
                let __raw = if __raw < 0.0 {
                    0.0
                }
                else if __raw > 1.0 {
                    1.0
                }
                else {
                    __raw
                };
                if __raw.is_nan() {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                if cfg!(debug_assertions) && !(__raw >= 0.0 && __raw <= 1.0) {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                return Self(__raw);
            }
            #[inline(always)]
            pub const fn try_make(__it: f64) -> Result<Self, f64> {
                return if __it >= 0.0 && __it <= 1.0 {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: f64) -> Self {
                return if __it >= 0.0 && __it <= 1.0 {
                    Self(__it)
                }
                else {
                    core::panic!("Share: value not in 0.0..=1.0")
                };
            }
            #[inline(always)]
            pub(self) fn _try_make(__it: f64) -> Result<Self, f64> {
                return if __it >= 0.0 && __it <= 1.0 {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(__value: f64) -> Self {
                return if __value >= 0.0 && __value <= 1.0 {
                    Self(__value)
                }
                else {
                    core::panic!("Share: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: f64) -> Option<Self> {
                return if __value >= 0.0 && __value <= 1.0 {
                    Some(Self(__value))
                }
                else {
                    None
                };
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Share {}
        impl AsRef<f64> for Share {
            #[inline(always)]
            fn as_ref(&self) -> &f64 {
                return &self.0;
            }
        }
        impl core::str::FromStr for Share {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(__it) => Ok(__it),
                    None => Err(()),
                };
            }
        }
        impl Into<f64> for Share {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<usize> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<usize, Self::Error> {
                return <Self as TryIntoPrim>::try_into_usize(self);
            }
        }
        impl TryInto<isize> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<isize, Self::Error> {
                return <Self as TryIntoPrim>::try_into_isize(self);
            }
        }
        impl TryInto<u8> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u8, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u8(self);
            }
        }
        impl TryInto<u16> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u16, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u16(self);
            }
        }
        impl TryInto<u32> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u32, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u32(self);
            }
        }
        impl TryInto<u64> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u64, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u64(self);
            }
        }
        impl TryInto<u128> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<u128, Self::Error> {
                return <Self as TryIntoPrim>::try_into_u128(self);
            }
        }
        impl TryInto<i8> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i8(self);
            }
        }
        impl TryInto<i16> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i16, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i16(self);
            }
        }
        impl TryInto<i32> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i32, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i32(self);
            }
        }
        impl TryInto<i64> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i64, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i64(self);
            }
        }
        impl TryInto<i128> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i128, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i128(self);
            }
        }
        impl TryInto<f32> for Share {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<f32, Self::Error> {
                return <Self as TryIntoPrim>::try_into_f32(self);
            }
        }
        impl core::fmt::Debug for Share {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("Share").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Share {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &(self.0 + 0.0).to_bits(),
                    __state,
                );
            }
        }
        impl Eq for Share {}
        impl Ord for Share {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                let __lhs = Self::raw(*self);
                let __rhs = Self::raw(*__that);
                return if __lhs < __rhs {
                    core::cmp::Ordering::Less
                }
                else if __lhs > __rhs {
                    core::cmp::Ordering::Greater
                }
                else {
                    core::cmp::Ordering::Equal
                };
            }
        }
        impl typekin::rt::AddSlot<Share, __Token> for Share {}
        #[allow(private_bounds)]
        impl core::ops::Add<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: Share,
            ) -> Self::Output {
                return <Share as typekin::rt::AddRhs<Share, __Token>>::add(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: Share,
            ) {
                *self = <Share as typekin::rt::AddRhs<Share, __Token>>::add(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::AddSlot<__T, __Token> for Share where
            __T: typekin::rt::Math<Share, __Token>
                + typekin::rt::Seal<Share, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Add<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <Share as typekin::rt::AddRhs<f64, __Token>>::add(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <Share as typekin::rt::AddRhs<f64, __Token>>::add(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::SubSlot<Share, __Token> for Share {}
        #[allow(private_bounds)]
        impl core::ops::Sub<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: Share,
            ) -> Self::Output {
                return <Share as typekin::rt::SubRhs<Share, __Token>>::sub(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: Share,
            ) {
                *self = <Share as typekin::rt::SubRhs<Share, __Token>>::sub(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::SubSlot<__T, __Token> for Share where
            __T: typekin::rt::Math<Share, __Token>
                + typekin::rt::Seal<Share, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <Share as typekin::rt::SubRhs<f64, __Token>>::sub(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <Share as typekin::rt::SubRhs<f64, __Token>>::sub(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::MulSlot<Share, __Token> for Share {}
        #[allow(private_bounds)]
        impl core::ops::Mul<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: Share,
            ) -> Self::Output {
                return <Share as typekin::rt::MulRhs<Share, __Token>>::mul(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: Share,
            ) {
                *self = <Share as typekin::rt::MulRhs<Share, __Token>>::mul(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::MulSlot<__T, __Token> for Share where
            __T: typekin::rt::Math<Share, __Token>
                + typekin::rt::Seal<Share, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <Share as typekin::rt::MulRhs<f64, __Token>>::mul(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <Share as typekin::rt::MulRhs<f64, __Token>>::mul(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::DivSlot<Share, __Token> for Share {}
        #[allow(private_bounds)]
        impl core::ops::Div<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: Share,
            ) -> Self::Output {
                return <Share as typekin::rt::DivRhs<Share, __Token>>::div(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: Share,
            ) {
                *self = <Share as typekin::rt::DivRhs<Share, __Token>>::div(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::DivSlot<__T, __Token> for Share where
            __T: typekin::rt::Math<Share, __Token>
                + typekin::rt::Seal<Share, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Div<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <Share as typekin::rt::DivRhs<f64, __Token>>::div(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <Share as typekin::rt::DivRhs<f64, __Token>>::div(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::RemSlot<Share, __Token> for Share {}
        #[allow(private_bounds)]
        impl core::ops::Rem<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: Share,
            ) -> Self::Output {
                return <Share as typekin::rt::RemRhs<Share, __Token>>::rem(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: Share,
            ) {
                *self = <Share as typekin::rt::RemRhs<Share, __Token>>::rem(
                    *self,
                    __rhs,
                );
            }
        }
        impl<__T> typekin::rt::RemSlot<__T, __Token> for Share where
            __T: typekin::rt::Math<Share, __Token>
                + typekin::rt::Seal<Share, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: f64,
            ) -> Self::Output {
                return <Share as typekin::rt::RemRhs<f64, __Token>>::rem(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: f64,
            ) {
                *self = <Share as typekin::rt::RemRhs<f64, __Token>>::rem(
                    *self,
                    __rhs,
                );
            }
        }
        impl core::ops::Neg for Share {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                return <Self as typekin::rt::Unary<__Token>>::neg(self);
            }
        }
        impl PartialEq<f64> for Share
        where
            f64: typekin::rt::Seal<Share, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &f64,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *__rhs,
                    );
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<f64> for Share
        where
            f64: typekin::rt::Seal<Share, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *__rhs,
                    );
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    < <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    <= <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    > <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *__rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    >= <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *__rhs,
                    );
            }
        }
        impl PartialOrd for Share {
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
        impl core::fmt::LowerExp for Share {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperExp for Share {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&__raw, __f);
            }
        }
        impl core::iter::Sum for Share {
            #[inline(always)]
            fn sum<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded + __it),
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Share> for Share {
            #[inline(always)]
            fn sum<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(*__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded + __it),
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl core::iter::Product for Share {
            #[inline(always)]
            fn product<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded * __it),
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Share> for Share {
            #[inline(always)]
            fn product<__I>(__iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let __raw = {
                    let mut __items = __iter.map(|__it| Self::raw(*__it));
                    match __items.next() {
                        Some(__first) => __items
                            .fold(__first, |__folded, __it| __folded * __it),
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(__raw);
            }
        }
        impl Typekin for Share {
            type Raw = f64;
            type Error = f64;
            const FAILURE_VALUE: &'static str = "Share: value not in 0.0..=1.0";
            const FAILURE_RESULT: &'static str =
                "Share: operation result not in 0.0..=1.0";
            const FAILURE_MAP: &'static str =
                "Share: map result not in 0.0..=1.0";
            const FAILURE_OVERFLOW: &'static str = "Share: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Share: division by zero";
            const FAILURE_SYNTAX: &'static str = "Share: text not an f64";
            const FAILURE_HEX_DIGIT: &'static str =
                "Share: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: f64) -> Result<Self, f64> {
                return if __it >= 0.0 && __it <= 1.0 {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[inline(always)]
            fn raw(self) -> f64 {
                return self.0;
            }
        }
        impl Bounded for Share {
            const DOMAIN: &'static str = "0.0..=1.0";
            const MIN: Self = Self(0.0);
            const MAX: Self = Self(1.0);
        }
        impl TryMap for Share {}
        impl Map for Share {}
        impl CoreFloat for Share {
            #[doc = " Always `false`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[inline(always)]
            fn is_nan(self) -> bool {
                return false;
            }
            #[doc = " Always `true`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[inline(always)]
            fn is_finite(self) -> bool {
                return true;
            }
            #[doc = " Always `false`: every value in the domain `0.0..=1.0` answers alike (decided by typekin at expansion)."]
            #[inline(always)]
            fn is_infinite(self) -> bool {
                return false;
            }
            #[inline(always)]
            fn abs(self) -> Self {
                let __it = Self::raw(self).abs();
                return Self(__it);
            }
            #[inline(always)]
            fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(__value) => Self::_make(__value),
                    None => None,
                };
            }
        }
        impl CoreFloatNonConst for Share {}
        impl FloatMath for Share {}
        impl FloatMathNonConst for Share {}
        impl FloatMathStd for Share {}
        impl TryIntoPrim for Share {}
        impl typekin::rt::Aspects for Share {
            type Arith = typekin::rt::Float;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Unary<__Token> for Share {}
    };
}
#[allow(unused_imports)]
use __share::Share;
#[allow(unused_imports)]
use __share::share;

#[doc(hidden)]
mod __tag {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub(super) struct Tag(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " A literal that [`Tag`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub(super) struct __TagLiteral(&'static str);

    #[doc = " Builds a [`Tag`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `tag!(value)` checks it in a `const` item, checked by `cargo check`; `tag!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[allow(unused_macros)]
    macro_rules! tag {
        (const $value: expr) => {{
            let __value = Tag::__typekin_literal_proven(
                const {
                    match Tag::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Tag: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_c2e85b1e09e6dc9c();
            __value
        }};
        ($value: expr) => {{
            const _: () = {
                match Tag::__typekin_literal($value) {
                    ::core::option::Option::Some(__proof) => __proof,
                    ::core::option::Option::None => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Tag: literal rejected by len: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            };
            let __value = Tag::__typekin_literal_proven(
                const {
                    match Tag::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Tag: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_c2e85b1e09e6dc9c();
            __value
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use tag;
    impl Tag {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_c2e85b1e09e6dc9c(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl Tag {
            #[must_use]
            #[inline(always)]
            fn is_valid(__value: &str) -> bool {
                1u64 <= __value.len() as u64 && __value.len() as u64 <= 8u64
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, ()> {
                return if Self::is_valid(__value.as_str()) {
                    Ok(Self(__value))
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub fn try_from_str(__value: &str) -> Result<Self, ()> {
                return Self::try_make(<String as From<&str>>::from(__value));
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, ()>
            where
                __F: FnOnce(&mut String),
            {
                let mut __value = self.0;
                __function(&mut __value);
                return Self::try_make(__value);
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> String {
                return self.0;
            }
            #[doc = r" The text."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Tag {
            #[doc = r" The literal macro's check: `__value`'s proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                __value: &'static str
            ) -> Option<__TagLiteral> {
                return if 1u64 <= __value.len() as u64
                    && __value.len() as u64 <= 8u64
                {
                    Some(__TagLiteral(__value))
                }
                else {
                    None
                };
            }
            #[doc = r" The literal macro's value, built from a proof without"]
            #[doc = r" validation; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn __typekin_literal_proven(__proof: __TagLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(__proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(__proof.0));
            }
        }
        impl Typekin for Tag {
            type Raw = String;
            type Error = ();
            const FAILURE_VALUE: &'static str = "Tag: value rejected by len";
            const FAILURE_RESULT: &'static str =
                "Tag: operation result rejected by len";
            const FAILURE_MAP: &'static str = "Tag: map result rejected by len";
            const FAILURE_OVERFLOW: &'static str = "Tag: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Tag: division by zero";
            const FAILURE_SYNTAX: &'static str = "Tag: text not ";
            const FAILURE_HEX_DIGIT: &'static str =
                "Tag: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: String) -> Result<Self, ()> {
                let __value = __it;
                return if Self::is_valid(__value.as_str()) {
                    Ok(Self(__value))
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl Text for Tag {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl TextString for Tag {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl TextEdit for Tag {}
        impl core::ops::Add<&str> for Tag {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __text: &str,
            ) -> Self {
                return match self.map(|__value| __value.push_str(__text)) {
                    Ok(__value) => __value,
                    Err(_) => {
                        core::panic!(
                            "Tag: text addition result rejected by len"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Tag {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Tag {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Tag {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Tag {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Tag {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("Tag")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Tag {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), __state);
            }
        }
        impl PartialEq for Tag {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl Eq for Tag {}
        impl PartialOrd for Tag {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for Tag {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<Tag> for String {
            #[inline(always)]
            fn from(__value: Tag) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for Tag {
            type Err = ();
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, ()> {
                return Self::try_make(<String as From<&str>>::from(__text));
            }
        }
        impl core::fmt::Display for Tag {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        impl Tag {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (1u64, 8u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
use __tag::__TagLiteral;
#[allow(unused_imports)]
use __tag::Tag;
#[allow(unused_imports)]
use __tag::tag;

#[doc(hidden)]
mod __window {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
        ::core::hash::Hash,
    )]
    pub(super) struct Window(Duration);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Builds a [`Window`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `window!(value)` uses a `const` item, checked by `cargo check`; `window!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! window {
        (const $value: expr) => {
            const {
                match Window::try_from_count($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_8465a45e9573d24e();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Window: literal not in 1..=60: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const __TYPEKIN_LIT_8465A45E9573D24E: Window =
                match Window::try_from_count($value) {
                    ::core::result::Result::Ok(__value) => {
                        __value.__typekin_lit_8465a45e9573d24e();
                        __value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Window: literal not in 1..=60: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            __TYPEKIN_LIT_8465A45E9573D24E
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use window;
    impl Window {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_8465a45e9573d24e(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        impl Window {
            #[doc = " The number of secs this duration holds."]
            #[must_use]
            #[inline(always)]
            pub const fn count(self) -> u64 {
                return Duration::as_secs(&self.0);
            }
            #[doc = r" The `Duration`."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> Duration {
                return self.0;
            }
            #[doc = " The duration of `__count` secs, when the domain admits the count."]
            #[inline(always)]
            pub const fn try_from_count(__count: u64) -> Result<Self, u64> {
                return if (__count >= 1) & (__count <= 60) {
                    Ok(Self(Duration::from_secs(__count)))
                }
                else {
                    Err(__count)
                };
            }
            #[doc = " `__value`, when it is a whole number of secs the domain admits; it is never rounded."]
            #[inline(always)]
            pub const fn try_make(__value: Duration) -> Result<Self, Duration> {
                let secs = Duration::as_secs(&__value);
                let nanos = Duration::subsec_nanos(&__value);
                if nanos != 0 {
                    return Err(__value);
                }
                let __count = secs;
                if !((__count >= 1) & (__count <= 60)) {
                    return Err(__value);
                }
                return Ok(Self(__value));
            }
        }
        impl Window {
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=60";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(Duration::from_secs(1));
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(Duration::from_secs(60));
            #[doc = " The duration of `__count` secs clamped into the domain `1..=60`: `__count` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn from_count_clamped(__count: u64) -> Self {
                let __count = if __count < 1 {
                    1
                }
                else if __count > 60 {
                    60
                }
                else {
                    __count
                };
                debug_assert!(
                    ((__count >= (1)) & (__count <= (60))),
                    "typekin clamp violated",
                );
                return Self(Duration::from_secs(__count));
            }
        }
        impl Typekin for Window {
            type Raw = Duration;
            type Error = Duration;
            const FAILURE_VALUE: &'static str = "Window: secs not in 1..=60";
            const FAILURE_RESULT: &'static str =
                "Window: operation result not in 1..=60";
            const FAILURE_MAP: &'static str =
                "Window: map result not in 1..=60";
            const FAILURE_OVERFLOW: &'static str =
                "Window: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Window: division by zero";
            const FAILURE_SYNTAX: &'static str = "Window: text not a u64";
            const FAILURE_HEX_DIGIT: &'static str =
                "Window: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: Duration) -> Result<Self, Duration> {
                let __value = __it;
                let secs = Duration::as_secs(&__value);
                let nanos = Duration::subsec_nanos(&__value);
                if nanos != 0 {
                    return Err(__value);
                }
                let __count = secs;
                if !((__count >= 1) & (__count <= 60)) {
                    return Err(__value);
                }
                return Ok(Self(__value));
            }
            #[inline(always)]
            fn raw(self) -> Duration {
                return self.0;
            }
        }
        impl Bounded for Window {
            const DOMAIN: &'static str = "1..=60";
            const MIN: Self = Self(Duration::from_secs(1));
            const MAX: Self = Self(Duration::from_secs(60));
        }
        impl UnitDuration for Window {
            type CountError = u64;
            #[inline(always)]
            fn count(self) -> u64 {
                return Duration::as_secs(&self.0);
            }
            #[inline(always)]
            fn try_from_count(__count: u64) -> Result<Self, u64> {
                return if (__count >= 1) & (__count <= 60) {
                    Ok(Self(Duration::from_secs(__count)))
                }
                else {
                    Err(__count)
                };
            }
        }
        impl From<Window> for Duration {
            #[inline(always)]
            fn from(__value: Window) -> Self {
                return __value.0;
            }
        }
    };
}
#[allow(unused_imports)]
use __window::Window;
#[allow(unused_imports)]
use __window::window;

#[doc(hidden)]
mod __uid {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::hash::Hash,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub(super) struct Uid([u8; 4]);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl Typekin for Uid {
            type Raw = [u8; 4];
            type Error = core::convert::Infallible;
            const FAILURE_VALUE: &'static str = "Uid: value rejected";
            const FAILURE_RESULT: &'static str =
                "Uid: operation result rejected";
            const FAILURE_MAP: &'static str = "Uid: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "Uid: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Uid: division by zero";
            const FAILURE_SYNTAX: &'static str = "Uid: text not 8 hex digits";
            const FAILURE_HEX_DIGIT: &'static str =
                "Uid: character not a hex digit";
            #[inline(always)]
            fn try_construct(
                __it: [u8; 4]
            ) -> Result<Self, core::convert::Infallible> {
                return Ok(Self(__it));
            }
            #[inline(always)]
            fn raw(self) -> [u8; 4] {
                return self.0;
            }
        }
        impl Construct for Uid {
            #[inline(always)]
            fn construct(__it: [u8; 4]) -> Self {
                return Self(__it);
            }
        }
        impl HexBytes<4> for Uid {
            type Text = [u8; 8];
            const BLANK: Self::Text = [0u8; 8];
            const UPPER: bool = false;
        }
        impl Uid {
            #[must_use]
            #[inline(always)]
            pub const fn from_bytes(__bytes: [u8; 4]) -> Self {
                return Self(__bytes);
            }
            #[must_use]
            #[inline(always)]
            pub const fn bytes(&self) -> &[u8; 4] {
                return &self.0;
            }
            #[doc = r" The bytes."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> [u8; 4] {
                return self.0;
            }
        }
        impl From<[u8; 4]> for Uid {
            #[inline(always)]
            fn from(__bytes: [u8; 4]) -> Self {
                return Self(__bytes);
            }
        }
        impl From<Uid> for [u8; 4] {
            #[inline(always)]
            fn from(__value: Uid) -> Self {
                return __value.0;
            }
        }
        impl AsRef<[u8]> for Uid {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return &self.0;
            }
        }
        impl core::fmt::Debug for Uid {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("Uid")
                    .field(&typekin::rt::hex::HexText(
                        <Uid as HexBytes<4>>::encode(&self.0),
                    ))
                    .finish();
            }
        }
        impl core::fmt::Display for Uid {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(
                    &typekin::rt::hex::HexText(<Uid as HexBytes<4>>::encode(
                        &self.0,
                    )),
                    __formatter,
                );
            }
        }
    };
}
#[allow(unused_imports)]
use __uid::Uid;

#[doc(hidden)]
mod __perm {
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::Eq,
        ::core::cmp::PartialEq,
        ::core::cmp::Ord,
        ::core::cmp::PartialOrd,
        ::core::marker::Copy,
        ::core::hash::Hash,
        ::core::fmt::Debug,
    )]
    #[repr(u8)]
    pub(super) enum Perm {
        Read = 0b001,
        Write = 0b010,
        Exec = 0b100,
    }
    #[allow(unused_imports)]
    use super::*;
    #[derive(
        ::core::clone::Clone, ::core::cmp::PartialEq, ::core::marker::Copy,
    )]
    #[repr(transparent)]
    pub(super) struct PermValue(u8);

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        use typekin::rt::{
            FlagEnum as _,
            FlagEnumNonConst as _,
            FlagSet as _,
            FlagSetNonConst as _,
        };
        #[allow(clippy::unnecessary_cast)]
        const KNOWN: u8 =
            0 as u8 | Perm::Read as u8 | Perm::Write as u8 | Perm::Exec as u8;
        if !(size_of::<PermValue>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<PermValue>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl typekin::rt::Seal<PermValue, __Token> for PermValue {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl typekin::rt::Seal<PermValue, __Token> for Perm {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Perm::raw(self);
            }
        }
        impl typekin::rt::Bit<PermValue, __Token> for Perm {}
        impl typekin::rt::TryMake<PermValue, __Token> for Perm {}
        impl typekin::rt::Make<PermValue, __Token> for Perm {}
        impl typekin::rt::TryMake<PermValue, __Token> for PermValue {}
        impl typekin::rt::Make<PermValue, __Token> for PermValue {}
        impl typekin::rt::Seal<PermValue, __Token> for u8 {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return self as u8;
            }
        }
        impl typekin::rt::Bit<PermValue, __Token> for u8 {}
        impl typekin::rt::TryMake<PermValue, __Token> for u8 {}
        impl typekin::rt::Make<PermValue, __Token> for u8 {}
        impl typekin::rt::Math<PermValue, __Token> for u8 {}
        impl typekin::rt::Rel<PermValue, __Token> for u8 {}
        impl PermValue {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::AddRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::AddRhs<__T, __Token>,
            {
                return<Self as typekin::rt::AddRhs<__T, __Token> > ::checked_add(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::SubRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::SubRhs<__T, __Token>,
            {
                return<Self as typekin::rt::SubRhs<__T, __Token> > ::checked_sub(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::MulRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::MulRhs<__T, __Token>,
            {
                return<Self as typekin::rt::MulRhs<__T, __Token> > ::checked_mul(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::DivRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::DivRhs<__T, __Token>,
            {
                return<Self as typekin::rt::DivRhs<__T, __Token> > ::checked_div(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<__T>(
                self,
                __rhs: __T,
            ) -> Option<<Self as typekin::rt::RemRhs<__T, __Token>>::Value>
            where
                Self: typekin::rt::RemRhs<__T, __Token>,
            {
                return<Self as typekin::rt::RemRhs<__T, __Token> > ::checked_rem(self, __rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                return <Self as typekin::rt::Shift<__Token>>::checked_shl(
                    self,
                    __rhs,
                );
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                __rhs: usize,
            ) -> Option<Self> {
                return <Self as typekin::rt::Shift<__Token>>::checked_shr(
                    self,
                    __rhs,
                );
            }
        }
        impl PermValue {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(__it: __T) -> PermValue
            where
                __T: typekin::rt::Make<PermValue, __Token>,
            {
                return <__T as typekin::rt::Make<PermValue, __Token>>::make(
                    __it,
                );
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(__it: __T) -> Result<PermValue, u8>
            where
                __T: typekin::rt::TryMake<PermValue, __Token>,
            {
                return<__T as typekin::rt::TryMake<PermValue, __Token> > ::try_make(__it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(__it: u8) -> PermValue {
                return Self::_or_panic(__it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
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
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(__it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(__it: u8) -> Self {
                return Self(__it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(__it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(__it));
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 255u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = Some([true; 256]);
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: u8) -> Option<Self> {
                return Some(Self(__value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                return Some(Self(__value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl PermValue {
            #[must_use]
            #[inline(always)]
            pub const fn byte0(self) -> u8 {
                return (Self::raw(self) >> 8 * 0usize & 0xFF as u8) as u8;
            }
        }
        impl AsRef<u8> for PermValue {
            #[inline(always)]
            fn as_ref(&self) -> &u8 {
                return &self.0;
            }
        }
        impl Into<usize> for PermValue {
            #[inline(always)]
            fn into(self) -> usize {
                return Self::into_usize(self);
            }
        }
        impl Into<isize> for PermValue {
            #[inline(always)]
            fn into(self) -> isize {
                return Self::into_isize(self);
            }
        }
        impl Into<u8> for PermValue {
            #[inline(always)]
            fn into(self) -> u8 {
                return Self::into_u8(self);
            }
        }
        impl Into<u16> for PermValue {
            #[inline(always)]
            fn into(self) -> u16 {
                return Self::into_u16(self);
            }
        }
        impl Into<u32> for PermValue {
            #[inline(always)]
            fn into(self) -> u32 {
                return Self::into_u32(self);
            }
        }
        impl Into<u64> for PermValue {
            #[inline(always)]
            fn into(self) -> u64 {
                return Self::into_u64(self);
            }
        }
        impl Into<u128> for PermValue {
            #[inline(always)]
            fn into(self) -> u128 {
                return Self::into_u128(self);
            }
        }
        impl Into<i16> for PermValue {
            #[inline(always)]
            fn into(self) -> i16 {
                return Self::into_i16(self);
            }
        }
        impl Into<i32> for PermValue {
            #[inline(always)]
            fn into(self) -> i32 {
                return Self::into_i32(self);
            }
        }
        impl Into<i64> for PermValue {
            #[inline(always)]
            fn into(self) -> i64 {
                return Self::into_i64(self);
            }
        }
        impl Into<i128> for PermValue {
            #[inline(always)]
            fn into(self) -> i128 {
                return Self::into_i128(self);
            }
        }
        impl Into<f32> for PermValue {
            #[inline(always)]
            fn into(self) -> f32 {
                return Self::into_f32(self);
            }
        }
        impl Into<f64> for PermValue {
            #[inline(always)]
            fn into(self) -> f64 {
                return Self::into_f64(self);
            }
        }
        impl TryInto<i8> for PermValue {
            type Error = ();
            #[inline(always)]
            fn try_into(self) -> Result<i8, Self::Error> {
                return <Self as TryIntoPrim>::try_into_i8(self);
            }
        }
        impl core::fmt::Debug for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f.debug_tuple("PermValue").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PermValue {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        impl Eq for PermValue {}
        impl Ord for PermValue {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(__that).unwrap();
            }
        }
        impl typekin::rt::AddSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::Add<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::AddRhs<
                    PermValue,
                    __Token,
                >>::add(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::AddRhs<
                    PermValue,
                    __Token,
                >>::add(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::AddSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Math<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <PermValue as typekin::rt::AddRhs<u8, __Token>>::add(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <PermValue as typekin::rt::AddRhs<u8, __Token>>::add(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::SubSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::Sub<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::SubRhs<
                    PermValue,
                    __Token,
                >>::sub(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::SubRhs<
                    PermValue,
                    __Token,
                >>::sub(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::SubSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Math<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <PermValue as typekin::rt::SubRhs<u8, __Token>>::sub(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <PermValue as typekin::rt::SubRhs<u8, __Token>>::sub(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::MulSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::Mul<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::MulRhs<
                    PermValue,
                    __Token,
                >>::mul(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::MulRhs<
                    PermValue,
                    __Token,
                >>::mul(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::MulSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Math<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <PermValue as typekin::rt::MulRhs<u8, __Token>>::mul(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <PermValue as typekin::rt::MulRhs<u8, __Token>>::mul(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::DivSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::Div<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::DivRhs<
                    PermValue,
                    __Token,
                >>::div(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::DivRhs<
                    PermValue,
                    __Token,
                >>::div(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::DivSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Math<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <PermValue as typekin::rt::DivRhs<u8, __Token>>::div(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <PermValue as typekin::rt::DivRhs<u8, __Token>>::div(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::RemSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::Rem<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::RemRhs<
                    PermValue,
                    __Token,
                >>::rem(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::RemRhs<
                    PermValue,
                    __Token,
                >>::rem(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::RemSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Math<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return <PermValue as typekin::rt::RemRhs<u8, __Token>>::rem(
                    self,
                    __rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self = <PermValue as typekin::rt::RemRhs<u8, __Token>>::rem(
                    *self,
                    __rhs,
                );
            }
        }
        impl typekin::rt::BitAndSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::BitAnd<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::BitAndRhs<
                    PermValue,
                    __Token,
                >>::bitand(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<PermValue> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::BitAndRhs<
                    PermValue,
                    __Token,
                >>::bitand(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::BitAndSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Bit<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Perm> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: Perm,
            ) -> Self::Output {
                return<PermValue as typekin::rt::BitAndRhs<Perm, __Token> > ::bitand(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return<PermValue as typekin::rt::BitAndRhs< u8, __Token> > ::bitand(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Perm> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: Perm,
            ) {
                *self =  <PermValue as typekin::rt::BitAndRhs<Perm, __Token> > ::bitand(*self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self =
                    <PermValue as typekin::rt::BitAndRhs<u8, __Token>>::bitand(
                        *self,
                        __rhs,
                    );
            }
        }
        impl typekin::rt::BitOrSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::BitOr<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::BitOrRhs<
                    PermValue,
                    __Token,
                >>::bitor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<PermValue> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::BitOrRhs<
                    PermValue,
                    __Token,
                >>::bitor(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::BitOrSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Bit<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Perm> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: Perm,
            ) -> Self::Output {
                return<PermValue as typekin::rt::BitOrRhs<Perm, __Token> > ::bitor(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return<PermValue as typekin::rt::BitOrRhs< u8, __Token> > ::bitor(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Perm> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: Perm,
            ) {
                *self =
                    <PermValue as typekin::rt::BitOrRhs<Perm, __Token>>::bitor(
                        *self,
                        __rhs,
                    );
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self =
                    <PermValue as typekin::rt::BitOrRhs<u8, __Token>>::bitor(
                        *self,
                        __rhs,
                    );
            }
        }
        impl typekin::rt::BitXorSlot<PermValue, __Token> for PermValue {}
        #[allow(private_bounds)]
        impl core::ops::BitXor<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as typekin::rt::BitXorRhs<
                    PermValue,
                    __Token,
                >>::bitxor(self, __rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<PermValue> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: PermValue,
            ) {
                *self = <PermValue as typekin::rt::BitXorRhs<
                    PermValue,
                    __Token,
                >>::bitxor(*self, __rhs);
            }
        }
        impl<__T> typekin::rt::BitXorSlot<__T, __Token> for PermValue where
            __T: typekin::rt::Bit<PermValue, __Token>
                + typekin::rt::Seal<PermValue, __Token>
        {
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Perm> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: Perm,
            ) -> Self::Output {
                return<PermValue as typekin::rt::BitXorRhs<Perm, __Token> > ::bitxor(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: u8,
            ) -> Self::Output {
                return<PermValue as typekin::rt::BitXorRhs< u8, __Token> > ::bitxor(self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Perm> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: Perm,
            ) {
                *self =  <PermValue as typekin::rt::BitXorRhs<Perm, __Token> > ::bitxor(*self, __rhs,);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                __rhs: u8,
            ) {
                *self =
                    <PermValue as typekin::rt::BitXorRhs<u8, __Token>>::bitxor(
                        *self,
                        __rhs,
                    );
            }
        }
        impl core::ops::Shl<usize> for PermValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shl(self, __rhs);
            }
        }
        impl core::ops::ShlAssign<usize> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                __rhs: usize,
            ) {
                *self =
                    <Self as typekin::rt::Shift<__Token>>::shl(*self, __rhs);
            }
        }
        impl core::ops::Shr<usize> for PermValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shr(self, __rhs);
            }
        }
        impl core::ops::ShrAssign<usize> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                __rhs: usize,
            ) {
                *self =
                    <Self as typekin::rt::Shift<__Token>>::shr(*self, __rhs);
            }
        }
        impl core::fmt::Binary for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&__raw, __f);
            }
        }
        impl core::fmt::Octal for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&__raw, __f);
            }
        }
        impl core::fmt::LowerHex for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&__raw, __f);
            }
        }
        impl core::fmt::UpperHex for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&__raw, __f);
            }
        }
        impl PartialEq<u8> for PermValue
        where
            u8: typekin::rt::Seal<PermValue, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &u8,
            ) -> bool {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <u8 as typekin::rt::Seal<PermValue, __Token>>::conversion(
                        *__rhs,
                    );
                return __lhs == __rhs;
            }
        }
        impl PartialOrd<u8> for PermValue
        where
            u8: typekin::rt::Seal<PermValue, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let __lhs = Self::raw(*self);
                let __rhs =
                    <u8 as typekin::rt::Seal<PermValue, __Token>>::conversion(
                        *__rhs,
                    );
                return PartialOrd::partial_cmp(&__lhs, &__rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)< < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*__rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)<= < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*__rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)> < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*__rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                __rhs: &u8,
            ) -> bool {
                return Self::raw(*self)>= < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*__rhs);
            }
        }
        impl PartialOrd for PermValue {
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
        impl Typekin for PermValue {
            type Raw = u8;
            type Error = u8;
            const FAILURE_VALUE: &'static str = "PermValue: value rejected";
            const FAILURE_RESULT: &'static str =
                "PermValue: operation result rejected";
            const FAILURE_MAP: &'static str = "PermValue: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "PermValue: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "PermValue: division by zero";
            const FAILURE_SYNTAX: &'static str =
                "PermValue: text not Perm names and hex bits";
            const FAILURE_HEX_DIGIT: &'static str =
                "PermValue: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(__it));
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl Construct for PermValue {
            #[inline(always)]
            fn construct(__it: u8) -> Self {
                return Self::_or_panic(__it);
            }
        }
        impl TryMap for PermValue {}
        impl Map for PermValue {}
        impl CoreInt for PermValue {}
        impl UnsignedCoreInt for PermValue {}
        impl UnsignedCoreIntNonConst for PermValue {}
        impl TryIntoPrim for PermValue {}
        impl typekin::rt::Aspects for PermValue {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Shift<__Token> for PermValue {}
        impl PermValue {
            #[allow(non_upper_case_globals)]
            pub const Read: Self = Self::_or_panic(Perm::Read as u8);
            #[allow(non_upper_case_globals)]
            pub const Write: Self = Self::_or_panic(Perm::Write as u8);
            #[allow(non_upper_case_globals)]
            pub const Exec: Self = Self::_or_panic(Perm::Exec as u8);
        }
        impl From<Perm> for PermValue {
            #[inline(always)]
            fn from(__flag: Perm) -> Self {
                return __flag.into_value();
            }
        }
        impl core::ops::Not for PermValue {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.complemented();
            }
        }
        impl core::fmt::Display for Perm {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.name(), __f);
            }
        }
        impl<__T> core::ops::BitAnd<__T> for Perm
        where
            __T: typekin::rt::Bit<PermValue, __FlagToken>
                + typekin::rt::Seal<PermValue, __FlagToken>,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = <__T as typekin::rt::Seal<
                    PermValue,
                    __FlagToken,
                >>::conversion(__rhs);
                return self
                    .into_value()
                    .intersection(PermValue::from_bits_retain(__rhs));
            }
        }
        impl<__T> core::ops::BitOr<__T> for Perm
        where
            __T: typekin::rt::Bit<PermValue, __FlagToken>
                + typekin::rt::Seal<PermValue, __FlagToken>,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = <__T as typekin::rt::Seal<
                    PermValue,
                    __FlagToken,
                >>::conversion(__rhs);
                return self
                    .into_value()
                    .union(PermValue::from_bits_retain(__rhs));
            }
        }
        impl<__T> core::ops::BitXor<__T> for Perm
        where
            __T: typekin::rt::Bit<PermValue, __FlagToken>
                + typekin::rt::Seal<PermValue, __FlagToken>,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                __rhs: __T,
            ) -> Self::Output {
                let __rhs = <__T as typekin::rt::Seal<
                    PermValue,
                    __FlagToken,
                >>::conversion(__rhs);
                return self
                    .into_value()
                    .symmetric_difference(PermValue::from_bits_retain(__rhs));
            }
        }
        impl core::ops::Shl<usize> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return self.into_value() << __rhs;
            }
        }
        impl core::ops::Shr<usize> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                __rhs: usize,
            ) -> Self::Output {
                return self.into_value() >> __rhs;
            }
        }
        impl PartialEq<PermValue> for Perm {
            #[inline(always)]
            fn eq(
                &self,
                __rhs: &PermValue,
            ) -> bool {
                return self.raw() == __rhs.raw();
            }
        }
        impl PartialOrd<PermValue> for Perm {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __rhs: &PermValue,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&__rhs.raw());
            }
        }
        impl core::ops::Not for Perm {
            type Output = PermValue;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        impl FlagEnum for Perm {
            type Value = PermValue;
            #[inline(always)]
            fn name(self) -> &'static str {
                return match self {
                    Perm::Read => "Read",
                    Perm::Write => "Write",
                    Perm::Exec => "Exec",
                };
            }
            #[inline(always)]
            fn items() -> &'static [Self] {
                const ITEMS: &'static [Perm] = &[
                    Perm::Read,
                    Perm::Write,
                    Perm::Exec,
                ];
                return ITEMS;
            }
            #[inline(always)]
            fn from_name(__name: &str) -> Option<Self> {
                return match __name {
                    "Read" => Some(Perm::Read),
                    "Write" => Some(Perm::Write),
                    "Exec" => Some(Perm::Exec),
                    _ => None,
                };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self as u8;
            }
            const FAILURE_FLAG_NAME: &'static str = "Perm: unknown flag name";
            const FAILURE_FLAG_VALUE: &'static str = "Perm: unknown flag value";
        }
        impl FlagEnumNonConst for Perm {}
        impl FlagSet for PermValue {
            type Flag = Perm;
            const ALL: u8 = KNOWN;
        }
        impl FlagSetNonConst for PermValue {}
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __FlagToken;

        impl typekin::rt::Seal<PermValue, __FlagToken> for Perm {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return Perm::raw(self);
            }
        }
        impl typekin::rt::Bit<PermValue, __FlagToken> for Perm {}
        impl typekin::rt::Seal<PermValue, __FlagToken> for PermValue {
            #[inline(always)]
            fn conversion(self) -> u8 {
                return PermValue::raw(self);
            }
        }
        impl typekin::rt::Bit<PermValue, __FlagToken> for PermValue {}
        impl core::fmt::Display for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return typekin::rt::flags::format::<Perm>(
                    self.bits(),
                    __formatter,
                );
            }
        }
        impl core::str::FromStr for Perm {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(__source.trim()).ok_or(());
            }
        }
        impl core::str::FromStr for PermValue {
            type Err = ();
            #[inline(always)]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                let __source = __source.trim();
                let __bits = match typekin::rt::flags::parse::<Perm>(__source) {
                    Ok(__bits) => __bits,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(__bits));
            }
        }
    };
}
#[allow(unused_imports)]
use __perm::Perm;
#[allow(unused_imports)]
use __perm::PermValue;

#[doc(hidden)]
mod __frame {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct Frame(u8);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " The field values of [`Frame`], for `make` and `fields`."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
    )]
    pub(super) struct FrameValues {
        pub(crate) on: bool,
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<Frame>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<Frame>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        #[doc = r" The seal of this item's runtime protocol and operators: only"]
        #[doc = r" code that names it implements them (ADR 0038). Public, so"]
        #[doc = r" bounds and projections naming it pass privacy checks; the"]
        #[doc = r" `const _` scope keeps it unnameable."]
        pub struct __Token;

        impl Frame {
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(__it: u8) -> Result<Self, u8> {
                return if __typekin_packed_valid(__it) {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(__it: u8) -> Self {
                return if __typekin_packed_valid(__it) {
                    Self(__it)
                }
                else {
                    core::panic!(
                        "Frame: value has unclaimed bits set or an invalid field"
                    )
                };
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
            )> = None;
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "Frame is a packed record, whose validation of unclaimed bits and fields is opaque to subdomain proofs";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut __table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let __value: u8 = __index as u8;
                    __table[__index] = __typekin_packed_valid(__value);
                    __index += 1;
                }
                Some(__table)
            };
            #[doc = r" `__value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(__value: u8) -> Option<Self> {
                return if __typekin_packed_valid(__value) {
                    Some(Self(__value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(__value: u8) -> Option<Self> {
                return if __typekin_packed_valid(__value) {
                    Some(Self(__value))
                }
                else {
                    None
                };
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Frame {}
        impl core::hash::Hash for Frame {
            #[inline(always)]
            fn hash<__H>(
                &self,
                __state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, __state);
            }
        }
        impl Eq for Frame {}
        impl Typekin for Frame {
            type Raw = u8;
            type Error = u8;
            const FAILURE_VALUE: &'static str =
                "Frame: value has unclaimed bits set or an invalid field";
            const FAILURE_RESULT: &'static str = "Frame: operation result has unclaimed bits set or an invalid field";
            const FAILURE_MAP: &'static str =
                "Frame: map result has unclaimed bits set or an invalid field";
            const FAILURE_OVERFLOW: &'static str = "Frame: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Frame: division by zero";
            const FAILURE_SYNTAX: &'static str = "Frame: text not a u8";
            const FAILURE_HEX_DIGIT: &'static str =
                "Frame: character not a hex digit";
            #[inline(always)]
            fn try_construct(__it: u8) -> Result<Self, u8> {
                return if __typekin_packed_valid(__it) {
                    Ok(Self(__it))
                }
                else {
                    Err(__it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        #[must_use]
        #[inline(always)]
        const fn __typekin_packed_valid(__raw: u8) -> bool {
            if __raw & 0xfe != 0 {
                return false;
            }
            return true;
        }
        impl Frame {
            #[doc = r" Builds the record from its field values. Cannot fail: each"]
            #[doc = r" value is valid for its type, and each type's values fit its"]
            #[doc = r" bits (proven at compile time)."]
            #[must_use]
            #[inline(always)]
            pub const fn make(__values: FrameValues) -> Self {
                let __raw: u8 = (__values.on as u8) << 0;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(__raw);
            }
            #[doc = r" The record's field values."]
            #[must_use]
            #[inline(always)]
            pub const fn fields(self) -> FrameValues {
                return FrameValues { on: Self::on(self) };
            }
            #[must_use]
            #[inline(always)]
            pub(crate) const fn on(self) -> bool {
                let __raw: u8 = self.0;
                return __raw >> 0 & 1 != 0;
            }
            #[must_use]
            #[inline(always)]
            pub(crate) const fn with_on(
                self,
                on: bool,
            ) -> Self {
                let __raw: u8 = self.0 & 0xfe | (on as u8) << 0;
                debug_assert!(
                    __typekin_packed_valid(__raw),
                    "typekin packed record invariant violated",
                );
                return Self(__raw);
            }
        }
        impl core::fmt::Debug for Frame {
            #[inline(always)]
            fn fmt(
                &self,
                __f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __f
                    .debug_struct("Frame")
                    .field("on", &Self::on(*self))
                    .finish();
            }
        }
    };
}
#[allow(unused_imports)]
use __frame::Frame;
#[allow(unused_imports)]
use __frame::FrameValues;

/// Any wrapper from its raw value, through the runtime alone.
fn parse<T: Nominal<Raw = u16>>(text: &str) -> Option<T> {
    let raw = text.parse().ok()?;
    return T::try_construct(raw).ok();
}

/// One more, where the type allows it.
fn retry_once_more<T: Limit<Raw = u8>>(it: T) -> Option<T> {
    return it.try_map(|raw| raw + 1).ok();
}

/// The flags of any bitflag value, by name.
fn names<V: FlagSetNonConst>(value: V) -> Vec<&'static str> {
    return value.iter_names().map(|(name, _)| name).collect();
}

fn main() {
    let http: Port = parse("80").unwrap();
    let rejected = parse::<Port>("0");
    // `Construct` exists only where every raw value is valid.
    let count = Count::construct(3);
    let retries: Retries = "9".parse().unwrap();
    let ticket = Ticket::FIRST;

    assert_eq!(http.raw(), 80);
    assert!(rejected.is_none());
    assert_eq!(Port::FAILURE_VALUE, "Port: value not in 1..=1023");
    assert_eq!(retry_once_more(retries).map(Retries::raw), Some(10));
    assert!(retry_once_more(retries.map(|raw| raw + 1)).is_none());
    assert_eq!(count.count_ones(), 2);
    assert_eq!(count.try_into_u8(), Ok(3));
    assert_eq!(ticket.next().raw(), 2);
    assert_eq!(ticket.next().next().checked_next(), None);

    let share = Share::try_make(0.25).unwrap();
    assert_eq!(share.sqrt().raw(), 0.5);

    let tag = Tag::try_from_str("rt").unwrap().try_push('!').unwrap();
    assert_eq!((tag.as_str(), tag.len()), ("rt!", 3));
    assert!(tag.try_push_str(" too long").is_err());

    let window = Window::try_from_count(40).unwrap();
    assert_eq!(window.checked_add(window), None);
    assert_eq!(window.checked_div(2).map(Window::count), Some(20));

    let uid = Uid::construct([
        0xde,
        0xad,
        0xbe,
        0xef,
    ]);
    assert_eq!(uid.to_string(), "deadbeef");
    assert_eq!(Uid::decode("DEADBEEF"), Ok(uid.raw()));

    let perms = Perm::Read | Perm::Exec;
    assert_eq!(perms.to_string(), "Read | Exec");
    assert_eq!(names(perms.complemented()), ["Write"]);

    let frame = Frame::try_construct(1).unwrap();
    assert!(frame.on());
    assert!(Frame::try_construct(2).is_err());

    println!("port {}, count {}", http.raw(), count.raw());
}
