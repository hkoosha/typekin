use std::net::SocketAddr;

fn nonzero_port(value: &str) -> bool {
    return !value.ends_with(":0");
}

#[doc(hidden)]
mod __bind_address {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct BindAddress(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`BindAddress`] could not be built."]
    pub enum BindAddressError {
        #[doc = " The text does not parse: the `FromStr` error."]
        Parse(<SocketAddr as core::str::FromStr>::Err),
        #[doc = " A callback without a reason rejected the text."]
        Invalid,
    }
    impl BindAddressError {
        #[doc = r" What failed, naming the type and the part of its"]
        #[doc = r" validation that rejected the text."]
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
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Parse(__inner @ _) => __formatter
                    .debug_tuple("Parse")
                    .field(&format_args!("{}", __inner))
                    .finish(),
                Self::Invalid => __formatter.write_str("Invalid"),
            };
        }
    }
    impl core::fmt::Display for BindAddressError {
        #[inline(always)]
        fn fmt(
            &self,
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Parse(__inner) => {
                    __formatter
                        .write_str("BindAddress: text not a SocketAddr: ")?;
                    write!(__formatter, "{}", __inner)
                }
                Self::Invalid => __formatter
                    .write_str("BindAddress: value rejected by nonzero_port"),
            };
        }
    }
    impl core::error::Error for BindAddressError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl BindAddress {
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            fn __typekin_check(__value: &str) -> Result<(), BindAddressError> {
                if let Err(__error @ _) =
                    <SocketAddr as core::str::FromStr>::from_str(__value)
                {
                    return Err(BindAddressError::Parse(__error));
                }
                if !{
                    #[allow(unused_imports)]
                    use super::*;
                    nonzero_port
                }(__value)
                {
                    return Err(BindAddressError::Invalid);
                }
                return Ok(());
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, BindAddressError> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error @ _) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(
                __value: &str
            ) -> Result<Self, BindAddressError> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error @ _) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, BindAddressError>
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
        impl BindAddress {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, BindAddressError> {
                let mut __value = self.0;
                __value.push(__character);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                __text: &str,
            ) -> Result<Self, BindAddressError> {
                let mut __value = self.0;
                __value.push_str(__text);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, BindAddressError> {
                let mut __value = self.0;
                __value.insert(__index, __character);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert_str(
                self,
                __index: usize,
                __text: &str,
            ) -> Result<Self, BindAddressError> {
                let mut __value = self.0;
                __value.insert_str(__index, __text);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_replace_range<__R>(
                self,
                __range: __R,
                __text: &str,
            ) -> Result<Self, BindAddressError>
            where
                __R: core::ops::RangeBounds<usize>,
            {
                let mut __value = self.0;
                __value.replace_range(__range, __text);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_truncate(
                self,
                __length: usize,
            ) -> Result<Self, BindAddressError> {
                let mut __value = self.0;
                __value.truncate(__length);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, BindAddressError> {
                let mut __value = self.0;
                __value.clear();
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                __predicate: __F,
            ) -> Result<Self, BindAddressError>
            where
                __F: FnMut(char) -> bool,
            {
                let mut __value = self.0;
                __value.retain(__predicate);
                return Self::try_make(__value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_remove(
                self,
                __index: usize,
            ) -> Result<(Self, char), BindAddressError> {
                let mut __value = self.0;
                let __removed = __value.remove(__index);
                return match Self::try_make(__value) {
                    Ok(__value @ _) => Ok((__value, __removed)),
                    Err(__error @ _) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_pop(
                self
            ) -> Result<(Self, Option<char>), BindAddressError> {
                let mut __value = self.0;
                let __popped = __value.pop();
                return match Self::try_make(__value) {
                    Ok(__value @ _) => Ok((__value, __popped)),
                    Err(__error @ _) => Err(__error),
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
                __text: &str,
            ) -> Self {
                return match self.map(|__value| __value.push_str(__text)) {
                    Ok(__value @ _) => __value,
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
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("BindAddress")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for BindAddress {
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
        impl PartialEq for BindAddress {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl PartialEq<str> for BindAddress {
            #[inline(always)]
            fn eq(
                &self,
                __that: &str,
            ) -> bool {
                return self.0.as_str() == __that;
            }
        }
        impl PartialEq<&str> for BindAddress {
            #[inline(always)]
            fn eq(
                &self,
                __that: &&str,
            ) -> bool {
                return self.0.as_str() == *__that;
            }
        }
        impl Eq for BindAddress {}
        impl PartialOrd for BindAddress {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for BindAddress {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<BindAddress> for String {
            #[inline(always)]
            fn from(__value: BindAddress) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for BindAddress {
            type Err = BindAddressError;
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, BindAddressError> {
                return match Self::__typekin_check(__text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__text))),
                    Err(__error @ _) => Err(__error),
                };
            }
        }
        impl TryFrom<&str> for BindAddress {
            type Error = BindAddressError;
            #[inline(always)]
            fn try_from(__value: &str) -> Result<Self, BindAddressError> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error @ _) => Err(__error),
                };
            }
        }
        impl TryFrom<String> for BindAddress {
            type Error = BindAddressError;
            #[inline(always)]
            fn try_from(__value: String) -> Result<Self, BindAddressError> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error @ _) => Err(__error),
                };
            }
        }
        impl core::fmt::Display for BindAddress {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        impl BindAddress {
            #[doc = r" The text parsed as the type of `parsed`, again."]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn parsed(&self) -> SocketAddr {
                return match <SocketAddr as core::str::FromStr>::from_str(
                    self.0.as_str(),
                ) {
                    Ok(__value @ _) => __value,
                    Err(_) => {
                        core::panic!("typekin parsed text invariant violated")
                    }
                };
            }
        }
        impl BindAddress {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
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
pub use __bind_address::BindAddress;
#[allow(unused_imports)]
pub use __bind_address::BindAddressError;

fn main() {
    let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();
    let address: SocketAddr = bind.parsed();
    println!("parsed: {address}");

    let garbled = BindAddress::try_from_str("localhost").unwrap_err();
    println!("{garbled}");

    let unbound = BindAddress::try_from_str("127.0.0.1:0").unwrap_err();
    println!("{unbound}");
}
