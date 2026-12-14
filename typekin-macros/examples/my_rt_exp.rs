//! `with = rt`: the type implements the runtime traits of `typekin::rt`
//! (`typekin`'s `rt` feature; `rt_std` and `rt_alloc` for float math and
//! text), so generic code can build and read any typekin wrapper. `make`,
//! `try_make`, and `raw` stay inherent `const fn`s; what the runtime
//! provides, such as `map`, `into_u64`, `try_into_u8` and `checked_add`,
//! needs the prelude below. These trait methods are not const on stable.
//! Ordinary operators and `From` need no import. Bit-part reads like
//! `byte0` stay inherent and stable-const.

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

    #[doc = " Builds a [`Port`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `port!(value)` uses a `const` item, checked by `cargo check`; `port!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! port {
        (const $value: expr) => {
            const {
                match Port::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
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
                    ::core::result::Result::Ok(__value @ _) => {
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
            pub fn of<__T>(it: __T) -> Port
            where
                __T: typekin::rt::Make<Port, __Token>,
            {
                return <__T as typekin::rt::Make<Port, __Token>>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Port, u16>
            where
                __T: typekin::rt::TryMake<Port, __Token>,
            {
                return <__T as typekin::rt::TryMake<Port, __Token>>::try_make(
                    it,
                );
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 1023);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
                };
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u16) -> bool {
                return (value >= 1) & (value <= 1023);
            }
            #[inline(always)]
            #[track_caller]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u16) -> Self {
                return if (it >= 1) & (it <= 1023) {
                    Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    })
                }
                else {
                    core::panic!("Port: value not in 1..=1023")
                };
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    Self::__is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self({
                    let value = raw;
                    if cfg!(debug_assertions) && value == 0 {
                        core::panic!("Port: zero cannot be stored")
                    }
                    unsafe { core::num::NonZeroU16::new_unchecked(value) }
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
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u16) -> Option<Self> {
                return if (value >= 1) & (value <= 1023) {
                    Some(Self({
                        let value = value;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    None
                };
            }
        }
        impl core::fmt::Debug for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Port")
                    .field(&{
                        let raw = self.0.get();
                        #[allow(unused_comparisons)]
                        let held = (1 <= raw) & (raw <= 1023);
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
        impl core::hash::Hash for Port {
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
                        let held = (1 <= raw) & (raw <= 1023);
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
        impl Eq for Port {}
        impl typekin::rt::Typekin for Port {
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
            #[inline(always)]
            #[track_caller]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return if (it >= 1) & (it <= 1023) {
                    Ok(Self({
                        let value = it;
                        if cfg!(debug_assertions) && value == 0 {
                            core::panic!("Port: zero cannot be stored")
                        }
                        unsafe { core::num::NonZeroU16::new_unchecked(value) }
                    }))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return {
                    let raw = self.0.get();
                    #[allow(unused_comparisons)]
                    let held = (1 <= raw) & (raw <= 1023);
                    debug_assert!(held, "typekin storage invariant violated");
                    unsafe { core::hint::assert_unchecked(held) };
                    raw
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
        impl typekin::rt::TryMake<Count, __Token> for usize {}
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl typekin::rt::Make<Count, __Token> for usize {}
        trait __MathRhs<__W> {}
        impl __MathRhs<Count> for Count {}
        impl typekin::rt::MathSlots<Count, __Token> for Count {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl __MathRhs<Count> for u32 {}
        impl<__T> typekin::rt::MathSlots<__T, __Token> for Count
        where
            __T: typekin::rt::Math<Count, __Token>,
        {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        trait __BitRhs<__W> {}
        impl __BitRhs<Count> for Count {}
        impl typekin::rt::BitSlots<Count, __Token> for Count {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl __BitRhs<Count> for u32 {}
        impl<__T> typekin::rt::BitSlots<__T, __Token> for Count
        where
            __T: typekin::rt::Bit<Count, __Token>,
        {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> Count
            where
                __T: typekin::rt::Make<Count, __Token>,
            {
                return <__T as typekin::rt::Make<Count, __Token>>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Count, u32>
            where
                __T: typekin::rt::TryMake<Count, __Token>,
            {
                return <__T as typekin::rt::TryMake<Count, __Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u32) -> Count {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u32 {
                return self.0;
            }
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(u32::MIN);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(u32::MAX);
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return Self(it);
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
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Count {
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
                    Some(it) => Ok(it),
                    None => Err(()),
                };
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl From<Count> for usize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as usize;
            }
        }
        #[cfg(any(target_pointer_width = "32", target_pointer_width = "64"))]
        impl typekin::rt::IntoUsize for Count {}
        #[cfg(target_pointer_width = "64")]
        impl From<Count> for isize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as isize;
            }
        }
        #[cfg(target_pointer_width = "64")]
        impl typekin::rt::IntoIsize for Count {}
        impl From<Count> for u32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as u32;
            }
        }
        impl typekin::rt::IntoU32 for Count {}
        impl From<Count> for u64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as u64;
            }
        }
        impl typekin::rt::IntoU64 for Count {}
        impl From<Count> for u128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as u128;
            }
        }
        impl typekin::rt::IntoU128 for Count {}
        impl From<Count> for i64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as i64;
            }
        }
        impl typekin::rt::IntoI64 for Count {}
        impl From<Count> for i128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as i128;
            }
        }
        impl typekin::rt::IntoI128 for Count {}
        impl From<Count> for f64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Count) -> Self {
                let it = <Count>::raw(value);
                return it as f64;
            }
        }
        impl typekin::rt::IntoF64 for Count {}
        #[cfg(target_pointer_width = "16")]
        impl TryFrom<Count> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_usize(
                    value,
                );
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl TryFrom<Count> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_isize(
                    value,
                );
            }
        }
        impl TryFrom<Count> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_u8(value);
            }
        }
        impl TryFrom<Count> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_u16(
                    value,
                );
            }
        }
        impl TryFrom<Count> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_i8(value);
            }
        }
        impl TryFrom<Count> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_i16(
                    value,
                );
            }
        }
        impl TryFrom<Count> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_i32(
                    value,
                );
            }
        }
        impl TryFrom<Count> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Count) -> Result<Self, Self::Error> {
                return <Count as typekin::rt::TryIntoPrim>::try_into_f32(
                    value,
                );
            }
        }
        impl core::fmt::Debug for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Count").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Count {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for Count {}
        impl Ord for Count {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Add<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::AddRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::AddRhs<__T, __Token>>::add(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::AddAssign<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::AddRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::AddRhs<__T, __Token>>::add(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Sub<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::SubRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::SubRhs<__T, __Token>>::sub(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::SubAssign<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::SubRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::SubRhs<__T, __Token>>::sub(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Mul<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::MulRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::MulRhs<__T, __Token>>::mul(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::MulAssign<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::MulRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::MulRhs<__T, __Token>>::mul(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Div<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::DivRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::DivRhs<__T, __Token>>::div(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::DivAssign<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::DivRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::DivRhs<__T, __Token>>::div(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Rem<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::RemRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::RemRhs<__T, __Token>>::rem(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::RemAssign<__T> for Count
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::RemRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::RemRhs<__T, __Token>>::rem(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitAnd<__T> for Count
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitAndRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitAndRhs<__T, __Token>>::bitand(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitAndAssign<__T> for Count
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitAndRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitAndRhs<__T, __Token>>::bitand(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitOr<__T> for Count
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitOrRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitOrRhs<__T, __Token>>::bitor(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitOrAssign<__T> for Count
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitOrRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitOrRhs<__T, __Token>>::bitor(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitXor<__T> for Count
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitXorRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitXorRhs<__T, __Token>>::bitxor(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitXorAssign<__T> for Count
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitXorRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitXorRhs<__T, __Token>>::bitxor(
                    *self,
                    rhs,
                );
            }
        }
        impl core::ops::Shl<u32> for Count {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <Self as typekin::rt::Shift<__Token>>::shl(*self, rhs);
            }
        }
        impl core::ops::Shr<u32> for Count {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <Self as typekin::rt::Shift<__Token>>::shr(*self, rhs);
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
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Count {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u32> for Count
        where
            u32: typekin::rt::Seal<Count, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Count
        where
            u32: typekin::rt::Seal<Count, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    < <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    <= <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    > <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self)
                    >= <u32 as typekin::rt::Seal<Count, __Token>>::conversion(
                        *rhs,
                    );
            }
        }
        impl PartialOrd for Count {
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
        impl typekin::rt::Typekin for Count {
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
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl typekin::rt::Construct for Count {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return Self::_or_panic(it);
            }
        }
        impl typekin::rt::TryMap for Count {}
        impl typekin::rt::Map for Count {}
        impl typekin::rt::CoreBits for Count {}
        impl typekin::rt::UnsignedCoreBits for Count {}
        impl typekin::rt::CoreBytes for Count {}
        impl typekin::rt::CoreMath for Count {}
        impl typekin::rt::UnsignedCoreMath for Count {}
        impl typekin::rt::UnsignedCoreMathNonConst for Count {}
        impl typekin::rt::TryIntoPrim for Count {}
        impl typekin::rt::Aspects for Count {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Unary<__Token> for Count {}
        impl typekin::rt::Shift<__Token> for Count {}
        impl typekin::rt::CheckedAdd<__Token> for Count {}
        impl typekin::rt::CheckedSub<__Token> for Count {}
        impl typekin::rt::CheckedMul<__Token> for Count {}
        impl typekin::rt::CheckedDiv<__Token> for Count {}
        impl typekin::rt::CheckedRem<__Token> for Count {}
        impl typekin::rt::CheckedShl<__Token> for Count {}
        impl typekin::rt::CheckedShr<__Token> for Count {}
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
        const fn __typekin_store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 10) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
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
                    ::core::result::Result::Ok(__value @ _) => {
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
                    ::core::result::Result::Ok(__value @ _) => {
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
            pub fn of<__T>(it: __T) -> Retries
            where
                __T: typekin::rt::Make<Retries, __Token>,
            {
                return <__T as typekin::rt::Make<Retries, __Token>>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Retries, u8>
            where
                __T: typekin::rt::TryMake<Retries, __Token>,
            {
                return<__T as typekin::rt::TryMake<Retries, __Token> > ::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=10";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __RetriesStorage::__typekin_store(1) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __RetriesStorage::__typekin_store(10) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            #[doc = " The value clamped into the domain `1..=10`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self(match __RetriesStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..=10`; `None` only for NaN, and the infinities clamp to the ends."]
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
                else if raw > 10 {
                    10
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self(
                    match __RetriesStorage::__typekin_store(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "Retries: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 10);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = __RetriesStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = __RetriesStorage::__typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Retries: value not in 1..=10")
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::__is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match __RetriesStorage::__typekin_store(raw) {
                    Some(value) => value,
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
                let mut table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let value: u8 = __index as u8;
                    table[__index] = Self::__is_valid(value);
                    __index += 1;
                }
                Some(table)
            };
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetriesStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
        }
        impl core::str::FromStr for Retries {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(it) => Ok(it),
                    None => Err(()),
                };
            }
        }
        impl From<Retries> for usize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as usize;
            }
        }
        impl typekin::rt::IntoUsize for Retries {}
        impl From<Retries> for isize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as isize;
            }
        }
        impl typekin::rt::IntoIsize for Retries {}
        impl From<Retries> for u8 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as u8;
            }
        }
        impl typekin::rt::IntoU8 for Retries {}
        impl From<Retries> for u16 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as u16;
            }
        }
        impl typekin::rt::IntoU16 for Retries {}
        impl From<Retries> for u32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as u32;
            }
        }
        impl typekin::rt::IntoU32 for Retries {}
        impl From<Retries> for u64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as u64;
            }
        }
        impl typekin::rt::IntoU64 for Retries {}
        impl From<Retries> for u128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as u128;
            }
        }
        impl typekin::rt::IntoU128 for Retries {}
        impl From<Retries> for i8 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as i8;
            }
        }
        impl typekin::rt::IntoI8 for Retries {}
        impl From<Retries> for i16 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as i16;
            }
        }
        impl typekin::rt::IntoI16 for Retries {}
        impl From<Retries> for i32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as i32;
            }
        }
        impl typekin::rt::IntoI32 for Retries {}
        impl From<Retries> for i64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as i64;
            }
        }
        impl typekin::rt::IntoI64 for Retries {}
        impl From<Retries> for i128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as i128;
            }
        }
        impl typekin::rt::IntoI128 for Retries {}
        impl From<Retries> for f32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as f32;
            }
        }
        impl typekin::rt::IntoF32 for Retries {}
        impl From<Retries> for f64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Retries) -> Self {
                let it = <Retries>::raw(value);
                return it as f64;
            }
        }
        impl typekin::rt::IntoF64 for Retries {}
        impl core::fmt::Debug for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("Retries")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for Retries {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl Eq for Retries {}
        impl Ord for Retries {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl core::fmt::Binary for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Retries {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for Retries
        where
            u8: typekin::rt::Seal<Retries, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Retries
        where
            u8: typekin::rt::Seal<Retries, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    < <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    <= <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    > <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)
                    >= <u8 as typekin::rt::Seal<Retries, __Token>>::conversion(
                        *rhs,
                    );
            }
        }
        impl PartialOrd for Retries {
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
        impl typekin::rt::Typekin for Retries {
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
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = __RetriesStorage::__typekin_store(it) {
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
        impl typekin::rt::Bounded for Retries {
            const DOMAIN: &'static str = "1..=10";
            const MIN: Self =
                Self(match __RetriesStorage::__typekin_store(1) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            const MAX: Self =
                Self(match __RetriesStorage::__typekin_store(10) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
        }
        impl typekin::rt::TryMap for Retries {}
        impl typekin::rt::Map for Retries {}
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
        const fn __typekin_store(raw: u8) -> Option<Self> {
            if (1 <= raw) & (raw <= 3) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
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
                    ::core::result::Result::Ok(__value @ _) => {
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
                    ::core::result::Result::Ok(__value @ _) => {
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
            pub fn of<__T>(it: __T) -> Ticket
            where
                __T: typekin::rt::Make<Ticket, __Token>,
            {
                return <__T as typekin::rt::Make<Ticket, __Token>>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Ticket, u8>
            where
                __T: typekin::rt::TryMake<Ticket, __Token>,
            {
                return<__T as typekin::rt::TryMake<Ticket, __Token> > ::try_make(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=3";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __TicketStorage::__typekin_store(1) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __TicketStorage::__typekin_store(3) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            #[doc = " The lowest valid value."]
            pub const FIRST: Self =
                Self(match __TicketStorage::__typekin_store(1) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            #[doc = " The value clamped into the domain `1..=3`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: u8) -> Self {
                let raw = if raw < 1 {
                    1
                }
                else if raw > 3 {
                    3
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Self(match __TicketStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            }
            #[doc = " The value rounded half away from zero, then clamped into the domain `1..=3`; `None` only for NaN, and the infinities clamp to the ends."]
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
                else if raw > 3 {
                    3
                }
                else {
                    raw
                };
                debug_assert!(Self::__is_valid(raw), "typekin clamp violated",);
                return Some(Self(
                    match __TicketStorage::__typekin_store(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "Ticket: value outside the stored range"
                            )
                        }
                    },
                ));
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u8) -> bool {
                return (value >= 1) & (value <= 3);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = __TicketStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _or_panic(it: u8) -> Self {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = __TicketStorage::__typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("Ticket: value not in 1..=3")
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::__is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match __TicketStorage::__typekin_store(raw) {
                    Some(value) => value,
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
                let mut table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let value: u8 = __index as u8;
                    table[__index] = Self::__is_valid(value);
                    __index += 1;
                }
                Some(table)
            };
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 3) {
                    if let Some(value) = __TicketStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
        }
        impl core::str::FromStr for Ticket {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(__source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(__source) {
                    Some(it) => Ok(it),
                    None => Err(()),
                };
            }
        }
        impl From<Ticket> for usize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as usize;
            }
        }
        impl typekin::rt::IntoUsize for Ticket {}
        impl From<Ticket> for isize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as isize;
            }
        }
        impl typekin::rt::IntoIsize for Ticket {}
        impl From<Ticket> for u8 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as u8;
            }
        }
        impl typekin::rt::IntoU8 for Ticket {}
        impl From<Ticket> for u16 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as u16;
            }
        }
        impl typekin::rt::IntoU16 for Ticket {}
        impl From<Ticket> for u32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as u32;
            }
        }
        impl typekin::rt::IntoU32 for Ticket {}
        impl From<Ticket> for u64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as u64;
            }
        }
        impl typekin::rt::IntoU64 for Ticket {}
        impl From<Ticket> for u128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as u128;
            }
        }
        impl typekin::rt::IntoU128 for Ticket {}
        impl From<Ticket> for i8 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as i8;
            }
        }
        impl typekin::rt::IntoI8 for Ticket {}
        impl From<Ticket> for i16 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as i16;
            }
        }
        impl typekin::rt::IntoI16 for Ticket {}
        impl From<Ticket> for i32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as i32;
            }
        }
        impl typekin::rt::IntoI32 for Ticket {}
        impl From<Ticket> for i64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as i64;
            }
        }
        impl typekin::rt::IntoI64 for Ticket {}
        impl From<Ticket> for i128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as i128;
            }
        }
        impl typekin::rt::IntoI128 for Ticket {}
        impl From<Ticket> for f32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as f32;
            }
        }
        impl typekin::rt::IntoF32 for Ticket {}
        impl From<Ticket> for f64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Ticket) -> Self {
                let it = <Ticket>::raw(value);
                return it as f64;
            }
        }
        impl typekin::rt::IntoF64 for Ticket {}
        impl core::fmt::Debug for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Ticket").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for Ticket {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&(self.0 as u8), state);
            }
        }
        impl Eq for Ticket {}
        impl Ord for Ticket {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        impl core::fmt::Binary for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for Ticket {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialOrd for Ticket {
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
        impl typekin::rt::Typekin for Ticket {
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
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = __TicketStorage::__typekin_store(it) {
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
        impl typekin::rt::Bounded for Ticket {
            const DOMAIN: &'static str = "1..=3";
            const MIN: Self = Self(match __TicketStorage::__typekin_store(1) {
                Some(value) => value,
                None => {
                    core::panic!("Ticket: value outside the stored range")
                }
            });
            const MAX: Self = Self(match __TicketStorage::__typekin_store(3) {
                Some(value) => value,
                None => {
                    core::panic!("Ticket: value outside the stored range")
                }
            });
        }
        impl typekin::rt::TryMap for Ticket {}
        impl typekin::rt::Map for Ticket {}
        impl typekin::rt::TryIntoPrim for Ticket {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn try_into_i8(self) -> Result<i8, ()> {
                return Ok(Self::raw(self) as i8);
            }
        }
        impl typekin::rt::Counter for Ticket {}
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

    #[doc = " Builds a [`Share`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `share!(value)` uses a `const` item, checked by `cargo check`; `share!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! share {
        (const $value: expr) => {
            const {
                match Share::try_make($value) {
                    ::core::result::Result::Ok(__value @ _) => {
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
                    ::core::result::Result::Ok(__value @ _) => {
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
        trait __MathRhs<__W> {}
        impl __MathRhs<Share> for Share {}
        impl typekin::rt::MathSlots<Share, __Token> for Share {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl __MathRhs<Share> for f64 {}
        impl<__T> typekin::rt::MathSlots<__T, __Token> for Share
        where
            __T: typekin::rt::Math<Share, __Token>,
        {
            type Add = typekin::rt::DefaultBody;
            type Sub = typekin::rt::DefaultBody;
            type Mul = typekin::rt::DefaultBody;
            type Div = typekin::rt::DefaultBody;
            type Rem = typekin::rt::DefaultBody;
        }
        impl Share {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> Share
            where
                __T: typekin::rt::Make<Share, __Token>,
            {
                return <__T as typekin::rt::Make<Share, __Token>>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<Share, f64>
            where
                __T: typekin::rt::TryMake<Share, __Token>,
            {
                return <__T as typekin::rt::TryMake<Share, __Token>>::try_make(
                    it,
                );
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> f64 {
                return self.0;
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "0.0..=1.0";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(0.0);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(1.0);
            #[doc = " The value clamped into the domain `0.0..=1.0`: the value itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation for a number: the domain is one interval (decided by typekin at expansion)."]
            #[doc = ""]
            #[doc = " # Panics"]
            #[doc = ""]
            #[doc = " On NaN, which has no nearest valid value, as `of` does."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn make_clamped(raw: f64) -> Self {
                let raw = if raw < 0.0 {
                    0.0
                }
                else if raw > 1.0 {
                    1.0
                }
                else {
                    raw
                };
                if raw.is_nan() {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                if cfg!(debug_assertions) && !Self::__is_valid(raw) {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                return Self(raw);
            }
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: f64) -> bool {
                return value >= 0.0 && value <= 1.0;
            }
            #[inline(always)]
            pub const fn try_make(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: f64) -> Self {
                return if it >= 0.0 && it <= 1.0 {
                    Self(it)
                }
                else {
                    core::panic!("Share: value not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _result_or_panic(value: f64) -> Self {
                return if value >= 0.0 && value <= 1.0 {
                    Self(value)
                }
                else {
                    core::panic!("Share: operation result not in 0.0..=1.0")
                };
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: f64) -> Option<Self> {
                return if value >= 0.0 && value <= 1.0 {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
        }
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
                    Some(it) => Ok(it),
                    None => Err(()),
                };
            }
        }
        impl From<Share> for f64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: Share) -> Self {
                let it = <Share>::raw(value);
                return it as f64;
            }
        }
        impl typekin::rt::IntoF64 for Share {}
        impl TryFrom<Share> for usize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_usize(
                    value,
                );
            }
        }
        impl TryFrom<Share> for isize {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_isize(
                    value,
                );
            }
        }
        impl TryFrom<Share> for u8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_u8(value);
            }
        }
        impl TryFrom<Share> for u16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_u16(
                    value,
                );
            }
        }
        impl TryFrom<Share> for u32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_u32(
                    value,
                );
            }
        }
        impl TryFrom<Share> for u64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_u64(
                    value,
                );
            }
        }
        impl TryFrom<Share> for u128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_u128(
                    value,
                );
            }
        }
        impl TryFrom<Share> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_i8(value);
            }
        }
        impl TryFrom<Share> for i16 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_i16(
                    value,
                );
            }
        }
        impl TryFrom<Share> for i32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_i32(
                    value,
                );
            }
        }
        impl TryFrom<Share> for i64 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_i64(
                    value,
                );
            }
        }
        impl TryFrom<Share> for i128 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_i128(
                    value,
                );
            }
        }
        impl TryFrom<Share> for f32 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: Share) -> Result<Self, Self::Error> {
                return <Share as typekin::rt::TryIntoPrim>::try_into_f32(
                    value,
                );
            }
        }
        impl core::fmt::Debug for Share {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Share").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Share {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(
                    &(self.0 + 0.0).to_bits(),
                    state,
                );
            }
        }
        impl Eq for Share {}
        impl Ord for Share {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                let lhs = Self::raw(*self);
                let rhs = Self::raw(*that);
                return if lhs < rhs {
                    core::cmp::Ordering::Less
                }
                else if lhs > rhs {
                    core::cmp::Ordering::Greater
                }
                else {
                    core::cmp::Ordering::Equal
                };
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Add<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::AddRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::AddRhs<__T, __Token>>::add(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::AddAssign<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::AddRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::AddRhs<__T, __Token>>::add(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Sub<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::SubRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::SubRhs<__T, __Token>>::sub(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::SubAssign<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::SubRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::SubRhs<__T, __Token>>::sub(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Mul<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::MulRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::MulRhs<__T, __Token>>::mul(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::MulAssign<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::MulRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::MulRhs<__T, __Token>>::mul(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Div<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::DivRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::DivRhs<__T, __Token>>::div(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::DivAssign<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::DivRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::DivRhs<__T, __Token>>::div(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::Rem<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::RemRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::RemRhs<__T, __Token>>::rem(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::RemAssign<__T> for Share
        where
            __T: __MathRhs<Self>,
            Self: typekin::rt::RemRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::RemRhs<__T, __Token>>::rem(
                    *self,
                    rhs,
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
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<f64> for Share
        where
            f64: typekin::rt::Seal<Share, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    < <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    <= <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    > <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *rhs,
                    );
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self)
                    >= <f64 as typekin::rt::Seal<Share, __Token>>::conversion(
                        *rhs,
                    );
            }
        }
        impl PartialOrd for Share {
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
        impl core::fmt::LowerExp for Share {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerExp::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperExp for Share {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperExp::fmt(&raw, f);
            }
        }
        impl core::iter::Sum for Share {
            #[inline(always)]
            fn sum<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Share> for Share {
            #[inline(always)]
            fn sum<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded + it)
                        }
                        None => 0.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl core::iter::Product for Share {
            #[inline(always)]
            fn product<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Share> for Share {
            #[inline(always)]
            fn product<__I>(iter: __I) -> Self
            where
                __I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = {
                    let mut items = iter.map(|it| Self::raw(*it));
                    match items.next() {
                        Some(first) => {
                            items.fold(first, |folded, it| folded * it)
                        }
                        None => 1.0,
                    }
                };
                return Self::_result_or_panic(raw);
            }
        }
        impl typekin::rt::Typekin for Share {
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
            #[inline(always)]
            fn try_construct(it: f64) -> Result<Self, f64> {
                return if it >= 0.0 && it <= 1.0 {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> f64 {
                return self.0;
            }
        }
        impl typekin::rt::Bounded for Share {
            const DOMAIN: &'static str = "0.0..=1.0";
            const MIN: Self = Self(0.0);
            const MAX: Self = Self(1.0);
        }
        impl typekin::rt::TryMap for Share {}
        impl typekin::rt::Map for Share {}
        impl typekin::rt::CoreFloat for Share {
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
                let it = Self::raw(self).abs();
                return Self(it);
            }
            #[inline(always)]
            fn checked_abs(self) -> Option<Self> {
                return match Some(Self::raw(self).abs()) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl typekin::rt::CoreFloatNonConst for Share {}
        impl typekin::rt::FloatMath for Share {}
        impl typekin::rt::FloatMathNonConst for Share {}
        impl typekin::rt::FloatMathStd for Share {}
        impl typekin::rt::TryIntoPrim for Share {}
        impl typekin::rt::Aspects for Share {
            type Arith = typekin::rt::Float;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Unary<__Token> for Share {}
        impl typekin::rt::CheckedAdd<__Token> for Share {}
        impl typekin::rt::CheckedSub<__Token> for Share {}
        impl typekin::rt::CheckedMul<__Token> for Share {}
        impl typekin::rt::CheckedDiv<__Token> for Share {}
        impl typekin::rt::CheckedRem<__Token> for Share {}
        impl typekin::rt::CheckedNeg<__Token> for Share {}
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
                        ::core::option::Option::Some(__proof @ _) => __proof,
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
                    ::core::option::Option::Some(__proof @ _) => __proof,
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
                        ::core::option::Option::Some(__proof @ _) => __proof,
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
            #[doc = r" The text, whose bytes before the base pass the character"]
            #[doc = r" constraints, checked as `try_make` checks: the length, then"]
            #[doc = r" the characters from the base on."]
            #[inline]
            fn __typekin_check_from(
                value: &str,
                base: usize,
            ) -> Result<(), ()> {
                return if 1u64 <= value.len() as u64
                    && value.len() as u64 <= 8u64
                {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            fn __typekin_check(value: &str) -> Result<(), ()> {
                return Self::__typekin_check_from(value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                1u64 <= value.len() as u64 && value.len() as u64 <= 8u64
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Result<Self, ()>
            where
                __F: FnOnce(&mut String),
            {
                let mut value = self.0;
                function(&mut value);
                return Self::try_make(value);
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
            #[doc = r" The literal macro's check: the text's proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                value: &'static str
            ) -> Option<__TagLiteral> {
                return if 1u64 <= value.len() as u64
                    && value.len() as u64 <= 8u64
                {
                    Some(__TagLiteral(value))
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
            pub fn __typekin_literal_proven(proof: __TagLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(proof.0));
            }
        }
        impl typekin::rt::Typekin for Tag {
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
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, ()> {
                let value = it;
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl typekin::rt::Text for Tag {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl typekin::rt::TextString for Tag {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl typekin::rt::TextEdit for Tag {
            #[inline(always)]
            fn try_construct_appended(
                value: String,
                appended_from: usize,
            ) -> Result<Self, Self::Error> {
                return match Self::__typekin_check_from(
                    value.as_str(),
                    appended_from,
                ) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::ops::Add<&str> for Tag {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match {
                    let mut value = self.0;
                    let base = value.len();
                    value.push_str(text);
                    match Self::__typekin_check_from(value.as_str(), base) {
                        Ok(()) => Ok(Self(value)),
                        Err(error) => Err(error),
                    }
                } {
                    Ok(value) => value,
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
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Tag")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Tag {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), state);
            }
        }
        impl PartialEq for Tag {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl PartialEq<str> for Tag {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for Tag {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
            }
        }
        impl Eq for Tag {}
        impl PartialOrd for Tag {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for Tag {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<Tag> for String {
            #[inline(always)]
            fn from(value: Tag) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for Tag {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for Tag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for Tag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for Tag {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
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
const _: fn(Tag) -> String = Tag::into_inner;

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
        trait __BitRhs<__W> {}
        impl __BitRhs<PermValue> for PermValue {}
        impl typekin::rt::BitSlots<PermValue, __Token> for PermValue {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl __BitRhs<PermValue> for Perm {}
        impl __BitRhs<PermValue> for u8 {}
        impl<__T> typekin::rt::BitSlots<__T, __Token> for PermValue
        where
            __T: typekin::rt::Bit<PermValue, __Token>,
        {
            type BitAnd = typekin::rt::DefaultBody;
            type BitOr = typekin::rt::DefaultBody;
            type BitXor = typekin::rt::DefaultBody;
        }
        impl PermValue {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<__T>(it: __T) -> PermValue
            where
                __T: typekin::rt::Make<PermValue, __Token>,
            {
                return <__T as typekin::rt::Make<PermValue, __Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<__T>(it: __T) -> Result<PermValue, u8>
            where
                __T: typekin::rt::TryMake<PermValue, __Token>,
            {
                return<__T as typekin::rt::TryMake<PermValue, __Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u8) -> PermValue {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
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
            pub const fn try_into_i8(self) -> Result<i8, ()> {
                let r = Self::raw(self);
                let t = r as i8;
                let s = t as u8;
                return if s == r && t >= 0 { Ok(t) } else { Err(()) };
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u8) -> Self {
                return Self(it);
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
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u8) -> Option<Self> {
                return Some(Self(value));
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
        impl From<PermValue> for usize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as usize;
            }
        }
        impl typekin::rt::IntoUsize for PermValue {}
        impl From<PermValue> for isize {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as isize;
            }
        }
        impl typekin::rt::IntoIsize for PermValue {}
        impl From<PermValue> for u8 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as u8;
            }
        }
        impl typekin::rt::IntoU8 for PermValue {}
        impl From<PermValue> for u16 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as u16;
            }
        }
        impl typekin::rt::IntoU16 for PermValue {}
        impl From<PermValue> for u32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as u32;
            }
        }
        impl typekin::rt::IntoU32 for PermValue {}
        impl From<PermValue> for u64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as u64;
            }
        }
        impl typekin::rt::IntoU64 for PermValue {}
        impl From<PermValue> for u128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as u128;
            }
        }
        impl typekin::rt::IntoU128 for PermValue {}
        impl From<PermValue> for i16 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as i16;
            }
        }
        impl typekin::rt::IntoI16 for PermValue {}
        impl From<PermValue> for i32 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as i32;
            }
        }
        impl typekin::rt::IntoI32 for PermValue {}
        impl From<PermValue> for i64 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as i64;
            }
        }
        impl typekin::rt::IntoI64 for PermValue {}
        impl From<PermValue> for i128 {
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            fn from(value: PermValue) -> Self {
                let it = <PermValue>::raw(value);
                return it as i128;
            }
        }
        impl typekin::rt::IntoI128 for PermValue {}
        impl TryFrom<PermValue> for i8 {
            type Error = ();
            #[inline(always)]
            fn try_from(value: PermValue) -> Result<Self, Self::Error> {
                return <PermValue>::try_into_i8(value);
            }
        }
        impl core::fmt::Debug for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("PermValue").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PermValue {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for PermValue {}
        impl Ord for PermValue {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.partial_cmp(that).unwrap();
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitAnd<__T> for PermValue
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitAndRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitand(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitAndRhs<__T, __Token>>::bitand(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitAndAssign<__T> for PermValue
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitAndRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitAndRhs<__T, __Token>>::bitand(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitOr<__T> for PermValue
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitOrRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitor(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitOrRhs<__T, __Token>>::bitor(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitOrAssign<__T> for PermValue
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitOrRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitOrRhs<__T, __Token>>::bitor(
                    *self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitXor<__T> for PermValue
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitXorRhs<__T, __Token, Output = Self>,
        {
            type Output = Self;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: __T,
            ) -> Self::Output {
                return <Self as typekin::rt::BitXorRhs<__T, __Token>>::bitxor(
                    self,
                    rhs,
                );
            }
        }
        #[allow(private_bounds)]
        impl<__T> core::ops::BitXorAssign<__T> for PermValue
        where
            __T: __BitRhs<Self>,
            Self: typekin::rt::BitXorRhs<__T, __Token, Output = Self>,
        {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: __T,
            ) {
                *self = <Self as typekin::rt::BitXorRhs<__T, __Token>>::bitxor(
                    *self,
                    rhs,
                );
            }
        }
        impl core::ops::Shl<u32> for PermValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shl(self, rhs);
            }
        }
        impl core::ops::ShlAssign<u32> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <Self as typekin::rt::Shift<__Token>>::shl(*self, rhs);
            }
        }
        impl core::ops::Shr<u32> for PermValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <Self as typekin::rt::Shift<__Token>>::shr(self, rhs);
            }
        }
        impl core::ops::ShrAssign<u32> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <Self as typekin::rt::Shift<__Token>>::shr(*self, rhs);
            }
        }
        impl core::fmt::Binary for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Binary::fmt(&raw, f);
            }
        }
        impl core::fmt::Octal for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Octal::fmt(&raw, f);
            }
        }
        impl core::fmt::LowerHex for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::LowerHex::fmt(&raw, f);
            }
        }
        impl core::fmt::UpperHex for PermValue {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::UpperHex::fmt(&raw, f);
            }
        }
        impl PartialEq<u8> for PermValue
        where
            u8: typekin::rt::Seal<PermValue, __Token> + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::rt::Seal<PermValue, __Token>>::conversion(
                        *rhs,
                    );
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for PermValue
        where
            u8: typekin::rt::Seal<PermValue, __Token> + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs =
                    <u8 as typekin::rt::Seal<PermValue, __Token>>::conversion(
                        *rhs,
                    );
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)< < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)<= < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)> < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self)>= < u8 as typekin::rt::Seal<PermValue, __Token> > ::conversion(*rhs);
            }
        }
        impl PartialOrd for PermValue {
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
        impl typekin::rt::Typekin for PermValue {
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
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl typekin::rt::Construct for PermValue {
            #[inline(always)]
            fn construct(it: u8) -> Self {
                return Self::_or_panic(it);
            }
        }
        impl typekin::rt::TryMap for PermValue {}
        impl typekin::rt::Map for PermValue {}
        impl typekin::rt::CoreBits for PermValue {}
        impl typekin::rt::UnsignedCoreBits for PermValue {}
        impl typekin::rt::Aspects for PermValue {
            type Arith = typekin::rt::Primitive;
            type Level = typekin::rt::Panics;
            type Produce = typekin::rt::Validated;
        }
        impl typekin::rt::Shift<__Token> for PermValue {}
        impl typekin::rt::CheckedShl<__Token> for PermValue {}
        impl typekin::rt::CheckedShr<__Token> for PermValue {}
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
            fn from(flag: Perm) -> Self {
                return flag.into_value();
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
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.name(), f);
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
                rhs: __T,
            ) -> Self::Output {
                let rhs =  <__T as typekin::rt::Seal<PermValue, __FlagToken> > ::conversion(rhs);
                return PermValue::from_bits_retain(self.raw() & rhs);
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
                rhs: __T,
            ) -> Self::Output {
                let rhs =  <__T as typekin::rt::Seal<PermValue, __FlagToken> > ::conversion(rhs);
                return PermValue::from_bits_retain(self.raw() | rhs);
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
                rhs: __T,
            ) -> Self::Output {
                let rhs =  <__T as typekin::rt::Seal<PermValue, __FlagToken> > ::conversion(rhs);
                return PermValue::from_bits_retain(self.raw() ^ rhs);
            }
        }
        impl core::ops::Shl<u32> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() << rhs;
            }
        }
        impl core::ops::Shr<u32> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: u32,
            ) -> Self::Output {
                return self.into_value() >> rhs;
            }
        }
        impl PartialEq<PermValue> for Perm {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialEq<Perm> for PermValue {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Perm,
            ) -> bool {
                return self.raw() == rhs.raw();
            }
        }
        impl PartialOrd<PermValue> for Perm {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PermValue,
            ) -> Option<core::cmp::Ordering> {
                return self.raw().partial_cmp(&rhs.raw());
            }
        }
        impl core::ops::Not for Perm {
            type Output = PermValue;
            #[inline(always)]
            fn not(self) -> Self::Output {
                return self.into_value().complemented();
            }
        }
        impl typekin::rt::FlagEnum for Perm {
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
            fn from_name(name: &str) -> Option<Self> {
                return match name {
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
        impl typekin::rt::FlagEnumNonConst for Perm {}
        impl typekin::rt::FlagSet for PermValue {
            type Flag = Perm;
            const ALL: u8 = KNOWN;
        }
        impl typekin::rt::FlagSetNonConst for PermValue {}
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
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return typekin::rt::flags::format::<Perm>(
                    self.bits(),
                    formatter,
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
                let bits = match typekin::rt::flags::parse::<Perm>(__source) {
                    Ok(bits) => bits,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Self(bits));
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
            #[must_use]
            #[inline(always)]
            const fn __is_valid(value: u8) -> bool {
                return __typekin_packed_valid(value);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return if __typekin_packed_valid(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                return if __typekin_packed_valid(it) {
                    Self(it)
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 1u128)]));
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut __index = 0;
                while __index < 256 {
                    let value: u8 = __index as u8;
                    table[__index] = Self::__is_valid(value);
                    __index += 1;
                }
                Some(table)
            };
            #[doc = r" The raw value as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u8) -> Option<Self> {
                return if __typekin_packed_valid(value) {
                    Some(Self(value))
                }
                else {
                    None
                };
            }
        }
        impl core::hash::Hash for Frame {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for Frame {}
        impl typekin::rt::Typekin for Frame {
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
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return if __typekin_packed_valid(it) {
                    Ok(Self(it))
                }
                else {
                    Err(it)
                };
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        #[must_use]
        #[inline(always)]
        const fn __typekin_packed_valid(raw: u8) -> bool {
            if raw & 0xfe != 0 {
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
            pub const fn make(values: FrameValues) -> Self {
                let raw: u8 = (values.on as u8) << 0;
                debug_assert!(
                    __typekin_packed_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(raw);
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
                let raw: u8 = self.0;
                return raw >> 0 & 1 != 0;
            }
            #[must_use]
            #[inline(always)]
            pub(crate) const fn with_on(
                self,
                on: bool,
            ) -> Self {
                let raw: u8 = self.0 & 0xfe | (on as u8) << 0;
                debug_assert!(
                    __typekin_packed_valid(raw),
                    "typekin packed record invariant violated",
                );
                return Self(raw);
            }
        }
        impl core::fmt::Debug for Frame {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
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
    assert_eq!(count.into_u64(), u64::from(count));
    assert_eq!(count.checked_add(2u32).map(Count::raw), Some(5));
    assert_eq!(count.try_into_u8(), Ok(3));
    assert_eq!(ticket.next().raw(), 2);
    assert_eq!(ticket.next().next().checked_next(), None);

    let share = Share::try_make(0.25).unwrap();
    assert_eq!(share.sqrt().raw(), 0.5);

    let tag = Tag::try_from_str("rt").unwrap().try_push('!').unwrap();
    assert_eq!((tag.as_str(), tag.len()), ("rt!", 3));
    assert!(tag.try_push_str(" too long").is_err());

    let perms = Perm::Read | Perm::Exec;
    assert_eq!(perms.to_string(), "Read | Exec");
    assert_eq!(names(perms.complemented()), ["Write"]);

    let frame = Frame::try_construct(1).unwrap();
    assert!(frame.on());
    assert!(Frame::try_construct(2).is_err());

    println!("port {}, count {}", http.raw(), count.raw());
}
