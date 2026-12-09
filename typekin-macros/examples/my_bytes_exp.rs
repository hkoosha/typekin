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
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Invalid(bytes) => {
                    formatter
                        .write_str("DeviceUid: value rejected by not_zero: ")?;
                    {
                        for byte in bytes {
                            write!(formatter, "{:02x}", byte)?;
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
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Length(count) => {
                    formatter
                        .write_str("DeviceUid: text not 24 hex digits: ")?;
                    core::fmt::Display::fmt(count, formatter)
                }
                Self::Digit(character) => {
                    formatter
                        .write_str("DeviceUid: character not a hex digit: ")?;
                    core::fmt::Display::fmt(character, formatter)
                }
                Self::Invalid(bytes) => {
                    formatter
                        .write_str("DeviceUid: value rejected by not_zero: ")?;
                    {
                        for byte in bytes {
                            write!(formatter, "{:02x}", byte)?;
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
        fn encode(bytes: &[u8; 12]) -> [u8; 24] {
            const DIGITS: &[u8; 16] = b"0123456789abcdef";
            let mut text = [0u8; 24];
            for (pair, byte) in text.chunks_exact_mut(2).zip(bytes) {
                pair[0] = DIGITS[usize::from(byte >> 4)];
                pair[1] = DIGITS[usize::from(byte & 0x0f)];
            }
            return text;
        }
        struct Hex<'a>(&'a [u8; 12]);

        impl core::fmt::Display for Hex<'_> {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let text = encode(self.0);
                return match core::str::from_utf8(&text) {
                    Ok(text) => formatter.pad(text),
                    Err(_) => Err(core::fmt::Error),
                };
            }
        }
        impl core::fmt::Debug for Hex<'_> {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self, formatter);
            }
        }
        enum Rejection {
            Length(usize),
            Digit(char),
        }
        #[inline]
        fn decode(text: &str) -> Result<[u8; 12], Rejection> {
            let mut bytes = [0u8; 12];
            let mut count = 0usize;
            for character in text.chars() {
                let Some(digit) = character.to_digit(16)
                else {
                    return Err(Rejection::Digit(character));
                };
                if let Some(byte) = bytes.get_mut(count / 2) {
                    *byte = *byte << 4 | digit as u8;
                }
                count += 1;
            }
            return match count == 24 {
                true => Ok(bytes),
                false => Err(Rejection::Length(count)),
            };
        }
        impl DeviceUid {
            #[inline(always)]
            pub const fn try_from_bytes(
                bytes: [u8; 12]
            ) -> Result<Self, DeviceUidError> {
                return if not_zero(&bytes) {
                    Ok(DeviceUid(bytes))
                }
                else {
                    Err(DeviceUidError::Invalid(bytes))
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
            fn try_from(bytes: [u8; 12]) -> Result<Self, Self::Error> {
                return Self::try_from_bytes(bytes);
            }
        }
        impl From<DeviceUid> for [u8; 12] {
            #[inline(always)]
            fn from(value: DeviceUid) -> Self {
                return value.0;
            }
        }
        impl AsRef<[u8]> for DeviceUid {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return &self.0;
            }
        }
        impl core::fmt::Debug for DeviceUid {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("DeviceUid")
                    .field(&Hex(&self.0))
                    .finish();
            }
        }
        impl core::fmt::Display for DeviceUid {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(&Hex(&self.0), formatter);
            }
        }
        impl core::str::FromStr for DeviceUid {
            type Err = DeviceUidParseError;
            #[inline]
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let bytes = match decode(text) {
                    Ok(bytes) => bytes,
                    Err(Rejection::Length(count)) => {
                        return Err(DeviceUidParseError::Length(count));
                    }
                    Err(Rejection::Digit(character)) => {
                        return Err(DeviceUidParseError::Digit(character));
                    }
                };
                return if not_zero(&bytes) {
                    Ok(DeviceUid(bytes))
                }
                else {
                    Err(DeviceUidParseError::Invalid(bytes))
                };
            }
        }
        impl serde::Serialize for DeviceUid {
            #[inline(always)]
            fn serialize<S>(
                &self,
                serializer: S,
            ) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                if serde::Serializer::is_human_readable(&serializer) {
                    let text = encode(&self.0);
                    return match core::str::from_utf8(&text) {
                        Ok(text) => {
                            serde::Serializer::serialize_str(serializer, text)
                        }
                        Err(_) => Err(<S::Error as serde::ser::Error>::custom(
                            "typekin hex encoding violated",
                        )),
                    };
                }
                let mut tuple =
                    serde::Serializer::serialize_tuple(serializer, 12)?;
                for byte in &self.0 {
                    serde::ser::SerializeTuple::serialize_element(
                        &mut tuple,
                        byte,
                    )?;
                }
                return serde::ser::SerializeTuple::end(tuple);
            }
        }
        impl<'de> serde::Deserialize<'de> for DeviceUid {
            #[inline(always)]
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                if serde::Deserializer::is_human_readable(&deserializer) {
                    return serde::Deserializer::deserialize_str(
                        deserializer,
                        HexVisitor,
                    );
                }
                return serde::Deserializer::deserialize_tuple(
                    deserializer,
                    12,
                    BytesVisitor,
                );
            }
        }
        struct HexVisitor;

        impl<'de> serde::de::Visitor<'de> for HexVisitor {
            type Value = DeviceUid;
            #[inline(always)]
            fn expecting(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter.write_str("24 hex digits");
            }
            #[inline(always)]
            fn visit_str<E>(
                self,
                text: &str,
            ) -> Result<DeviceUid, E>
            where
                E: serde::de::Error,
            {
                let bytes = match decode(text) {
                    Ok(bytes) => bytes,
                    Err(Rejection::Length(count)) => {
                        return Err(<E as serde::de::Error>::custom(
                            format_args!(
                                "{}{}",
                                "DeviceUid: text not 24 hex digits: ", count
                            ),
                        ));
                    }
                    Err(Rejection::Digit(character)) => {
                        return Err(<E as serde::de::Error>::custom(
                            format_args!(
                                "{}{}",
                                "DeviceUid: character not a hex digit: ",
                                character
                            ),
                        ));
                    }
                };
                return if not_zero(&bytes) {
                    Ok(DeviceUid(bytes))
                }
                else {
                    Err(<E as serde::de::Error>::custom(format_args!(
                        "{}{}",
                        "DeviceUid: value rejected by not_zero: ", text
                    )))
                };
            }
        }
        struct BytesVisitor;

        impl<'de> serde::de::Visitor<'de> for BytesVisitor {
            type Value = DeviceUid;
            #[inline(always)]
            fn expecting(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter.write_str("12 bytes");
            }
            #[inline(always)]
            fn visit_seq<A>(
                self,
                mut sequence: A,
            ) -> Result<DeviceUid, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                let mut bytes = [0u8; 12];
                for (index, byte) in bytes.iter_mut().enumerate() {
                    *byte = match serde::de::SeqAccess::next_element::<u8>(
                        &mut sequence,
                    )? {
                        Some(byte) => byte,
                        None => {
                            return Err(
                                <A::Error as serde::de::Error>::invalid_length(
                                    index,
                                    &self,
                                ),
                            );
                        }
                    };
                }
                return admit(bytes);
            }
            #[inline(always)]
            fn visit_bytes<E>(
                self,
                value: &[u8],
            ) -> Result<DeviceUid, E>
            where
                E: serde::de::Error,
            {
                return match <[u8; 12] as TryFrom<&[u8]>>::try_from(value) {
                    Ok(bytes) => admit(bytes),
                    Err(_) => Err(<E as serde::de::Error>::invalid_length(
                        value.len(),
                        &self,
                    )),
                };
            }
        }
        #[inline(always)]
        fn admit<E>(bytes: [u8; 12]) -> Result<DeviceUid, E>
        where
            E: serde::de::Error,
        {
            return if not_zero(&bytes) {
                Ok(DeviceUid(bytes))
            }
            else {
                Err(<E as serde::de::Error>::custom(format_args!(
                    "{}{}",
                    "DeviceUid: value rejected by not_zero: ",
                    Hex(&bytes)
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
        fn encode(bytes: &[u8; 6]) -> [u8; 12] {
            const DIGITS: &[u8; 16] = b"0123456789ABCDEF";
            let mut text = [0u8; 12];
            for (pair, byte) in text.chunks_exact_mut(2).zip(bytes) {
                pair[0] = DIGITS[usize::from(byte >> 4)];
                pair[1] = DIGITS[usize::from(byte & 0x0f)];
            }
            return text;
        }
        struct Hex<'a>(&'a [u8; 6]);

        impl core::fmt::Display for Hex<'_> {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                let text = encode(self.0);
                return match core::str::from_utf8(&text) {
                    Ok(text) => formatter.pad(text),
                    Err(_) => Err(core::fmt::Error),
                };
            }
        }
        impl core::fmt::Debug for Hex<'_> {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self, formatter);
            }
        }
        enum Rejection {
            Length(usize),
            Digit(char),
        }
        #[inline]
        fn decode(text: &str) -> Result<[u8; 6], Rejection> {
            let mut bytes = [0u8; 6];
            let mut count = 0usize;
            for character in text.chars() {
                let Some(digit) = character.to_digit(16)
                else {
                    return Err(Rejection::Digit(character));
                };
                if let Some(byte) = bytes.get_mut(count / 2) {
                    *byte = *byte << 4 | digit as u8;
                }
                count += 1;
            }
            return match count == 12 {
                true => Ok(bytes),
                false => Err(Rejection::Length(count)),
            };
        }
        impl Mac {
            #[must_use]
            #[inline(always)]
            pub const fn from_bytes(bytes: [u8; 6]) -> Self {
                return Self(bytes);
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
            fn from(bytes: [u8; 6]) -> Self {
                return Self(bytes);
            }
        }
        impl From<Mac> for [u8; 6] {
            #[inline(always)]
            fn from(value: Mac) -> Self {
                return value.0;
            }
        }
        impl AsRef<[u8]> for Mac {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return &self.0;
            }
        }
        impl core::fmt::Debug for Mac {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Mac")
                    .field(&Hex(&self.0))
                    .finish();
            }
        }
        impl core::fmt::Display for Mac {
            #[inline]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(&Hex(&self.0), formatter);
            }
        }
        impl core::str::FromStr for Mac {
            type Err = ();
            #[inline]
            fn from_str(text: &str) -> Result<Self, Self::Err> {
                let bytes = match decode(text) {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        return Err(());
                    }
                };
                return Ok(Mac(bytes));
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
