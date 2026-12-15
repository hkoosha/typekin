// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
//! Nominal values are only told apart: no operators, ordering, or numeric
//! conversions; construction, `raw()`, `Eq`, and `Hash` remain.

#[doc(hidden)]
mod port {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub(super) struct Port(u16);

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
            #[inline(always)]
            fn make(self) -> Port
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<Port, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_port(self);
                return Port::_try_make(raw);
            }
        }
        impl Seal for Port {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for Port {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u16 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u8 {}
        #[cfg(target_pointer_width = "16")]
        impl Seal for usize {
            #[inline(always)]
            fn conv_port(self) -> u16 {
                return self as u16;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Make for usize {}
        impl Port {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> Port
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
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
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 65535u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
        }
        impl core::fmt::Debug for Port {
            #[inline(always)]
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
        impl typekin::proof::Published for Port {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for Port {}
    };
}
#[allow(unused_imports)]
use port::Port;

#[doc(hidden)]
mod echo_id {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub(super) struct EchoId(u16);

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
            #[inline(always)]
            fn make(self) -> EchoId
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<EchoId, u16>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_echo_id(self);
                return EchoId::_try_make(raw);
            }
        }
        impl Seal for EchoId {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return Self::raw(self);
            }
        }
        impl Make for EchoId {}
        impl Seal for u16 {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u16 {}
        impl Seal for u8 {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return self as u16;
            }
        }
        impl Make for u8 {}
        #[cfg(target_pointer_width = "16")]
        impl Seal for usize {
            #[inline(always)]
            fn conv_echo_id(self) -> u16 {
                return self as u16;
            }
        }
        #[cfg(target_pointer_width = "16")]
        impl Make for usize {}
        impl EchoId {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> EchoId
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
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
            pub const WITHIN_RAW: (bool, u32) = (false, u16::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 0u128, false, 65535u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = None;
            #[must_use]
            #[inline(always)]
            pub const fn within_read(value: u16) -> Option<Self> {
                return Some(Self(value));
            }
        }
        impl core::fmt::Debug for EchoId {
            #[inline(always)]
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
        impl typekin::proof::Published for EchoId {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for EchoId {}
    };
}
#[allow(unused_imports)]
use echo_id::EchoId;

#[doc(hidden)]
mod header_words {
    #[repr(transparent)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[doc = " An IPv4 IHL or TCP data offset: a header length in 32-bit words."]
    #[doc = "\n\ndomain = `5..=15`, storage = `#[repr(u8)]` enum"]
    pub(super) struct HeaderWords(HeaderWordsStorage);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[derive(
        ::core::marker::Copy,
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    #[repr(u8)]
    enum HeaderWordsStorage {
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
    impl HeaderWordsStorage {
        #[inline(always)]
        #[allow(unused_comparisons)]
        const fn typekin_store(raw: u8) -> Option<Self> {
            if (5 <= raw) & (raw <= 15) {
                return Some(unsafe { core::mem::transmute::<u8, Self>(raw) });
            }
            return None;
        }
    }
    #[doc = " A compile-time checked [`HeaderWords`] literal."]
    #[allow(unused_macros)]
    macro_rules! header_words {
        (const $value: expr) => {
            const {
                {
                    #[allow(clippy::redundant_pattern)]
                    let value = match HeaderWords::try_make($value) {
                        ::core::result::Result::Ok(value @ _) => {
                            value.typekin_lit_1155c682096456e2();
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
                    value
                }
            }
        };
        ($value: expr) => {{
            const TYPEKIN_LIT_1155C682096456E2: HeaderWords = {
                #[allow(clippy::redundant_pattern)]
                let value = match HeaderWords::try_make($value) {
                    ::core::result::Result::Ok(value @ _) => {
                        value.typekin_lit_1155c682096456e2();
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
                value
            };
            TYPEKIN_LIT_1155C682096456E2
        }};
    }
    #[allow(unused_imports)]
    pub(crate) use header_words;
    #[allow(clippy::multiple_bound_locations)]
    impl HeaderWords {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_1155c682096456e2(&self) {}
    }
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
            #[inline(always)]
            #[track_caller]
            fn make(self) -> HeaderWords
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_header_words(self);
                return HeaderWords::_or_panic(raw);
            }
            #[inline(always)]
            fn try_make(self) -> Result<HeaderWords, u8>
            where
                Self: Sized,
            {
                let raw = <Self as Seal>::conv_header_words(self);
                return HeaderWords::_try_make(raw);
            }
        }
        impl Seal for HeaderWords {
            #[inline(always)]
            fn conv_header_words(self) -> u8 {
                return Self::raw(self);
            }
        }
        impl Make for HeaderWords {}
        impl HeaderWords {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> HeaderWords
            where
                T: Make,
            {
                return <T as Make>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<HeaderWords, u8>
            where
                T: Make,
            {
                return <T as Make>::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 5) & (value <= 15);
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) = HeaderWordsStorage::typekin_store(it) {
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
                    if let Some(value) = HeaderWordsStorage::typekin_store(it) {
                        return Self(value);
                    }
                }
                core::panic!("HeaderWords: value not in 5..=15")
            }
            #[inline(always)]
            pub(self) fn _try_make(it: u8) -> Result<Self, u8> {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) = HeaderWordsStorage::typekin_store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn _proven(raw: u8) -> Self {
                debug_assert!(
                    Self::is_valid(raw),
                    "typekin closure proof violated",
                );
                return Self(match HeaderWordsStorage::typekin_store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "HeaderWords: value outside the stored range"
                        )
                    }
                });
            }
            pub const WITHIN_RAW: (bool, u32) = (false, u8::BITS);
            pub const WITHIN_FORM: Option<(
                u128,
                &'static [(u128, bool, u128, bool, u128)],
            )> = Some((1u128, &[(0u128, false, 5u128, false, 15u128)]));
            pub const WITHIN_NO_FORM: &'static str = "";
            pub const WITHIN_TABLE: Option<[bool; 256]> = {
                let mut table = [false; 256];
                let mut index = 0;
                while index < 256 {
                    let value: u8 = index as u8;
                    table[index] = Self::is_valid(value);
                    index += 1;
                }
                Some(table)
            };
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub const fn within_read(value: u8) -> Option<Self> {
                if (value >= 5) & (value <= 15) {
                    if let Some(value) =
                        HeaderWordsStorage::typekin_store(value)
                    {
                        return Some(Self(value));
                    }
                }
                return None;
            }
        }
        impl core::fmt::Debug for HeaderWords {
            #[inline(always)]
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
        impl typekin::proof::Published for HeaderWords {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for HeaderWords {}
    };
}
#[allow(unused_imports)]
use header_words::HeaderWords;
#[allow(unused_imports)]
use header_words::header_words;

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
