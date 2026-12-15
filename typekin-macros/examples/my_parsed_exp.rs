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
    #[derive(::core::clone::Clone)]
    pub struct BindAddress(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`BindAddress`] could not be built."]
    pub enum BindAddressError {
        Parse(<SocketAddr as core::str::FromStr>::Err),
        Invalid,
    }
    impl BindAddressError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Parse { .. } => "BindAddress: text not a SocketAddr",
                Self::Invalid { .. } => {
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
                Self::Parse(inner @ _) => formatter
                    .debug_tuple("Parse")
                    .field(&format_args!("{}", inner))
                    .finish(),
                Self::Invalid => formatter.write_str("Invalid"),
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
                Self::Invalid => formatter
                    .write_str("BindAddress: value rejected by nonzero_port"),
            };
        }
    }
    impl core::error::Error for BindAddressError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl BindAddress {
            #[inline]
            fn typekin_check(value: &str) -> Result<(), BindAddressError> {
                if let Err(error @ _) =
                    <SocketAddr as core::str::FromStr>::from_str(value)
                {
                    return Err(BindAddressError::Parse(error));
                }
                if !{
                    #[allow(unused_imports)]
                    use super::*;
                    nonzero_port
                }(value)
                {
                    return Err(BindAddressError::Invalid);
                }
                return Ok(());
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, BindAddressError> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error @ _) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, BindAddressError> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error @ _) => Err(error),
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
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, BindAddressError> {
                let mut value = self.0;
                value.push(character);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, BindAddressError> {
                let mut value = self.0;
                value.push_str(text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                index: usize,
                character: char,
            ) -> Result<Self, BindAddressError> {
                let mut value = self.0;
                value.insert(index, character);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert_str(
                self,
                index: usize,
                text: &str,
            ) -> Result<Self, BindAddressError> {
                let mut value = self.0;
                value.insert_str(index, text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_replace_range<R>(
                self,
                range: R,
                text: &str,
            ) -> Result<Self, BindAddressError>
            where
                R: core::ops::RangeBounds<usize>,
            {
                let mut value = self.0;
                value.replace_range(range, text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_truncate(
                self,
                length: usize,
            ) -> Result<Self, BindAddressError> {
                let mut value = self.0;
                value.truncate(length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, BindAddressError> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<F>(
                self,
                predicate: F,
            ) -> Result<Self, BindAddressError>
            where
                F: FnMut(char) -> bool,
            {
                let mut value = self.0;
                value.retain(predicate);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_remove(
                self,
                index: usize,
            ) -> Result<(Self, char), BindAddressError> {
                let mut value = self.0;
                let removed = value.remove(index);
                return match Self::try_make(value) {
                    Ok(value @ _) => Ok((value, removed)),
                    Err(error @ _) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_pop(
                self
            ) -> Result<(Self, Option<char>), BindAddressError> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value @ _) => Ok((value, popped)),
                    Err(error @ _) => Err(error),
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn into_bytes(self) -> Vec<u8> {
                return self.0.into_bytes();
            }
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
        impl core::ops::Add<&str> for BindAddress {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match self.map(|value| value.push_str(text)) {
                    Ok(value @ _) => value,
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
        impl PartialEq for BindAddress {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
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
        impl Eq for BindAddress {}
        impl PartialOrd for BindAddress {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for BindAddress {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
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
                return match Self::typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error @ _) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for BindAddress {
            type Error = BindAddressError;
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, BindAddressError> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error @ _) => Err(error),
                };
            }
        }
        impl TryFrom<String> for BindAddress {
            type Error = BindAddressError;
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, BindAddressError> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error @ _) => Err(error),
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
            pub fn parsed(&self) -> SocketAddr {
                return match <SocketAddr as core::str::FromStr>::from_str(
                    self.0.as_str(),
                ) {
                    Ok(value @ _) => value,
                    Err(_) => {
                        core::panic!("typekin parsed text invariant violated")
                    }
                };
            }
        }
        impl BindAddress {
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            pub const TEXT_OWNER: u8 = 0u8;
        }
        impl typekin::proof::Published for BindAddress {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for BindAddress {}
    };
}
#[allow(unused_imports)]
pub use bind_address::BindAddress;
#[allow(unused_imports)]
pub use bind_address::BindAddressError;

fn main() {
    let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();
    let address: SocketAddr = bind.parsed();
    println!("parsed: {address}");

    let garbled = BindAddress::try_from_str("localhost").unwrap_err();
    println!("{garbled}");

    let unbound = BindAddress::try_from_str("127.0.0.1:0").unwrap_err();
    println!("{unbound}");
}
