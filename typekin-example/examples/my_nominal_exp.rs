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

    #[doc(hidden)]
    pub struct PortItems;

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
        typekin::facet::assert_layout::<Port, u16>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for Port {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for Port {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for Port {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(target_pointer_width = "16")]
        impl typekin::facet::Grant<(Token, usize)> for Port {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl Port {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> Port
            where
                T: typekin::facet::Make<Port, Token>,
            {
                return <T as typekin::facet::Make<Port, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<Port, u16>
            where
                T: typekin::facet::TryMake<Port, Token, Rejection = u16>,
            {
                return <T as typekin::facet::TryMake<Port, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> Port {
                return PortItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return Ok(PortItems::or_panic(it));
            }
        }
        impl PortItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u16) -> Port {
                return Port(it);
            }
        }
        impl typekin::proof::IntKin for Port {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u16::BITS)
                    .with_extremes(Self(u16::MIN), Self(u16::MAX))
                    .with_domain_dsl("_")
                    .with_declaration(4295581389822167235u64);
                unsafe { domain.vouched() }
            };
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
        impl typekin::facet::Typekin for Port {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str = "Port: value rejected";
            const FAILURE_RESULT: &'static str =
                "Port: operation result rejected";
            const FAILURE_MAP: &'static str = "Port: map result rejected";
            const FAILURE_OVERFLOW: &'static str = "Port: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "Port: division by zero";
            const FAILURE_SYNTAX: &'static str = "Port: text not a u16";
            #[inline(always)]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return Ok(PortItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for Port {
            #[inline(always)]
            fn construct(it: u16) -> Self {
                return PortItems::or_panic(it);
            }
        }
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

    #[doc(hidden)]
    pub struct EchoIdItems;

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
        typekin::facet::assert_layout::<EchoId, u16>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for EchoId {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u16)> for EchoId {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl typekin::facet::Grant<(Token, u8)> for EchoId {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        #[cfg(target_pointer_width = "16")]
        impl typekin::facet::Grant<(Token, usize)> for EchoId {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl EchoId {
            #[must_use]
            #[inline(always)]
            pub fn of<T>(it: T) -> EchoId
            where
                T: typekin::facet::Make<EchoId, Token>,
            {
                return <T as typekin::facet::Make<EchoId, Token>>::make(it);
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<EchoId, u16>
            where
                T: typekin::facet::TryMake<EchoId, Token, Rejection = u16>,
            {
                return <T as typekin::facet::TryMake<EchoId, Token>>::try_make(
                    it,
                );
            }
            #[must_use]
            #[inline(always)]
            pub const fn make(it: u16) -> EchoId {
                return EchoIdItems::or_panic(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u16 {
                return self.0;
            }
            #[inline(always)]
            pub const fn try_make(it: u16) -> Result<Self, u16> {
                return Ok(EchoIdItems::or_panic(it));
            }
        }
        impl EchoIdItems {
            #[must_use]
            #[inline(always)]
            pub(self) const fn or_panic(it: u16) -> EchoId {
                return EchoId(it);
            }
        }
        impl typekin::proof::IntKin for EchoId {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain = typekin::proof::IntDomain::of_unsigned(u16::BITS)
                    .with_extremes(Self(u16::MIN), Self(u16::MAX))
                    .with_domain_dsl("_")
                    .with_declaration(533457084692602290u64);
                unsafe { domain.vouched() }
            };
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
        impl typekin::facet::Typekin for EchoId {
            type Raw = u16;
            type Error = u16;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str = "EchoId: value rejected";
            const FAILURE_RESULT: &'static str =
                "EchoId: operation result rejected";
            const FAILURE_MAP: &'static str = "EchoId: map result rejected";
            const FAILURE_OVERFLOW: &'static str =
                "EchoId: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "EchoId: division by zero";
            const FAILURE_SYNTAX: &'static str = "EchoId: text not a u16";
            #[inline(always)]
            fn try_construct(it: u16) -> Result<Self, u16> {
                return Ok(EchoIdItems::or_panic(it));
            }
            #[inline(always)]
            fn raw(self) -> u16 {
                return self.0;
            }
        }
        impl typekin::facet::Construct for EchoId {
            #[inline(always)]
            fn construct(it: u16) -> Self {
                return EchoIdItems::or_panic(it);
            }
        }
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
    pub struct HeaderWordsItems;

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
        const fn store(raw: u8) -> Option<Self> {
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
                    #[allow(clippy::redundant_pattern)]let value = match HeaderWords::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<HeaderWords as ::typekin::proof::IntKin> ::DOMAIN.declaration()==1249122733470799586u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("HeaderWords: literal not in 5..=15: ", ::core::stringify!($value)),),
                    };
                    value
                }
            }
        };
        ($value: expr) => {
            {
                const TYPEKIN_LIT_1155C682096456E2: HeaderWords = {
                    #[allow(clippy::redundant_pattern)]let value = match HeaderWords::try_make($value){
                        ::core::result::Result::Ok(value@_) => {
                            const _: () =  ::core::assert!(<HeaderWords as ::typekin::proof::IntKin> ::DOMAIN.declaration()==1249122733470799586u64);
                            value
                        }::core::result::Result::Err(_) =>  ::core::panic!("{}", ::core::concat!("HeaderWords: literal not in 5..=15: ", ::core::stringify!($value)),),
                    };
                    value
                };
                TYPEKIN_LIT_1155C682096456E2
            }
        };
    }
    #[allow(unused_imports)]
    pub(crate) use header_words;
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
        typekin::facet::assert_layout::<HeaderWords, u8>();
        pub struct Token;

        impl typekin::facet::Grant<(Token, Self)> for HeaderWords {
            type Rights =
                typekin::facet::Rights<true, true, false, false, false>;
        }
        impl HeaderWords {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(it: T) -> HeaderWords
            where
                T: typekin::facet::Make<HeaderWords, Token>,
            {
                return <T as typekin::facet::Make<HeaderWords, Token>>::make(
                    it,
                );
            }
            #[inline(always)]
            pub fn try_of<T>(it: T) -> Result<HeaderWords, u8>
            where
                T: typekin::facet::TryMake<HeaderWords, Token, Rejection = u8>,
            {
                return<T as typekin::facet::TryMake<HeaderWords, Token> > ::try_make(it);
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> u8 {
                return self.0 as u8;
            }
            #[inline(always)]
            pub const fn try_make(it: u8) -> Result<Self, u8> {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) = HeaderWordsStorage::store(it) {
                        return Ok(Self(value));
                    }
                }
                return Err(it);
            }
        }
        impl HeaderWordsItems {
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: u8) -> bool {
                return (value >= 5) & (value <= 15);
            }
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) fn or_panic(it: u8) -> HeaderWords {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) = HeaderWordsStorage::store(it) {
                        return HeaderWords(value);
                    }
                }
                core::panic!("HeaderWords: value not in 5..=15")
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub(self) const fn proven(raw: u8) -> HeaderWords {
                debug_assert!(
                    self::HeaderWordsItems::is_valid(raw),
                    "typekin closure proof violated",
                );
                return HeaderWords(match HeaderWordsStorage::store(raw) {
                    Some(value) => value,
                    None => {
                        core::panic!(
                            "HeaderWords: value outside the stored range"
                        )
                    }
                });
            }
        }
        impl typekin::proof::IntKin for HeaderWords {
            const DOMAIN: typekin::proof::IntDomain<Self> = {
                let domain =  typekin::proof::IntDomain::of_unsigned(u8::BITS).with_form(typekin::proof::IntForm::new(&[typekin::proof::IntPiece::new(5, 15)])).with_table(&const {
                    let mut table = [false;
                    256];
                    let mut index = 0;
                    while index<256 {
                        let value: u8 = index as u8;
                        table[index] = HeaderWordsItems::is_valid(value);
                        index+=1;
                    }
                    table
                }).with_extremes(Self(match HeaderWordsStorage::store(5){
                    Some(value) => value,
                    None => {
                        core::panic!("HeaderWords: value outside the stored range")
                    }
                }), Self(match HeaderWordsStorage::store(15){
                    Some(value) => value,
                    None => {
                        core::panic!("HeaderWords: value outside the stored range")
                    }
                })).with_domain_dsl("5..=15").with_declaration(1249122733470799586u64);
                unsafe { domain.vouched() }
            };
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
        impl typekin::facet::Typekin for HeaderWords {
            type Raw = u8;
            type Error = u8;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "HeaderWords: value not in 5..=15";
            const FAILURE_RESULT: &'static str =
                "HeaderWords: operation result not in 5..=15";
            const FAILURE_MAP: &'static str =
                "HeaderWords: map result not in 5..=15";
            const FAILURE_OVERFLOW: &'static str =
                "HeaderWords: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "HeaderWords: division by zero";
            const FAILURE_SYNTAX: &'static str = "HeaderWords: text not a u8";
            #[inline(always)]
            fn try_construct(it: u8) -> Result<Self, u8> {
                if (it >= 5) & (it <= 15) {
                    if let Some(value) = HeaderWordsStorage::store(it) {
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
