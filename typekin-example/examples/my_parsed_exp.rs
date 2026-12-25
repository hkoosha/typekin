// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
use std::net::SocketAddr;

fn nonzero_port(value: &str) -> bool {
    return !value.ends_with(":0");
}

#[doc(hidden)]
mod bind_address {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct BindAddress(String);

    #[doc = " Why a [`BindAddress`] could not be built."]
    pub enum BindAddressError {
        Parse(<std::net::SocketAddr as core::str::FromStr>::Err),
        NonzeroPort,
    }
    impl BindAddressError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Parse { .. } => "BindAddress: text not a SocketAddr",
                Self::NonzeroPort { .. } => {
                    "BindAddress: value rejected by nonzero_port"
                }
            };
        }
    }
    impl core::fmt::Debug for BindAddressError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Parse(inner) => formatter
                    .debug_tuple("Parse")
                    .field(&format_args!("{}", inner))
                    .finish(),
                Self::NonzeroPort => formatter.write_str("NonzeroPort"),
            };
        }
    }
    impl core::fmt::Display for BindAddressError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Parse(inner) => {
                    formatter
                        .write_str("BindAddress: text not a SocketAddr: ")?;
                    write!(formatter, "{}", inner)
                }
                Self::NonzeroPort => formatter
                    .write_str("BindAddress: value rejected by nonzero_port"),
            };
        }
    }
    impl core::error::Error for BindAddressError {}
    #[doc(hidden)]
    pub struct BindAddressItems;

    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl BindAddressItems {
            #[inline]
            fn check(value: &str) -> Result<(), BindAddressError> {
                if let Err(error) =
                    <std::net::SocketAddr as core::str::FromStr>::from_str(
                        value,
                    )
                {
                    return Err(BindAddressError::Parse(error));
                }
                if !super::nonzero_port(value) {
                    return Err(BindAddressError::NonzeroPort);
                }
                return Ok(());
            }
        }
        impl BindAddress {
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, BindAddressError> {
                return match BindAddressItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, BindAddressError> {
                return match BindAddressItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, BindAddressError>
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
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl BindAddress {
            #[must_use]
            #[inline(always)]
            pub const fn as_str(&self) -> &str {
                return self.0.as_str();
            }
            #[must_use]
            #[inline(always)]
            pub const fn as_bytes(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.as_str().len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.as_str().is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl typekin::facet::Typekin for BindAddress {
            type Raw = String;
            type Error = BindAddressError;
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str = "BindAddress: value not a SocketAddr or rejected by nonzero_port";
            const FAILURE_RESULT: &'static str = "BindAddress: operation result not a SocketAddr or rejected by nonzero_port";
            const FAILURE_MAP: &'static str = "BindAddress: map result not a SocketAddr or rejected by nonzero_port";
            const FAILURE_OVERFLOW: &'static str =
                "BindAddress: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "BindAddress: division by zero";
            const FAILURE_SYNTAX: &'static str = "BindAddress: text not ";
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, BindAddressError> {
                let value = it;
                return match BindAddressItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl typekin::facet::Text for BindAddress {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl typekin::facet::TextString for BindAddress {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl typekin::facet::TextEdit for BindAddress {}
        impl core::ops::Add<&str> for BindAddress {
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
                            "BindAddress: text addition result not a SocketAddr or rejected by nonzero_port"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for BindAddress {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for BindAddress {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for BindAddress {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for BindAddress {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for BindAddress {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("BindAddress")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for BindAddress {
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
        impl PartialEq<str> for BindAddress {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for BindAddress {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
            }
        }
        impl From<BindAddress> for String {
            #[inline(always)]
            fn from(value: BindAddress) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for BindAddress {
            type Err = BindAddressError;
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, BindAddressError> {
                return match BindAddressItems::check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for BindAddress {
            type Error = BindAddressError;
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, BindAddressError> {
                return match BindAddressItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for BindAddress {
            type Error = BindAddressError;
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, BindAddressError> {
                return match BindAddressItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for BindAddress {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl BindAddress {
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn parsed(&self) -> std::net::SocketAddr {
                return match <std::net::SocketAddr as core::str::FromStr> ::from_str(self.0.as_str()){
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("typekin parsed text invariant violated")
                    }
                };
            }
        }
        impl typekin::proof::TextKin for BindAddress {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain:: <BindAddress> ::new(typekin::proof::TextOwner::String).with_domain_dsl("parsed = std::net::SocketAddr, domain = self::nonzero_port(_)").with_declaration(4200869479985886851u64).vouched()
            };
        }
    };
}
#[allow(unused_imports)]
pub use bind_address::BindAddress;
#[allow(unused_imports)]
pub use bind_address::BindAddressError;
const _: fn(BindAddress) -> String = BindAddress::into_inner;

fn main() {
    let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();
    let address: SocketAddr = bind.parsed();
    println!("parsed: {address}");

    let garbled = BindAddress::try_from_str("localhost").unwrap_err();
    println!("{garbled}");

    let unbound = BindAddress::try_from_str("127.0.0.1:0").unwrap_err();
    println!("{unbound}");
}
