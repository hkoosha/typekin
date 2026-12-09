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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_3b9cf883dc2108c3();
                        value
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
            const VALUE: Port = match Port::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_3b9cf883dc2108c3();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Port: literal not in 1..=1023: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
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
        trait Seal {
            fn conv_port(self) -> u16;
        }
        trait Make: Seal {
            fn make(self) -> Port;

            fn try_make(self) -> Result<Port, u16>;
        }
        impl Seal for Port {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for Port {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Port {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            #[track_caller]
            fn try_make(self) -> Result<Port, u16> {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Port
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Port, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=1023";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self({
                let value = 1023;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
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
            #[inline(always)]
            #[track_caller]
            pub(self) fn _try_make(it: u16) -> Result<Self, u16> {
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
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u16) -> Self {
                debug_assert!(
                    ((raw >= (1)) & (raw <= (1023))),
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u16) -> Option<Self> {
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u16) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Port {}
        impl core::fmt::Debug for Port {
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
        impl Typekin for Port {
            type Raw = u16;
            type Error = u16;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Port: value not in 1..=1023",
                result: "Port: operation result not in 1..=1023",
                map: "Port: map result not in 1..=1023",
                overflow: "Port: arithmetic overflow",
                text_index: "Port: index outside the text or inside a character",
                syntax: "Port: text not a u16",
                hex_digit: "Port: character not a hex digit",
            };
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
        impl Bounded for Port {
            const DOMAIN: &'static str = "1..=1023";
            const MIN: Self = Self({
                let value = 1;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
            const MAX: Self = Self({
                let value = 1023;
                if cfg!(debug_assertions) && value == 0 {
                    core::panic!("Port: zero cannot be stored")
                }
                unsafe { core::num::NonZeroU16::new_unchecked(value) }
            });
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
        trait Seal {
            fn conv_count(self) -> u32;
        }
        trait Make: Seal {
            fn make(self) -> Count;

            fn try_make(self) -> Result<Count, u32>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for Count {
            #[inline(always)]
            fn conv_count(self) -> u32 {
                return Self::raw(self);
            }
        }
        impl Make for Count {
            #[inline(always)]
            fn make(self) -> Count {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Count, u32> {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_try_make(raw);
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_count(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u16 {
            #[inline(always)]
            fn make(self) -> Count {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Count, u32> {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_try_make(raw);
            }
        }
        impl Seal for u32 {
            #[inline(always)]
            fn conv_count(self) -> u32 {
                return self as u32;
            }
        }
        impl Bit for u32 {}
        impl Make for u32 {
            #[inline(always)]
            fn make(self) -> Count {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Count, u32> {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_try_make(raw);
            }
        }
        impl Math for u32 {}
        impl Rel for u32 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_count(self) -> u32 {
                return self as u32;
            }
        }
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> Count {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Count, u32> {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_try_make(raw);
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Seal for usize {
            #[inline(always)]
            fn conv_count(self) -> u32 {
                return self as u32;
            }
        }
        #[cfg(any(target_pointer_width = "16", target_pointer_width = "32"))]
        impl Make for usize {
            #[inline(always)]
            fn make(self) -> Count {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Count, u32> {
                let raw = <Self as Seal>::conv_count(self);
                return Count::_try_make(raw);
            }
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Count,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: Count,
                rhs: Self,
            ) -> Self::Output;
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shl(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shr(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Count {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Count
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Count, u32>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
            #[cfg(any(
                target_pointer_width = "32",
                target_pointer_width = "64"
            ))]
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
            #[cfg(target_pointer_width = "64")]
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
            pub const fn into_f64(self) -> f64 {
                let it = Self::raw(self);
                return it as f64;
            }
            #[inline(always)]
            pub const fn try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u32) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u32) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u32) -> Option<Self> {
                return Some(Self(value));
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(source) {
                    Some(it) => Ok(it),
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Count").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Count {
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
        impl AddRhs for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs + rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_add(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs + rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_add(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as AddRhs>::add(*self, rhs);
            }
        }
        impl SubRhs for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs - rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_sub(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs - rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_sub(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as SubRhs>::sub(*self, rhs);
            }
        }
        impl MulRhs for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs * rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_mul(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs * rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_mul(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as MulRhs>::mul(*self, rhs);
            }
        }
        impl DivRhs for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs / rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_div(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs / rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_div(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as DivRhs>::div(*self, rhs);
            }
        }
        impl RemRhs for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs % rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_rem(
                lhs: Count,
                rhs: Count,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Count> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Count> for Count {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as RemRhs>::rem(*self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs % rhs;
                let value = Count::_or_panic(value);
                return value;
            }
            type Value = Count;
            #[inline(always)]
            fn checked_rem(
                lhs: Count,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => Count::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u32> for Count {
            type Output = Count;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u32> for Count {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as RemRhs>::rem(*self, rhs);
            }
        }
        impl BitAndRhs for Count {
            type Output = Count;
            #[inline(always)]
            fn bitand(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs & rhs;
                let value = Count::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Count> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Count> for Count {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Count;
            #[inline(always)]
            fn bitand(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs & rhs;
                let value = Count::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u32> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u32> for Count {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl BitOrRhs for Count {
            type Output = Count;
            #[inline(always)]
            fn bitor(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs | rhs;
                let value = Count::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Count> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Count> for Count {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Count;
            #[inline(always)]
            fn bitor(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs | rhs;
                let value = Count::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u32> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u32> for Count {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl BitXorRhs for Count {
            type Output = Count;
            #[inline(always)]
            fn bitxor(
                lhs: Count,
                rhs: Count,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Count::raw(rhs);
                let value = lhs ^ rhs;
                let value = Count::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Count> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Count,
            ) -> Self::Output {
                return <Count as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Count> for Count {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: Count,
            ) {
                *self = <Count as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = Count;
            #[inline(always)]
            fn bitxor(
                lhs: Count,
                rhs: T,
            ) -> Self::Output {
                let lhs = Count::raw(lhs);
                let rhs = Seal::conv_count(rhs);
                let value = lhs ^ rhs;
                let value = Count::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u32> for Count {
            type Output = Count;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u32,
            ) -> Self::Output {
                return <u32 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u32> for Count {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u32,
            ) {
                *self = <u32 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<usize> for Count {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShlAssign<usize> for Count {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<usize> for Count {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShrAssign<usize> for Count {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Not for Count {
            type Output = Self;
            #[inline(always)]
            fn not(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = !lhs;
                return Self::_or_panic(value);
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
            u32: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u32,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_count(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u32> for Count
        where
            u32: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u32,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u32 as Seal>::conv_count(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) < <u32 as Seal>::conv_count(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) <= <u32 as Seal>::conv_count(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) > <u32 as Seal>::conv_count(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u32,
            ) -> bool {
                return Self::raw(*self) >= <u32 as Seal>::conv_count(*rhs);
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
        impl PartialEq<Count> for u32 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self == Count::raw(*rhs);
            }
        }
        impl PartialOrd<Count> for u32 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Count,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Count::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self < Count::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self <= Count::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self > Count::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Count,
            ) -> bool {
                return *self >= Count::raw(*rhs);
            }
        }
        impl Typekin for Count {
            type Raw = u32;
            type Error = u32;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Count: value rejected",
                result: "Count: operation result rejected",
                map: "Count: map result rejected",
                overflow: "Count: arithmetic overflow",
                text_index: "Count: index outside the text or inside a character",
                syntax: "Count: text not a u32",
                hex_digit: "Count: character not a hex digit",
            };
            #[inline(always)]
            fn try_construct(it: u32) -> Result<Self, u32> {
                return Ok(Self::_or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl Construct for Count {
            #[inline(always)]
            fn construct(it: u32) -> Self {
                return Self::_or_panic(it);
            }
        }
        impl TryMap for Count {}
        impl Map for Count {}
        impl CoreInt for Count {}
        impl UnsignedCoreInt for Count {}
        impl UnsignedCoreIntNonConst for Count {}
        impl TryIntoPrim for Count {}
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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_e6f08a1c17d686c6();
                        value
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
            const VALUE: Retries = match Retries::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_e6f08a1c17d686c6();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Retries: literal not in 1..=10: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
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
        trait Seal {
            fn conv_retries(self) -> u8;
        }
        trait Make: Seal {
            fn make(self) -> Retries;

            fn try_make(self) -> Result<Retries, u8>;
        }
        trait Rel: Seal {}
        impl Seal for Retries {
            #[inline(always)]
            fn conv_retries(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Retries {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Retries {
                let raw = <Self as Seal>::conv_retries(self);
                return Retries::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Retries, u8> {
                let raw = <Self as Seal>::conv_retries(self);
                return Retries::_try_make(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_retries(self) -> u8 {
                return self as u8;
            }
        }
        impl Rel for u8 {}
        impl Retries {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Retries
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Retries, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
                let it = Self::raw(self);
                return it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let it = Self::raw(self);
                return it as u8;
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
            pub const fn into_i8(self) -> i8 {
                let it = Self::raw(self);
                return it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let it = Self::raw(self);
                return it as i16;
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
            #[doc = " `raw` clamped into the domain `1..=10`: `raw` itself where it is valid, else the nearer end."]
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
                debug_assert!(
                    ((raw >= (1)) & (raw <= (10))),
                    "typekin clamp violated",
                );
                return Self(match __RetriesStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Retries: value outside the stored range")
                    }
                });
            }
            #[doc = " `value` rounded half away from zero, then clamped into the domain `1..=10`; `None` only for NaN, and the infinities clamp to the ends."]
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
                debug_assert!(
                    ((raw >= (1)) & (raw <= (10))),
                    "typekin clamp violated",
                );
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
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 10) {
                    if let Some(value) = __RetriesStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    ((raw >= (1)) & (raw <= (10))),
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
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = (value >= 1) & (value <= 10);
                    index += 1;
                }
                Some(table)
            };
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 10) {
                    if let Some(value) =
                        __RetriesStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u8) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Retries {}
        impl core::str::FromStr for Retries {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(source) {
                    Some(it) => Ok(it),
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_retries(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for Retries
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_retries(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_retries(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_retries(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_retries(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_retries(*rhs);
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
        impl PartialEq<Retries> for u8 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Retries,
            ) -> bool {
                return *self == Retries::raw(*rhs);
            }
        }
        impl PartialOrd<Retries> for u8 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Retries,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Retries::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Retries,
            ) -> bool {
                return *self < Retries::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Retries,
            ) -> bool {
                return *self <= Retries::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Retries,
            ) -> bool {
                return *self > Retries::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Retries,
            ) -> bool {
                return *self >= Retries::raw(*rhs);
            }
        }
        impl Typekin for Retries {
            type Raw = u8;
            type Error = u8;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Retries: value not in 1..=10",
                result: "Retries: operation result not in 1..=10",
                map: "Retries: map result not in 1..=10",
                overflow: "Retries: arithmetic overflow",
                text_index: "Retries: index outside the text or inside a character",
                syntax: "Retries: text not a u8",
                hex_digit: "Retries: character not a hex digit",
            };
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
        impl Bounded for Retries {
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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_3e296b39d6aaf4d6();
                        value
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
            const VALUE: Ticket = match Ticket::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_3e296b39d6aaf4d6();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Ticket: literal not in 1..=3: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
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
        trait Seal {
            fn conv_ticket(self) -> u8;
        }
        trait Make: Seal {
            fn make(self) -> Ticket;

            fn try_make(self) -> Result<Ticket, u8>;
        }
        impl Seal for Ticket {
            #[inline(always)]
            fn conv_ticket(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for Ticket {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Ticket {
                let raw = <Self as Seal>::conv_ticket(self);
                return Ticket::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Ticket, u8> {
                let raw = <Self as Seal>::conv_ticket(self);
                return Ticket::_try_make(raw);
            }
        }
        impl Ticket {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Ticket
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Ticket, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
                let it = Self::raw(self);
                return it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let it = Self::raw(self);
                return it as u8;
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
            pub const fn into_i8(self) -> i8 {
                let it = Self::raw(self);
                return it as i8;
            }
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_i16(self) -> i16 {
                let it = Self::raw(self);
                return it as i16;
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
            #[doc = " `raw` clamped into the domain `1..=3`: `raw` itself where it is valid, else the nearer end."]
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
                debug_assert!(
                    ((raw >= (1)) & (raw <= (3))),
                    "typekin clamp violated",
                );
                return Self(match __TicketStorage::__typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!("Ticket: value outside the stored range")
                    }
                });
            }
            #[doc = " `value` rounded half away from zero, then clamped into the domain `1..=3`; `None` only for NaN, and the infinities clamp to the ends."]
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
                debug_assert!(
                    ((raw >= (1)) & (raw <= (3))),
                    "typekin clamp violated",
                );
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
            #[inline(always)]
            pub(self) const fn _try_make(it: u8) -> Result<Self, u8> {
                if (it >= 1) & (it <= 3) {
                    if let Some(value) = __TicketStorage::__typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc = r" Builds a result that an expansion-time closure proof"]
            #[doc = r" shows valid; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    ((raw >= (1)) & (raw <= (3))),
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
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = (value >= 1) & (value <= 3);
                    index += 1;
                }
                Some(table)
            };
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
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
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                if (value >= 1) & (value <= 3) {
                    if let Some(value) = __TicketStorage::__typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _make_proven(value: u8) -> Option<Self> {
                return Some(Self::_proven(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Ticket {}
        impl core::str::FromStr for Ticket {
            type Err = ();
            #[inline(always)]
            #[track_caller]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(source) {
                    Some(it) => Ok(it),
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Ticket").field(&(self.0 as u8)).finish();
            }
        }
        impl core::hash::Hash for Ticket {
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
        impl Typekin for Ticket {
            type Raw = u8;
            type Error = u8;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Ticket: value not in 1..=3",
                result: "Ticket: operation result not in 1..=3",
                map: "Ticket: map result not in 1..=3",
                overflow: "Ticket: arithmetic overflow",
                text_index: "Ticket: index outside the text or inside a character",
                syntax: "Ticket: text not a u8",
                hex_digit: "Ticket: character not a hex digit",
            };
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
        impl Bounded for Ticket {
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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_1be46a9ad2ec4e1d();
                        value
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
            const VALUE: Share = match Share::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_1be46a9ad2ec4e1d();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Share: literal not in 0.0..=1.0: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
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
        trait Seal {
            fn conv_share(self) -> f64;
        }
        trait Make: Seal {
            fn make(self) -> Share;

            fn try_make(self) -> Result<Share, f64>;
        }
        trait Math: Seal {}
        trait Rel: Seal {}
        impl Seal for Share {
            #[inline(always)]
            fn conv_share(self) -> f64 {
                return Self::raw(self);
            }
        }
        impl Make for Share {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> Share {
                let raw = <Self as Seal>::conv_share(self);
                return Share::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Share, f64> {
                let raw = <Self as Seal>::conv_share(self);
                return Share::_try_make(raw);
            }
        }
        impl Seal for f64 {
            #[inline(always)]
            fn conv_share(self) -> f64 {
                return self as f64;
            }
        }
        impl Math for f64 {}
        impl Rel for f64 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: Share,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: Share,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: Share,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: Share,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: Share,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: Share,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: Share,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: Share,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: Share,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: Share,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        impl Share {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_neg(self) -> Option<Self> {
                let lhs = Self::raw(self);
                return match Some(-lhs) {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl Share {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Share
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Share, f64>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
                let it = Self::raw(self);
                return it as f64;
            }
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "0.0..=1.0";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(0.0);
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(1.0);
            #[doc = " `raw` clamped into the domain `0.0..=1.0`: `raw` itself where it is valid, else the nearer end."]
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
                if cfg!(debug_assertions) && !(raw >= 0.0 && raw <= 1.0) {
                    core::panic!("Share: value not in 0.0..=1.0")
                }
                return Self(raw);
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
            #[inline(always)]
            pub(self) fn _try_make(it: f64) -> Result<Self, f64> {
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
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return match typekin::rt::parse::<Self>(source) {
                    Some(it) => Ok(it),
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Share").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for Share {
            #[inline(always)]
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
        impl AddRhs for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Share,
                rhs: Share,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                let value = lhs + rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_add(
                lhs: Share,
                rhs: Share,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                return match Some(lhs + rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: Share,
            ) -> Self::Output {
                return <Share as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: Share,
            ) {
                *self = <Share as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: Share,
                rhs: T,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                let value = lhs + rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_add(
                lhs: Share,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                return match Some(lhs + rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as AddRhs>::add(*self, rhs);
            }
        }
        impl SubRhs for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Share,
                rhs: Share,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                let value = lhs - rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_sub(
                lhs: Share,
                rhs: Share,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                return match Some(lhs - rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: Share,
            ) -> Self::Output {
                return <Share as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: Share,
            ) {
                *self = <Share as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: Share,
                rhs: T,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                let value = lhs - rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_sub(
                lhs: Share,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                return match Some(lhs - rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as SubRhs>::sub(*self, rhs);
            }
        }
        impl MulRhs for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Share,
                rhs: Share,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                let value = lhs * rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_mul(
                lhs: Share,
                rhs: Share,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                return match Some(lhs * rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: Share,
            ) -> Self::Output {
                return <Share as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: Share,
            ) {
                *self = <Share as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: Share,
                rhs: T,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                let value = lhs * rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_mul(
                lhs: Share,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                return match Some(lhs * rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as MulRhs>::mul(*self, rhs);
            }
        }
        impl DivRhs for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Share,
                rhs: Share,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                let value = lhs / rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_div(
                lhs: Share,
                rhs: Share,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                return match Some(lhs / rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: Share,
            ) -> Self::Output {
                return <Share as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: Share,
            ) {
                *self = <Share as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: Share,
                rhs: T,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                let value = lhs / rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_div(
                lhs: Share,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                return match Some(lhs / rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as DivRhs>::div(*self, rhs);
            }
        }
        impl RemRhs for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Share,
                rhs: Share,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                let value = lhs % rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_rem(
                lhs: Share,
                rhs: Share,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Share::raw(rhs);
                return match Some(lhs % rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<Share> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: Share,
            ) -> Self::Output {
                return <Share as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: Share,
            ) {
                *self = <Share as RemRhs>::rem(*self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: Share,
                rhs: T,
            ) -> Self::Output {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                let value = lhs % rhs;
                let value = Share::_or_panic(value);
                return value;
            }
            type Value = Share;
            #[inline(always)]
            fn checked_rem(
                lhs: Share,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = Share::raw(lhs);
                let rhs = Seal::conv_share(rhs);
                return match Some(lhs % rhs) {
                    Some(value) => Share::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<f64> for Share {
            type Output = Share;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: f64,
            ) -> Self::Output {
                return <f64 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<f64> for Share {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: f64,
            ) {
                *self = <f64 as RemRhs>::rem(*self, rhs);
            }
        }
        impl core::ops::Neg for Share {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn neg(self) -> Self::Output {
                let lhs = Self::raw(self);
                let value = -lhs;
                return Self::_or_panic(value);
            }
        }
        impl PartialEq<f64> for Share
        where
            f64: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &f64,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <f64 as Seal>::conv_share(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<f64> for Share
        where
            f64: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &f64,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <f64 as Seal>::conv_share(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) < <f64 as Seal>::conv_share(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) <= <f64 as Seal>::conv_share(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) > <f64 as Seal>::conv_share(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &f64,
            ) -> bool {
                return Self::raw(*self) >= <f64 as Seal>::conv_share(*rhs);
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
        impl PartialEq<Share> for f64 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &Share,
            ) -> bool {
                return *self == Share::raw(*rhs);
            }
        }
        impl PartialOrd<Share> for f64 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &Share,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = Share::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &Share,
            ) -> bool {
                return *self < Share::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &Share,
            ) -> bool {
                return *self <= Share::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &Share,
            ) -> bool {
                return *self > Share::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &Share,
            ) -> bool {
                return *self >= Share::raw(*rhs);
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
            #[track_caller]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = iter.map(|it| Self::raw(it)).sum::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Sum<&'__typekin_item Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn sum<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = iter.map(|it| Self::raw(*it)).sum::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl core::iter::Product for Share {
            #[inline(always)]
            #[track_caller]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = Self>,
            {
                let raw = iter.map(|it| Self::raw(it)).product::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl<'__typekin_item> core::iter::Product<&'__typekin_item Share> for Share {
            #[inline(always)]
            #[track_caller]
            fn product<I>(iter: I) -> Self
            where
                I: Iterator<Item = &'__typekin_item Self>,
            {
                let raw = iter.map(|it| Self::raw(*it)).product::<f64>();
                return Self::_result_or_panic(raw);
            }
        }
        impl Typekin for Share {
            type Raw = f64;
            type Error = f64;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Share: value not in 0.0..=1.0",
                result: "Share: operation result not in 0.0..=1.0",
                map: "Share: map result not in 0.0..=1.0",
                overflow: "Share: arithmetic overflow",
                text_index: "Share: index outside the text or inside a character",
                syntax: "Share: text not an f64",
                hex_digit: "Share: character not a hex digit",
            };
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
        impl CoreFloatNonConst for Share {}
        impl FloatMath for Share {}
        impl FloatMathNonConst for Share {}
        impl FloatMathStd for Share {}
        impl TryIntoPrim for Share {}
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
            let value = Tag::__typekin_literal_proven(
                const {
                    match Tag::__typekin_literal($value) {
                        ::core::option::Option::Some(proof) => proof,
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
            value.__typekin_lit_c2e85b1e09e6dc9c();
            value
        }};
        ($value: expr) => {{
            const _: () = {
                match Tag::__typekin_literal($value) {
                    ::core::option::Option::Some(proof) => proof,
                    ::core::option::Option::None => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Tag: literal rejected by len: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            };
            let value = Tag::__typekin_literal_proven(
                const {
                    match Tag::__typekin_literal($value) {
                        ::core::option::Option::Some(proof) => proof,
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
            value.__typekin_lit_c2e85b1e09e6dc9c();
            value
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
            fn is_valid(value: &str) -> bool {
                1 <= value.len() && value.len() <= 8
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return if Self::is_valid(value.as_str()) {
                    Ok(Self(value))
                }
                else {
                    Err(())
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return Self::try_make(<String as From<&str>>::from(value));
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, ()>
            where
                F: FnOnce(&mut String),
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
            #[doc = r" The literal macro's check: `value`'s proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                value: &'static str
            ) -> Option<__TagLiteral> {
                return if 1 <= value.len() && value.len() <= 8 {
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
        impl Typekin for Tag {
            type Raw = String;
            type Error = ();
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Tag: value rejected by len",
                result: "Tag: operation result rejected by len",
                map: "Tag: map result rejected by len",
                overflow: "Tag: arithmetic overflow",
                text_index: "Tag: index outside the text or inside a character",
                syntax: "Tag: text not ",
                hex_digit: "Tag: character not a hex digit",
            };
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, ()> {
                let value = it;
                return if Self::is_valid(value.as_str()) {
                    Ok(Self(value))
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
        impl TextEdit for Tag {
            const STRICT: bool = false;
        }
        impl core::ops::Add<&str> for Tag {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match self.map(|value| value.push_str(text)) {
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
                return Self::try_make(<String as From<&str>>::from(text));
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
            #[doc = r" under `enforcement = lax`."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" Whether `enforcement = lax` lets release builds hold"]
            #[doc = r" texts outside the validation: `typekin` friends then"]
            #[doc = r" refuse this type."]
            pub const TEXT_LAX: bool = false;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or under `lax`."]
            pub const TEXT_LENGTH: (usize, usize) = (1, 8);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or under"]
            #[doc = r" `lax`."]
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
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_8465a45e9573d24e();
                        value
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
            const VALUE: Window = match Window::try_from_count($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_8465a45e9573d24e();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "Window: literal not in 1..=60: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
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
            #[doc = " The duration of `count` secs, when the domain admits the count."]
            #[inline(always)]
            pub const fn try_from_count(count: u64) -> Result<Self, u64> {
                return if (count >= 1) & (count <= 60) {
                    Ok(Self(Duration::from_secs(count)))
                }
                else {
                    Err(count)
                };
            }
            #[doc = " `value`, when it is a whole number of secs the domain admits; it is never rounded."]
            #[inline(always)]
            pub const fn try_make(value: Duration) -> Result<Self, Duration> {
                let secs = Duration::as_secs(&value);
                let nanos = Duration::subsec_nanos(&value);
                if nanos != 0 {
                    return Err(value);
                }
                let count = secs;
                if !((count >= 1) & (count <= 60)) {
                    return Err(value);
                }
                return Ok(Self(value));
            }
        }
        impl Window {
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "1..=60";
            #[doc = " The smallest valid value."]
            pub const MIN: Self = Self(Duration::from_secs(1));
            #[doc = " The largest valid value."]
            pub const MAX: Self = Self(Duration::from_secs(60));
            #[doc = " The duration of `count` secs clamped into the domain `1..=60`: `count` itself where it is valid, else the nearer end."]
            #[doc = ""]
            #[doc = " Cannot fail validation: the domain is one interval (decided by typekin at expansion)."]
            #[must_use]
            #[inline(always)]
            pub const fn from_count_clamped(count: u64) -> Self {
                let count = if count < 1 {
                    1
                }
                else if count > 60 {
                    60
                }
                else {
                    count
                };
                debug_assert!(
                    ((count >= (1)) & (count <= (60))),
                    "typekin clamp violated",
                );
                return Self(Duration::from_secs(count));
            }
        }
        impl Typekin for Window {
            type Raw = Duration;
            type Error = Duration;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Window: secs not in 1..=60",
                result: "Window: operation result not in 1..=60",
                map: "Window: map result not in 1..=60",
                overflow: "Window: arithmetic overflow",
                text_index: "Window: index outside the text or inside a character",
                syntax: "Window: text not a u64",
                hex_digit: "Window: character not a hex digit",
            };
            #[inline(always)]
            fn try_construct(it: Duration) -> Result<Self, Duration> {
                let value = it;
                let secs = Duration::as_secs(&value);
                let nanos = Duration::subsec_nanos(&value);
                if nanos != 0 {
                    return Err(value);
                }
                let count = secs;
                if !((count >= 1) & (count <= 60)) {
                    return Err(value);
                }
                return Ok(Self(value));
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
            fn try_from_count(count: u64) -> Result<Self, u64> {
                return if (count >= 1) & (count <= 60) {
                    Ok(Self(Duration::from_secs(count)))
                }
                else {
                    Err(count)
                };
            }
        }
        impl From<Window> for Duration {
            #[inline(always)]
            fn from(value: Window) -> Self {
                return value.0;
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
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Uid: value rejected",
                result: "Uid: operation result rejected",
                map: "Uid: map result rejected",
                overflow: "Uid: arithmetic overflow",
                text_index: "Uid: index outside the text or inside a character",
                syntax: "Uid: text not 8 hex digits",
                hex_digit: "Uid: character not a hex digit",
            };
            #[inline(always)]
            fn try_construct(
                it: [u8; 4]
            ) -> Result<Self, core::convert::Infallible> {
                return Ok(Self(it));
            }
            #[inline(always)]
            fn raw(self) -> [u8; 4] {
                return self.0;
            }
        }
        impl Construct for Uid {
            #[inline(always)]
            fn construct(it: [u8; 4]) -> Self {
                return Self(it);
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
            pub const fn from_bytes(bytes: [u8; 4]) -> Self {
                return Self(bytes);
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
            fn from(bytes: [u8; 4]) -> Self {
                return Self(bytes);
            }
        }
        impl From<Uid> for [u8; 4] {
            #[inline(always)]
            fn from(value: Uid) -> Self {
                return value.0;
            }
        }
        impl AsRef<[u8]> for Uid {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return &self.0;
            }
        }
        impl core::fmt::Debug for Uid {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Uid")
                    .field(&typekin::rt::hex::HexText(
                        <Uid as HexBytes<4>>::encode(&self.0),
                    ))
                    .finish();
            }
        }
        impl core::fmt::Display for Uid {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(
                    &typekin::rt::hex::HexText(<Uid as HexBytes<4>>::encode(
                        &self.0,
                    )),
                    formatter,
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
        if !(size_of::<PermValue>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<PermValue>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_perm_value(self) -> u8;
        }
        trait Make: Seal {
            fn make(self) -> PermValue;

            fn try_make(self) -> Result<PermValue, u8>;
        }
        trait Math: Seal {}
        trait Bit: Seal {}
        trait Rel: Seal {}
        impl Seal for PermValue {
            #[inline(always)]
            fn conv_perm_value(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Seal for Perm {
            #[inline(always)]
            fn conv_perm_value(self) -> u8 {
                return Perm::raw(self);
            }
        }
        impl Bit for Perm {}
        impl Make for Perm {
            #[inline(always)]
            fn make(self) -> PermValue {
                let raw = <Self as Seal>::conv_perm_value(self);
                return PermValue::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PermValue, u8> {
                let raw = <Self as Seal>::conv_perm_value(self);
                return PermValue::_try_make(raw);
            }
        }
        impl Make for PermValue {
            #[inline(always)]
            fn make(self) -> PermValue {
                let raw = <Self as Seal>::conv_perm_value(self);
                return PermValue::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PermValue, u8> {
                let raw = <Self as Seal>::conv_perm_value(self);
                return PermValue::_try_make(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_perm_value(self) -> u8 {
                return self as u8;
            }
        }
        impl Bit for u8 {}
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> PermValue {
                let raw = <Self as Seal>::conv_perm_value(self);
                return PermValue::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<PermValue, u8> {
                let raw = <Self as Seal>::conv_perm_value(self);
                return PermValue::_try_make(raw);
            }
        }
        impl Math for u8 {}
        impl Rel for u8 {}
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait AddRhs {
            type Output;
            fn add(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_add(
                lhs: PermValue,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait SubRhs {
            type Output;
            fn sub(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_sub(
                lhs: PermValue,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait MulRhs {
            type Output;
            fn mul(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_mul(
                lhs: PermValue,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait DivRhs {
            type Output;
            fn div(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_div(
                lhs: PermValue,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait RemRhs {
            type Output;
            fn rem(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;

            type Value;
            fn checked_rem(
                lhs: PermValue,
                rhs: Self,
            ) -> Option<Self::Value>;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitAndRhs {
            type Output;
            fn bitand(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitOrRhs {
            type Output;
            fn bitor(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;
        }
        #[doc(hidden)]
        #[allow(private_interfaces)]
        pub(super) trait BitXorRhs {
            type Output;
            fn bitxor(
                lhs: PermValue,
                rhs: Self,
            ) -> Self::Output;
        }
        impl PermValue {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_add<T>(
                self,
                rhs: T,
            ) -> Option<<T as AddRhs>::Value>
            where
                T: AddRhs,
            {
                return <T as AddRhs>::checked_add(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_sub<T>(
                self,
                rhs: T,
            ) -> Option<<T as SubRhs>::Value>
            where
                T: SubRhs,
            {
                return <T as SubRhs>::checked_sub(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_mul<T>(
                self,
                rhs: T,
            ) -> Option<<T as MulRhs>::Value>
            where
                T: MulRhs,
            {
                return <T as MulRhs>::checked_mul(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_div<T>(
                self,
                rhs: T,
            ) -> Option<<T as DivRhs>::Value>
            where
                T: DivRhs,
            {
                return <T as DivRhs>::checked_div(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn checked_rem<T>(
                self,
                rhs: T,
            ) -> Option<<T as RemRhs>::Value>
            where
                T: RemRhs,
            {
                return <T as RemRhs>::checked_rem(self, rhs);
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shl(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shl(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn checked_shr(
                self,
                rhs: usize,
            ) -> Option<Self> {
                let lhs = Self::raw(self);
                return match if rhs > u32::MAX as usize {
                    None
                }
                else {
                    lhs.checked_shr(rhs as u32)
                } {
                    Some(value) => Self::_make(value),
                    None => None,
                };
            }
        }
        impl PermValue {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> PermValue
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<PermValue, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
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
            #[must_use]
            #[inline(always)]
            #[allow(clippy::unnecessary_cast)]
            pub const fn into_usize(self) -> usize {
                let it = Self::raw(self);
                return it as usize;
            }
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
            pub const fn into_u8(self) -> u8 {
                let it = Self::raw(self);
                return it as u8;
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
            pub const fn into_i16(self) -> i16 {
                let it = Self::raw(self);
                return it as i16;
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
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u8) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(it));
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
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u8) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u8) -> Option<Self> {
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
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("PermValue").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for PermValue {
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
        impl AddRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs + rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_add(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as AddRhs>::add(*self, rhs);
            }
        }
        impl<T> AddRhs for T
        where
            T: Math + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs + rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_add(
                lhs: PermValue,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                return match lhs.checked_add(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Add<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as AddRhs>::add(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::AddAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn add_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as AddRhs>::add(*self, rhs);
            }
        }
        impl SubRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs - rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_sub(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as SubRhs>::sub(*self, rhs);
            }
        }
        impl<T> SubRhs for T
        where
            T: Math + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs - rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_sub(
                lhs: PermValue,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                return match lhs.checked_sub(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Sub<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn sub(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as SubRhs>::sub(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::SubAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn sub_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as SubRhs>::sub(*self, rhs);
            }
        }
        impl MulRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs * rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_mul(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as MulRhs>::mul(*self, rhs);
            }
        }
        impl<T> MulRhs for T
        where
            T: Math + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs * rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_mul(
                lhs: PermValue,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                return match lhs.checked_mul(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Mul<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn mul(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as MulRhs>::mul(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::MulAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn mul_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as MulRhs>::mul(*self, rhs);
            }
        }
        impl DivRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs / rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_div(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as DivRhs>::div(*self, rhs);
            }
        }
        impl<T> DivRhs for T
        where
            T: Math + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs / rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_div(
                lhs: PermValue,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                return match lhs.checked_div(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Div<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn div(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as DivRhs>::div(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::DivAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn div_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as DivRhs>::div(*self, rhs);
            }
        }
        impl RemRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs % rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_rem(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<PermValue> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as RemRhs>::rem(*self, rhs);
            }
        }
        impl<T> RemRhs for T
        where
            T: Math + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs % rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
            type Value = PermValue;
            #[inline(always)]
            fn checked_rem(
                lhs: PermValue,
                rhs: T,
            ) -> Option<Self::Value> {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                return match lhs.checked_rem(rhs) {
                    Some(value) => PermValue::_make(value),
                    None => None,
                };
            }
        }
        #[allow(private_bounds)]
        impl core::ops::Rem<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn rem(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as RemRhs>::rem(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::RemAssign<u8> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn rem_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as RemRhs>::rem(*self, rhs);
            }
        }
        impl BitAndRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs & rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<PermValue> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl<T> BitAndRhs for T
        where
            T: Bit + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs & rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<Perm> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                rhs: Perm,
            ) -> Self::Output {
                return <Perm as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAnd<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitAndRhs>::bitand(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<Perm> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: Perm,
            ) {
                *self = <Perm as BitAndRhs>::bitand(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitAndAssign<u8> for PermValue {
            #[inline(always)]
            fn bitand_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as BitAndRhs>::bitand(*self, rhs);
            }
        }
        impl BitOrRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs | rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<PermValue> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl<T> BitOrRhs for T
        where
            T: Bit + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs | rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<Perm> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                rhs: Perm,
            ) -> Self::Output {
                return <Perm as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOr<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitOrRhs>::bitor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<Perm> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: Perm,
            ) {
                *self = <Perm as BitOrRhs>::bitor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitOrAssign<u8> for PermValue {
            #[inline(always)]
            fn bitor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as BitOrRhs>::bitor(*self, rhs);
            }
        }
        impl BitXorRhs for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                lhs: PermValue,
                rhs: PermValue,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = PermValue::raw(rhs);
                let value = lhs ^ rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<PermValue> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: PermValue,
            ) -> Self::Output {
                return <PermValue as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<PermValue> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: PermValue,
            ) {
                *self = <PermValue as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl<T> BitXorRhs for T
        where
            T: Bit + Seal,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                lhs: PermValue,
                rhs: T,
            ) -> Self::Output {
                let lhs = PermValue::raw(lhs);
                let rhs = Seal::conv_perm_value(rhs);
                let value = lhs ^ rhs;
                let value = PermValue::_or_panic(value);
                return value;
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<Perm> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: Perm,
            ) -> Self::Output {
                return <Perm as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXor<u8> for PermValue {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: u8,
            ) -> Self::Output {
                return <u8 as BitXorRhs>::bitxor(self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<Perm> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: Perm,
            ) {
                *self = <Perm as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        #[allow(private_bounds)]
        impl core::ops::BitXorAssign<u8> for PermValue {
            #[inline(always)]
            fn bitxor_assign(
                &mut self,
                rhs: u8,
            ) {
                *self = <u8 as BitXorRhs>::bitxor(*self, rhs);
            }
        }
        impl core::ops::Shl<usize> for PermValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs << rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShlAssign<usize> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shl_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs << rhs;
                *self = Self::_or_panic(value);
            }
        }
        impl core::ops::Shr<usize> for PermValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
            ) -> Self::Output {
                let lhs = Self::raw(self);
                let value = lhs >> rhs;
                return Self::_or_panic(value);
            }
        }
        impl core::ops::ShrAssign<usize> for PermValue {
            #[inline(always)]
            #[track_caller]
            fn shr_assign(
                &mut self,
                rhs: usize,
            ) {
                let lhs = Self::raw(*self);
                let value = lhs >> rhs;
                *self = Self::_or_panic(value);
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
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &u8,
            ) -> bool {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_perm_value(*rhs);
                return lhs == rhs;
            }
        }
        impl PartialOrd<u8> for PermValue
        where
            u8: Seal + Copy,
        {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &u8,
            ) -> Option<core::cmp::Ordering> {
                let lhs = Self::raw(*self);
                let rhs = <u8 as Seal>::conv_perm_value(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) < <u8 as Seal>::conv_perm_value(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) <= <u8 as Seal>::conv_perm_value(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) > <u8 as Seal>::conv_perm_value(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &u8,
            ) -> bool {
                return Self::raw(*self) >= <u8 as Seal>::conv_perm_value(*rhs);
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
        impl PartialEq<PermValue> for u8 {
            #[inline(always)]
            fn eq(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return *self == PermValue::raw(*rhs);
            }
        }
        impl PartialOrd<PermValue> for u8 {
            #[inline(always)]
            fn partial_cmp(
                &self,
                rhs: &PermValue,
            ) -> Option<core::cmp::Ordering> {
                let lhs = *self;
                let rhs = PermValue::raw(*rhs);
                return PartialOrd::partial_cmp(&lhs, &rhs);
            }
            #[inline(always)]
            fn lt(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return *self < PermValue::raw(*rhs);
            }
            #[inline(always)]
            fn le(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return *self <= PermValue::raw(*rhs);
            }
            #[inline(always)]
            fn gt(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return *self > PermValue::raw(*rhs);
            }
            #[inline(always)]
            fn ge(
                &self,
                rhs: &PermValue,
            ) -> bool {
                return *self >= PermValue::raw(*rhs);
            }
        }
        impl Typekin for PermValue {
            type Raw = u8;
            type Error = u8;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "PermValue: value rejected",
                result: "PermValue: operation result rejected",
                map: "PermValue: map result rejected",
                overflow: "PermValue: arithmetic overflow",
                text_index: "PermValue: index outside the text or inside a character",
                syntax: "PermValue: text not a u8",
                hex_digit: "PermValue: character not a hex digit",
            };
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                return Ok(Self::_or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u8 {
                return self.0;
            }
        }
        impl Construct for PermValue {
            #[inline(always)]
            fn construct(it: u8) -> Self {
                return Self::_or_panic(it);
            }
        }
        impl TryMap for PermValue {}
        impl Map for PermValue {}
        impl CoreInt for PermValue {}
        impl UnsignedCoreInt for PermValue {}
        impl UnsignedCoreIntNonConst for PermValue {}
        impl TryIntoPrim for PermValue {}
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
        impl<T> core::ops::BitAnd<T> for Perm
        where
            T: FlagBit + FlagSeal,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitand(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = FlagSeal::conv_perm(rhs);
                return self
                    .into_value()
                    .intersection(PermValue::from_bits_retain(rhs));
            }
        }
        impl<T> core::ops::BitOr<T> for Perm
        where
            T: FlagBit + FlagSeal,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = FlagSeal::conv_perm(rhs);
                return self
                    .into_value()
                    .union(PermValue::from_bits_retain(rhs));
            }
        }
        impl<T> core::ops::BitXor<T> for Perm
        where
            T: FlagBit + FlagSeal,
        {
            type Output = PermValue;
            #[inline(always)]
            fn bitxor(
                self,
                rhs: T,
            ) -> Self::Output {
                let rhs = FlagSeal::conv_perm(rhs);
                return self
                    .into_value()
                    .symmetric_difference(PermValue::from_bits_retain(rhs));
            }
        }
        impl core::ops::Shl<usize> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shl(
                self,
                rhs: usize,
            ) -> Self::Output {
                return self.into_value() << rhs;
            }
        }
        impl core::ops::Shr<usize> for Perm {
            type Output = PermValue;
            #[inline(always)]
            #[track_caller]
            fn shr(
                self,
                rhs: usize,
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
            #[inline]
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
        }
        impl FlagEnumNonConst for Perm {}
        impl FlagSet for PermValue {
            type Flag = Perm;
            #[allow(clippy::unnecessary_cast)]
            const ALL: u8 = 0 as u8
                | Perm::Read as u8
                | Perm::Write as u8
                | Perm::Exec as u8;
        }
        impl FlagSetNonConst for PermValue {}
        trait FlagSeal {
            fn conv_perm(self) -> u8;
        }
        trait FlagBit: FlagSeal {}
        impl FlagSeal for Perm {
            #[inline(always)]
            fn conv_perm(self) -> u8 {
                return Perm::raw(self);
            }
        }
        impl FlagBit for Perm {}
        impl FlagSeal for PermValue {
            #[inline(always)]
            fn conv_perm(self) -> u8 {
                return PermValue::raw(self);
            }
        }
        impl FlagBit for PermValue {}
        impl core::fmt::Display for PermValue {
            #[inline]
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
            #[inline]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                return Self::from_name(source.trim()).ok_or(());
            }
        }
        impl core::str::FromStr for PermValue {
            type Err = ();
            #[inline]
            fn from_str(source: &str) -> Result<Self, Self::Err> {
                let source = source.trim();
                let bits = match typekin::rt::flags::parse::<Perm>(source) {
                    Ok(bits) => bits,
                    Err(rejection) => {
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
        impl Frame {
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0;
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
            )> = None;
            #[doc = r" Why `WITHIN_FORM` is `None`; empty where it is `Some`."]
            pub const WITHIN_NO_FORM: &'static str = "Frame is a packed record, whose validation of unclaimed bits and fields is opaque to subdomain proofs";
            #[doc = r" For an 8-bit raw type, whether this type can hold each"]
            #[doc = r" value, indexed by the value (offset by 128 when signed), for"]
            #[doc = r" typekin's proofs; `None` for a wider raw type or where"]
            #[doc = r" validation cannot run in a constant."]
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = __typekin_packed_valid(value);
                    index += 1;
                }
                Some(table)
            };
            #[doc = r" Whether `enforcement = lax` lets release builds hold values"]
            #[doc = r" outside the domain: proofs that trust the published values"]
            #[doc = r" refuse this type."]
            pub const WITHIN_LAX: bool = false;
            #[doc = r" `value` as this type, `None` where validation rejects it,"]
            #[doc = r" for typekin types that store this one (packed records)."]
            #[doc = r" Under `enforcement = lax` only debug builds validate, as"]
            #[doc = r" everywhere else."]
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
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u8) -> Option<Self> {
                return if __typekin_packed_valid(value) {
                    Some(Self(value))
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for Frame {}
        impl Typekin for Frame {
            type Raw = u8;
            type Error = u8;
            const MESSAGES: typekin::rt::Messages = typekin::rt::Messages {
                value: "Frame: value has unclaimed bits set or an invalid field",
                result: "Frame: operation result has unclaimed bits set or an invalid field",
                map: "Frame: map result has unclaimed bits set or an invalid field",
                overflow: "Frame: arithmetic overflow",
                text_index: "Frame: index outside the text or inside a character",
                syntax: "Frame: text not a u8",
                hex_digit: "Frame: character not a hex digit",
            };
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
    assert_eq!(Port::MESSAGES.value, "Port: value not in 1..=1023");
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
