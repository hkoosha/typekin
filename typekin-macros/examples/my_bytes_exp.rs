/// A device's 96-bit unique identifier, never all zero.
const fn not_zero(bytes: &[u8; 12]) -> bool {
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != 0 {
            return true;
        }
        index += 1;
    }
    return false;
}

#[doc(hidden)]
mod __device_uid {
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
    pub struct DeviceUid([u8; 12]);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`DeviceUid`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum DeviceUidError {
        #[doc = r" A `valid` callback rejected these bytes."]
        Invalid([u8; 12]),
    }
    impl DeviceUidError {
        #[doc = r" What failed, naming the type and what it expects."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Invalid(_) => "DeviceUid: value rejected by not_zero",
            };
        }
    }
    impl core::fmt::Display for DeviceUidError {
        #[inline(always)]
        fn fmt(
            &self,
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(__bytes) => {
                    __formatter
                        .write_str("DeviceUid: value rejected by not_zero: ")?;
                    {
                        for __byte in __bytes {
                            write!(__formatter, "{:02x}", __byte)?;
                        }
                        Ok(())
                    }
                }
            };
        }
    }
    impl core::error::Error for DeviceUidError {}
    #[doc = " Why a text is not a [`DeviceUid`]."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum DeviceUidParseError {
        #[doc = " The text has this many characters, all hex digits, not 24."]
        Length(usize),
        #[doc = r" This character, the first one, is not a hex digit."]
        Digit(char),
        #[doc = r" A `valid` callback rejected these bytes."]
        Invalid([u8; 12]),
    }
    impl DeviceUidParseError {
        #[doc = r" What failed, naming the type and what it expects."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Length(_) => "DeviceUid: text not 24 hex digits",
                Self::Digit(_) => "DeviceUid: character not a hex digit",
                Self::Invalid(_) => "DeviceUid: value rejected by not_zero",
            };
        }
    }
    impl core::fmt::Display for DeviceUidParseError {
        #[inline(always)]
        fn fmt(
            &self,
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Length(__count) => {
                    __formatter
                        .write_str("DeviceUid: text not 24 hex digits: ")?;
                    core::fmt::Display::fmt(__count, __formatter)
                }
                Self::Digit(__character) => {
                    __formatter
                        .write_str("DeviceUid: character not a hex digit: ")?;
                    core::fmt::Display::fmt(
                        &__character.escape_debug(),
                        __formatter,
                    )
                }
                Self::Invalid(__bytes) => {
                    __formatter
                        .write_str("DeviceUid: value rejected by not_zero: ")?;
                    {
                        for __byte in __bytes {
                            write!(__formatter, "{:02x}", __byte)?;
                        }
                        Ok(())
                    }
                }
            };
        }
    }
    impl core::error::Error for DeviceUidParseError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        #[inline]
        fn __encode(__bytes: &[u8; 12]) -> [u8; 24] {
            const DIGITS: &[u8; 16] = b"0123456789abcdef";
            let mut __text = [0u8; 24];
            for (pair, __byte) in __text.chunks_exact_mut(2).zip(__bytes) {
                pair[0] = DIGITS[usize::from(__byte >> 4)];
                pair[1] = DIGITS[usize::from(__byte & 0x0f)];
            }
            return __text;
        }
        struct __Hex<'a>(&'a [u8; 12]);

        impl core::fmt::Display for __Hex<'_> {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __text = __encode(self.0);
                return match core::str::from_utf8(&__text) {
                    Ok(__text) => __formatter.pad(__text),
                    Err(_) => Err(core::fmt::Error),
                };
            }
        }
        impl core::fmt::Debug for __Hex<'_> {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self, __formatter);
            }
        }
        enum __Rejection {
            Length(usize),
            Digit(char),
        }
        #[inline]
        fn __decode(__text: &str) -> Result<[u8; 12], __Rejection> {
            let mut __bytes = [0u8; 12];
            let mut __count = 0usize;
            for __character in __text.chars() {
                let Some(__digit) = __character.to_digit(16)
                else {
                    return Err(__Rejection::Digit(__character));
                };
                if let Some(__byte) = __bytes.get_mut(__count / 2) {
                    *__byte = *__byte << 4 | __digit as u8;
                }
                __count += 1;
            }
            return match __count == 24 {
                true => Ok(__bytes),
                false => Err(__Rejection::Length(__count)),
            };
        }
        impl DeviceUid {
            #[inline(always)]
            pub const fn try_from_bytes(
                __bytes: [u8; 12]
            ) -> Result<Self, DeviceUidError> {
                return if not_zero(&__bytes) {
                    Ok(DeviceUid(__bytes))
                }
                else {
                    Err(DeviceUidError::Invalid(__bytes))
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn bytes(&self) -> &[u8; 12] {
                return &self.0;
            }
            #[doc = r" The bytes."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> [u8; 12] {
                return self.0;
            }
        }
        impl TryFrom<[u8; 12]> for DeviceUid {
            type Error = DeviceUidError;
            #[inline(always)]
            fn try_from(__bytes: [u8; 12]) -> Result<Self, Self::Error> {
                return Self::try_from_bytes(__bytes);
            }
        }
        impl From<DeviceUid> for [u8; 12] {
            #[inline(always)]
            fn from(__value: DeviceUid) -> Self {
                return __value.0;
            }
        }
        impl AsRef<[u8]> for DeviceUid {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return &self.0;
            }
        }
        impl core::fmt::Debug for DeviceUid {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("DeviceUid")
                    .field(&__Hex(&self.0))
                    .finish();
            }
        }
        impl core::fmt::Display for DeviceUid {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(&__Hex(&self.0), __formatter);
            }
        }
        impl core::str::FromStr for DeviceUid {
            type Err = DeviceUidParseError;
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, Self::Err> {
                let __bytes = match __decode(__text) {
                    Ok(__bytes) => __bytes,
                    Err(__Rejection::Length(__count)) => {
                        return Err(DeviceUidParseError::Length(__count));
                    }
                    Err(__Rejection::Digit(__character)) => {
                        return Err(DeviceUidParseError::Digit(__character));
                    }
                };
                return if not_zero(&__bytes) {
                    Ok(DeviceUid(__bytes))
                }
                else {
                    Err(DeviceUidParseError::Invalid(__bytes))
                };
            }
        }
        impl serde::Serialize for DeviceUid {
            #[inline(always)]
            fn serialize<__S>(
                &self,
                __serializer: __S,
            ) -> Result<__S::Ok, __S::Error>
            where
                __S: serde::Serializer,
            {
                if serde::Serializer::is_human_readable(&__serializer) {
                    let __text = __encode(&self.0);
                    return match core::str::from_utf8(&__text) {
                        Ok(__text) => serde::Serializer::serialize_str(
                            __serializer,
                            __text,
                        ),
                        Err(_) => {
                            Err(<__S::Error as serde::ser::Error>::custom(
                                "typekin hex encoding violated",
                            ))
                        }
                    };
                }
                let mut __tuple =
                    serde::Serializer::serialize_tuple(__serializer, 12)?;
                for __byte in &self.0 {
                    serde::ser::SerializeTuple::serialize_element(
                        &mut __tuple,
                        __byte,
                    )?;
                }
                return serde::ser::SerializeTuple::end(__tuple);
            }
        }
        impl<'__de> serde::Deserialize<'__de> for DeviceUid {
            #[inline(always)]
            fn deserialize<__D>(__deserializer: __D) -> Result<Self, __D::Error>
            where
                __D: serde::Deserializer<'__de>,
            {
                if serde::Deserializer::is_human_readable(&__deserializer) {
                    return serde::Deserializer::deserialize_str(
                        __deserializer,
                        __HexVisitor,
                    );
                }
                return serde::Deserializer::deserialize_tuple(
                    __deserializer,
                    12,
                    __BytesVisitor,
                );
            }
        }
        struct __HexVisitor;

        impl<'__de> serde::de::Visitor<'__de> for __HexVisitor {
            type Value = DeviceUid;
            #[inline(always)]
            fn expecting(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter.write_str("24 hex digits");
            }
            #[inline(always)]
            fn visit_str<__E>(
                self,
                __text: &str,
            ) -> Result<DeviceUid, __E>
            where
                __E: serde::de::Error,
            {
                let __bytes = match __decode(__text) {
                    Ok(__bytes) => __bytes,
                    Err(__Rejection::Length(__count)) => {
                        return Err(<__E as serde::de::Error>::custom(
                            format_args!(
                                "{}{}",
                                "DeviceUid: text not 24 hex digits: ", __count
                            ),
                        ));
                    }
                    Err(__Rejection::Digit(__character)) => {
                        return Err(<__E as serde::de::Error>::custom(
                            format_args!(
                                "{}{}",
                                "DeviceUid: character not a hex digit: ",
                                __character.escape_debug()
                            ),
                        ));
                    }
                };
                return if not_zero(&__bytes) {
                    Ok(DeviceUid(__bytes))
                }
                else {
                    Err(<__E as serde::de::Error>::custom(format_args!(
                        "{}{}",
                        "DeviceUid: value rejected by not_zero: ", __text
                    )))
                };
            }
        }
        struct __BytesVisitor;

        impl<'__de> serde::de::Visitor<'__de> for __BytesVisitor {
            type Value = DeviceUid;
            #[inline(always)]
            fn expecting(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter.write_str("12 bytes");
            }
            #[inline(always)]
            fn visit_seq<__A>(
                self,
                mut __sequence: __A,
            ) -> Result<DeviceUid, __A::Error>
            where
                __A: serde::de::SeqAccess<'__de>,
            {
                let mut __bytes = [0u8; 12];
                for (__index, __byte) in __bytes.iter_mut().enumerate() {
                    *__byte = match serde::de::SeqAccess::next_element::<u8>(
                        &mut __sequence,
                    )? {
                        Some(__byte) => __byte,
                        None => {
                            return Err(<__A::Error as serde::de::Error> ::invalid_length(__index, &self),);
                        }
                    };
                }
                return __admit(__bytes);
            }
            #[inline(always)]
            fn visit_bytes<__E>(
                self,
                __value: &[u8],
            ) -> Result<DeviceUid, __E>
            where
                __E: serde::de::Error,
            {
                return match <[u8; 12] as TryFrom<&[u8]>>::try_from(__value) {
                    Ok(__bytes) => __admit(__bytes),
                    Err(_) => Err(<__E as serde::de::Error>::invalid_length(
                        __value.len(),
                        &self,
                    )),
                };
            }
        }
        #[inline(always)]
        fn __admit<__E>(__bytes: [u8; 12]) -> Result<DeviceUid, __E>
        where
            __E: serde::de::Error,
        {
            return if not_zero(&__bytes) {
                Ok(DeviceUid(__bytes))
            }
            else {
                Err(<__E as serde::de::Error>::custom(format_args!(
                    "{}{}",
                    "DeviceUid: value rejected by not_zero: ",
                    __Hex(&__bytes)
                )))
            };
        }
    };
}
#[allow(unused_imports)]
pub use __device_uid::DeviceUid;
#[allow(unused_imports)]
pub use __device_uid::DeviceUidError;
#[allow(unused_imports)]
pub use __device_uid::DeviceUidParseError;

