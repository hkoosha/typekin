//! Nominal values are only told apart: no operators, ordering, or numeric
//! conversions; construction, `raw()`, `Eq`, and `Hash` remain.

#[doc(hidden)]
mod __port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct Port(u16);

    #[allow(unused_imports)]
    use super::*;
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
            fn make(self) -> Port {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Port, u16> {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u16 {
            #[inline(always)]
            fn make(self) -> Port {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Port, u16> {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> Port {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Port, u16> {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Seal for usize {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Make for usize {
            #[inline(always)]
            fn make(self) -> Port {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Port, u16> {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> Port
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<Port, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> Port {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u16) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u16) -> Result<Self, u16> {
                return Ok(Self::_or_panic(it));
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 65535u128)]));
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
            pub const fn within_read(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl Port {}
        impl core::fmt::Debug for Port {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("Port").field(&self.0).finish();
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
                return core::hash::Hash::hash(&self.0, state);
            }
        }
        impl Eq for Port {}
        impl core::fmt::Display for Port {
            #[inline(always)]
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let raw = Self::raw(*self);
                return core::fmt::Display::fmt(&raw, f);
            }
        }
    };
}
#[allow(unused_imports)]
use __port::Port;

#[doc(hidden)]
mod __echo_id {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    pub(super) struct EchoId(u16);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<EchoId>() == size_of::<u16>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<EchoId>() == align_of::<u16>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_echo_id(self) -> u16;
        }
        trait Make: Seal {
            fn make(self) -> EchoId;

            fn try_make(self) -> Result<EchoId, u16>;
        }
        impl Seal for EchoId {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for EchoId {
            #[inline(always)]
            fn make(self) -> EchoId {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<EchoId, u16> {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_try_make(raw);
            }
        }
        impl Seal for u16 {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u16 {
            #[inline(always)]
            fn make(self) -> EchoId {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<EchoId, u16> {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_try_make(raw);
            }
        }
        impl Seal for u8 {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u8 {
            #[inline(always)]
            fn make(self) -> EchoId {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<EchoId, u16> {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_try_make(raw);
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Seal for usize {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return self as u16;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Make for usize {
            #[inline(always)]
            fn make(self) -> EchoId {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<EchoId, u16> {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_try_make(raw);
            }
        }
        impl EchoId {
            #[must_use]
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> EchoId
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<EchoId, u16>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> EchoId {
                return Self::_or_panic(it);
            }
            #[doc = r" The value as its primitive."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return Ok(Self::_or_panic(it));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _or_panic(it: u16) -> Self {
                return Self(it);
            }
            #[inline(always)]
            pub(self) const fn _try_make(it: u16) -> Result<Self, u16> {
                return Ok(Self::_or_panic(it));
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
            )> = Some((1u128, &[(0u128, false, 0u128, false, 65535u128)]));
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
            pub const fn within_read(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
            #[must_use]
            #[inline(always)]
            pub(self) const fn _make(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
        }
        #[allow(clippy::unnecessary_cast)]
        impl EchoId {}
        impl core::fmt::Debug for EchoId {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f.debug_tuple("EchoId").field(&self.0).finish();
            }
        }
        impl core::hash::Hash for EchoId {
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
        impl Eq for EchoId {}
    };
}
#[allow(unused_imports)]
use __echo_id::EchoId;

#[doc(hidden)]
mod __header_words {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy, ::core::clone::Clone, ::core::cmp::PartialEq,
    )]
    #[doc = " An IPv4 IHL or TCP data offset: a header length in 32-bit words."]
    pub(super) struct HeaderWords(__HeaderWordsStorage);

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
    enum __HeaderWordsStorage {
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
    }
    impl __HeaderWordsStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn __typekin_store(raw: u8) -> Option<Self> {
            if (5 <= raw) & (raw <= 15) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " Builds a [`HeaderWords`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `header_words!(value)` uses a `const` item, checked by `cargo check`; `header_words!(const value)` uses an inline `const` block."]
    #[allow(unused_macros)]
    macro_rules! header_words {
        (const $value: expr) => {
            const {
                match HeaderWords::try_make($value) {
                    ::core::result::Result::Ok(value) => {
                        value.__typekin_lit_1155c682096456e2();
                        value
                    }
                    ::core::result::Result::Err(_) => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "HeaderWords: literal not in 5..=15: ",
                            ::core::stringify!($value)
                        ),
                    ),
                }
            }
        };
        ($value: expr) => {{
            const VALUE: HeaderWords = match HeaderWords::try_make($value) {
                ::core::result::Result::Ok(value) => {
                    value.__typekin_lit_1155c682096456e2();
                    value
                }
                ::core::result::Result::Err(_) => ::core::panic!(
                    "{}",
                    ::core::concat!(
                        "HeaderWords: literal not in 5..=15: ",
                        ::core::stringify!($value)
                    ),
                ),
            };
            VALUE
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use header_words;
    impl HeaderWords {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_1155c682096456e2(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::unnecessary_cast)]
    #[allow(clippy::manual_range_contains)]
    const _: () = {
        if !(size_of::<HeaderWords>() == size_of::<u8>()) {
            core::panic!("invalid integral storage size");
        };
        if !(align_of::<HeaderWords>() == align_of::<u8>()) {
            core::panic!("invalid integral storage alignment");
        };
        trait Seal {
            fn conv_header_words(self) -> u8;
        }
        trait Make: Seal {
            fn make(self) -> HeaderWords;

            fn try_make(self) -> Result<HeaderWords, u8>;
        }
        impl Seal for HeaderWords {
            #[inline(always)]
            fn conv_header_words(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for HeaderWords {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> HeaderWords {
                let raw = <Self as Seal>::conv_header_words(self);
                return HeaderWords::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<HeaderWords, u8> {
                let raw = <Self as Seal>::conv_header_words(self);
                return HeaderWords::_try_make(raw);
            }
        }
        impl HeaderWords {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            #[allow(private_bounds)]
            pub fn of<T>(it: T) -> HeaderWords
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            #[allow(private_bounds)]
            pub fn try_of<T>(it: T) -> Result<HeaderWords, u8>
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
            #[doc = r" The domain, as written."]
            pub const DOMAIN: &'static str = "5..=15";
            #[doc = " The smallest valid value."]
            pub const MIN: Self =
                Self(match __HeaderWordsStorage::__typekin_store(5) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "HeaderWords: value outside the stored range"
                        )
                    }
                });
            #[doc = " The largest valid value."]
            pub const MAX: Self =
                Self(match __HeaderWordsStorage::__typekin_store(15) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "HeaderWords: value outside the stored range"
                        )
                    }
                });
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) =
                        __HeaderWordsStorage::__typekin_store(it)
                    {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn _or_panic(it: u8) -> Self {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) =
                        __HeaderWordsStorage::__typekin_store(it)
                    {
                        return Self(value);
                    }
                }
                core::panic!("HeaderWords: value not in 5..=15")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) =
                        __HeaderWordsStorage::__typekin_store(it)
                    {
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
                    ((raw >= (5)) & (raw <= (15))),
                    "typekin closure proof violated",
                );
                return Self(
                    match __HeaderWordsStorage::__typekin_store(raw) {
                        Some(value) => value,
                        None => {
                            core::panic!(
                                "HeaderWords: value outside the stored range"
                            )
                        }
                    },
                );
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
            )> = Some((1u128, &[(0u128, false, 5u128, false, 15u128)]));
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
                    table[index] = (value >= 5) & (value <= 15);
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
                if (value >= 5) & (value <= 15) {
                    if let Some(value) =
                        __HeaderWordsStorage::__typekin_store(value)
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
                if (value >= 5) & (value <= 15) {
                    if let Some(value) =
                        __HeaderWordsStorage::__typekin_store(value)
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
        impl HeaderWords {}
        impl core::fmt::Debug for HeaderWords {
            fn fmt(
                &self,
                f: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return f
                    .debug_tuple("HeaderWords")
                    .field(&(self.0 as u8))
                    .finish();
            }
        }
        impl core::hash::Hash for HeaderWords {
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
        impl Eq for HeaderWords {}
    };
}
#[allow(unused_imports)]
use __header_words::HeaderWords;
#[allow(unused_imports)]
use __header_words::header_words;

const HTTP: Port = Port::make(80);
const HTTPS: Port = Port::make(443);

fn main() {
    let http = Port::make(80);
    let id = EchoId::make(80);
    let words = header_words!(5);

    // Rejected by the types: `http == id`, `http + 1`, `http < http`, and
    // `http.into_u32()`.
    assert_eq!(http.raw(), id.raw());
    assert_eq!(HeaderWords::try_make(4), Err(4));
    // Constants match as patterns: `==` is a derived `PartialEq`.
    let scheme = match http {
        HTTP => "http",
        HTTPS => "https",
        _ => "other",
    };
    assert_eq!(scheme, "http");
    println!("port {http}, header {} bytes", usize::from(words.raw()) * 4);
}