#[doc(hidden)]
mod __mac {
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
    #[doc = " A MAC-like address, written in upper case."]
    pub struct Mac([u8; 6]);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        #[inline]
        fn __encode(__bytes: &[u8; 6]) -> [u8; 12] {
            const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
            let mut __text = [0u8; 12];
            for (pair, __byte) in __text.chunks_exact_mut(2).zip(__bytes) {
                pair[0] = DIGITS[usize::from(__byte >> 4)];
                pair[1] = DIGITS[usize::from(__byte & 0x0f)];
            }
            return __text;
        }
        struct __Hex<'a>(&'a [u8; 6]);

        impl core::fmt::Display for __Hex<'_> {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let __text = __encode(self.0);
                return match core::str::from_utf8(&__text) {
                    Ok(__text) => __formatter.pad(__text),
                    Err(_) => Err(core::fmt::Error),
                };
            }
        }
        impl core::fmt::Debug for __Hex<'_> {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self, __formatter);
            }
        }
        enum __Rejection {
            Length(usize),
            Digit(char),
        }
        #[inline]
        fn __decode(__text: &str) -> Result<[u8; 6], __Rejection> {
            let mut __bytes = [0u8; 6];
            let mut __count = 0usize;
            for __character in __text.chars() {
                let Some(__digit) = __character.to_digit(16)
                else {
                    return Err(__Rejection::Digit(__character));
                };
                if let Some(__byte) = __bytes.get_mut(__count / 2) {
                    *__byte = *__byte << 4 | __digit as u8;
                }
                __count += 1;
            }
            return match __count == 12 {
                true => Ok(__bytes),
                false => Err(__Rejection::Length(__count)),
            };
        }
        impl Mac {
            #[must_use]
            #[inline(always)]
            pub const fn from_bytes(__bytes: [u8; 6]) -> Self {
                return Self(__bytes);
            }
            #[must_use]
            #[inline(always)]
            pub const fn bytes(&self) -> &[u8; 6] {
                return &self.0;
            }
            #[doc = r" The bytes."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> [u8; 6] {
                return self.0;
            }
        }
        impl From<[u8; 6]> for Mac {
            #[inline(always)]
            fn from(__bytes: [u8; 6]) -> Self {
                return Self(__bytes);
            }
        }
        impl From<Mac> for [u8; 6] {
            #[inline(always)]
            fn from(__value: Mac) -> Self {
                return __value.0;
            }
        }
        impl AsRef<[u8]> for Mac {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return &self.0;
            }
        }
        impl core::fmt::Debug for Mac {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("Mac")
                    .field(&__Hex(&self.0))
                    .finish();
            }
        }
        impl core::fmt::Display for Mac {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(&__Hex(&self.0), __formatter);
            }
        }
        impl core::str::FromStr for Mac {
            type Err = ();
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, Self::Err> {
                let __bytes = match __decode(__text) {
                    Ok(__bytes) => __bytes,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Mac(__bytes));
            }
        }
    };
}
#[allow(unused_imports)]
pub use __mac::Mac;

const GATEWAY: Mac = Mac::from_bytes([
    0x00,
    0x1b,
    0x44,
    0x11,
    0x3a,
    0xb7,
]);

fn main() {
    let raw = [
        0x00,
        0xa1,
        0x02,
        0x03,
        0x04,
        0x05,
        0x06,
        0x07,
        0x08,
        0x09,
        0x0a,
        0xff,
    ];
    let uid = DeviceUid::try_from_bytes(raw).unwrap();
    assert_eq!(uid.to_string().len(), 24);
    println!("{uid} {uid:?}");

    let back: DeviceUid = "00A102030405060708090AFF".parse().unwrap();
    assert_eq!(back, uid);
    assert_eq!(back.bytes(), &raw);

    let short = "00a1".parse::<DeviceUid>().unwrap_err();
    println!("{short}");
    let digit = "00a102030405060708090afg".parse::<DeviceUid>().unwrap_err();
    println!("{digit}");
    let zero = DeviceUid::try_from_bytes([0; 12]).unwrap_err();
    println!("{zero}");

    println!("{GATEWAY} {:>14}|", Mac::from_bytes([0xff; 6]));
    let octets: [u8; 6] = GATEWAY.into();
    assert_eq!(octets[5], 0xb7);
}
