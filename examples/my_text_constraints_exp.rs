#[doc(hidden)]
mod __display_name {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct DisplayName(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " Why a [`DisplayName`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
    )]
    pub enum DisplayNameError {
        #[doc = " The byte length lies outside `len`."]
        Length {
            #[doc = r" The byte length found."]
            length: usize,
        },
        #[doc = " `chars` rejects a character: the first one, at its byte offset."]
        Chars {
            #[doc = r" The first character rejected."]
            character: char,
            #[doc = r" Its byte offset in the text."]
            offset: usize,
        },
    }
    impl DisplayNameError {
        #[doc = r" What failed, naming the type and the part of its"]
        #[doc = r" validation that rejected the text."]
        #[must_use]
        #[inline(always)]
        pub fn message(&self) -> &'static str {
            return match self {
                Self::Length { .. } => "DisplayName: length not in 3..=30",
                Self::Chars { .. } => {
                    "DisplayName: character not allowed by chars"
                }
            };
        }
    }
    impl core::fmt::Display for DisplayNameError {
        #[inline]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Length { length } => {
                    formatter
                        .write_str("DisplayName: length not in 3..=30: ")?;
                    core::fmt::Display::fmt(length, formatter)
                }
                Self::Chars { character, .. } => {
                    formatter.write_str(
                        "DisplayName: character not allowed by chars: ",
                    )?;
                    core::fmt::Display::fmt(
                        &character.escape_debug(),
                        formatter,
                    )
                }
            };
        }
    }
    impl core::error::Error for DisplayNameError {}
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl DisplayName {
            #[doc = r" The first character the character constraints reject: its"]
            #[doc = r" byte offset, the character, and the constraint (`0` chars,"]
            #[doc = r" `1` forbid, `2` case)."]
            #[inline(always)]
            const fn __typekin_rejected_character(
                value: &str
            ) -> Option<(usize, char, u8)> {
                let bytes = value.as_bytes();
                let mut offset = 0;
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if byte < 0x80 {
                        if 0x7FFFFFE87FFFFFE03FF200100000000_u128 >> byte & 1
                            == 0
                        {
                            return Some((offset, byte as char, 0));
                        }
                        offset += 1;
                    }
                    else {
                        let (code, _) = if byte < 0xE0 {
                            (
                                (byte as u32 & 0x1F) << 6
                                    | bytes[offset + 1] as u32 & 0x3F,
                                2,
                            )
                        }
                        else if byte < 0xF0 {
                            (
                                (byte as u32 & 0x0F) << 12
                                    | (bytes[offset + 1] as u32 & 0x3F) << 6
                                    | bytes[offset + 2] as u32 & 0x3F,
                                3,
                            )
                        }
                        else {
                            (
                                (byte as u32 & 0x07) << 18
                                    | (bytes[offset + 1] as u32 & 0x3F) << 12
                                    | (bytes[offset + 2] as u32 & 0x3F) << 6
                                    | bytes[offset + 3] as u32 & 0x3F,
                                4,
                            )
                        };
                        let character = match core::char::from_u32(code) {
                            Some(character) => character,
                            None => {
                                core::panic!(
                                    "typekin text decoding invariant violated"
                                )
                            }
                        };
                        return Some((offset, character, 0));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                3 <= value.len()
                    && value.len() <= 30
                    && Option::is_none(&Self::__typekin_rejected_character(
                        value,
                    ))
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, DisplayNameError> {
                if !(3 <= value.as_str().len() && value.as_str().len() <= 30) {
                    return Err(DisplayNameError::Length {
                        length: value.as_str().len(),
                    });
                }
                if let Some(found) =
                    Self::__typekin_rejected_character(value.as_str())
                {
                    return Err(DisplayNameError::Chars {
                        character: found.1,
                        offset: found.0,
                    });
                }
                return Ok(Self(value));
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, DisplayNameError> {
                return Self::try_make(String::from(value));
            }
            #[inline(always)]
            pub fn map<F>(
                self,
                function: F,
            ) -> Result<Self, DisplayNameError>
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
        }
        impl DisplayName {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, DisplayNameError> {
                let mut value = self.0;
                value.push(character);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, DisplayNameError> {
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
            ) -> Result<Self, DisplayNameError> {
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
            ) -> Result<Self, DisplayNameError> {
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
            ) -> Result<Self, DisplayNameError>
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
            ) -> Result<Self, DisplayNameError> {
                let mut value = self.0;
                value.truncate(length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, DisplayNameError> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<F>(
                self,
                predicate: F,
            ) -> Result<Self, DisplayNameError>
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
            ) -> Result<(Self, char), DisplayNameError> {
                let mut value = self.0;
                let removed = value.remove(index);
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, removed)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_pop(
                self
            ) -> Result<(Self, Option<char>), DisplayNameError> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, popped)),
                    Err(error) => Err(error),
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
                return self.0.as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl core::ops::Add<&str> for DisplayName {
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
                            "DisplayName: text addition result rejected by len, chars"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for DisplayName {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for DisplayName {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for DisplayName {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for DisplayName {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for DisplayName {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("DisplayName")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for DisplayName {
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
        impl PartialEq for DisplayName {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl Eq for DisplayName {}
        impl PartialOrd for DisplayName {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for DisplayName {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<DisplayName> for String {
            #[inline(always)]
            fn from(value: DisplayName) -> Self {
                return value.into_inner();
            }
        }
        impl core::fmt::Display for DisplayName {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl DisplayName {
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_VALUES: Option<
                &'static [&'static str],
            > = None;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LAX: bool = false;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LENGTH: (usize, usize) = (3, 30);
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_CHARS: &'static [(u32, u32)] = &[
                (0x20, 0x20),
                (0x2D, 0x2D),
                (0x30, 0x39),
                (0x41, 0x5A),
                (0x5F, 0x5F),
                (0x61, 0x7A),
            ];
        }
    };
}
#[allow(unused_imports)]
pub use __display_name::DisplayName;
#[allow(unused_imports)]
pub use __display_name::DisplayNameError;

#[doc(hidden)]
mod __tool_id {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct ToolId(String);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl ToolId {
            #[doc = r" The first character the character constraints reject: its"]
            #[doc = r" byte offset, the character, and the constraint (`0` chars,"]
            #[doc = r" `1` forbid, `2` case)."]
            #[inline(always)]
            const fn __typekin_rejected_character(
                value: &str
            ) -> Option<(usize, char, u8)> {
                let bytes = value.as_bytes();
                let mut offset = 0;
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if byte < 0x80 {
                        if 0x7FFFFFFFFFFFFFFFFFFF7FFA00000000_u128 >> byte & 1
                            == 0
                        {
                            return Some((
                                offset,
                                byte as char,
                                if matches!((byte as u32), 0x0..=0x20|0x7F..=0x10FFFF)
                                {
                                    0
                                }
                                else {
                                    1
                                },
                            ));
                        }
                        offset += 1;
                    }
                    else {
                        let (code, _) = if byte < 0xE0 {
                            (
                                (byte as u32 & 0x1F) << 6
                                    | bytes[offset + 1] as u32 & 0x3F,
                                2,
                            )
                        }
                        else if byte < 0xF0 {
                            (
                                (byte as u32 & 0x0F) << 12
                                    | (bytes[offset + 1] as u32 & 0x3F) << 6
                                    | bytes[offset + 2] as u32 & 0x3F,
                                3,
                            )
                        }
                        else {
                            (
                                (byte as u32 & 0x07) << 18
                                    | (bytes[offset + 1] as u32 & 0x3F) << 12
                                    | (bytes[offset + 2] as u32 & 0x3F) << 6
                                    | bytes[offset + 3] as u32 & 0x3F,
                                4,
                            )
                        };
                        let character = match core::char::from_u32(code) {
                            Some(character) => character,
                            None => {
                                core::panic!(
                                    "typekin text decoding invariant violated"
                                )
                            }
                        };
                        return Some((
                            offset,
                            character,
                            if matches!(code, 0x0..=0x20|0x7F..=0x10FFFF) {
                                0
                            }
                            else {
                                1
                            },
                        ));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                1 <= value.len()
                    && Option::is_none(&Self::__typekin_rejected_character(
                        value,
                    ))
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
                return Self::try_make(String::from(value));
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
        }
        impl ToolId {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.push(character);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()>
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
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.truncate(length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<F>(
                self,
                predicate: F,
            ) -> Result<Self, ()>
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
            ) -> Result<(Self, char), ()> {
                let mut value = self.0;
                let removed = value.remove(index);
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, removed)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), ()> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, popped)),
                    Err(error) => Err(error),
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
                return self.0.as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl core::ops::Add<&str> for ToolId {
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
                            "ToolId: text addition result rejected by len, chars, forbid"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for ToolId {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for ToolId {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for ToolId {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for ToolId {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for ToolId {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("ToolId")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for ToolId {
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
        impl PartialEq for ToolId {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl Eq for ToolId {}
        impl PartialOrd for ToolId {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for ToolId {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<ToolId> for String {
            #[inline(always)]
            fn from(value: ToolId) -> Self {
                return value.into_inner();
            }
        }
        impl core::fmt::Display for ToolId {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl ToolId {
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_VALUES: Option<
                &'static [&'static str],
            > = None;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LAX: bool = false;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LENGTH: (usize, usize) =
                (1, usize::MAX);
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_CHARS: &'static [(u32, u32)] = &[
                (0x21, 0x21),
                (0x23, 0x2E),
                (0x30, 0x7E),
            ];
        }
    };
}
#[allow(unused_imports)]
pub use __tool_id::ToolId;

#[doc(hidden)]
mod __field_value {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct FieldValue(String);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl FieldValue {
            #[doc = r" The first character the character constraints reject: its"]
            #[doc = r" byte offset, the character, and the constraint (`0` chars,"]
            #[doc = r" `1` forbid, `2` case)."]
            #[inline(always)]
            const fn __typekin_rejected_character(
                value: &str
            ) -> Option<(usize, char, u8)> {
                let bytes = value.as_bytes();
                let mut offset = 0;
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if byte < 0x80 {
                        if 0x7FFFFFFFF8000001FFFFFFFF00000200_u128 >> byte & 1
                            == 0
                        {
                            return Some((
                                offset,
                                byte as char,
                                if matches!((byte as u32), 0x0..=0x8|0xA..=0x1F|0x7F)
                                {
                                    1
                                }
                                else {
                                    2
                                },
                            ));
                        }
                        offset += 1;
                    }
                    else {
                        offset += 1;
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                Option::is_none(&Self::__typekin_rejected_character(value))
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
                return Self::try_make(String::from(value));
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
        }
        impl FieldValue {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.push(character);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()>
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
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.truncate(length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<F>(
                self,
                predicate: F,
            ) -> Result<Self, ()>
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
            ) -> Result<(Self, char), ()> {
                let mut value = self.0;
                let removed = value.remove(index);
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, removed)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), ()> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, popped)),
                    Err(error) => Err(error),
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
                return self.0.as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl core::ops::Add<&str> for FieldValue {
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
                            "FieldValue: text addition result rejected by forbid, case"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for FieldValue {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for FieldValue {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for FieldValue {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for FieldValue {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for FieldValue {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("FieldValue")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for FieldValue {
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
        impl PartialEq for FieldValue {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl Eq for FieldValue {}
        impl PartialOrd for FieldValue {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for FieldValue {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<FieldValue> for String {
            #[inline(always)]
            fn from(value: FieldValue) -> Self {
                return value.into_inner();
            }
        }
        impl core::fmt::Display for FieldValue {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl FieldValue {
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_VALUES: Option<
                &'static [&'static str],
            > = None;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LAX: bool = false;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LENGTH: (usize, usize) =
                (0, usize::MAX);
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_CHARS: &'static [(u32, u32)] = &[
                (0x9, 0x9),
                (0x20, 0x40),
                (0x5B, 0x7E),
                (0x80, 0x10FFFF),
            ];
        }
    };
}
#[allow(unused_imports)]
pub use __field_value::FieldValue;

#[doc(hidden)]
mod __label {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    #[doc = " Every `DisplayName` is a `Label`: its construction skips validation."]
    pub struct Label(String);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl Label {
            #[doc = r" The first character the character constraints reject: its"]
            #[doc = r" byte offset, the character, and the constraint (`0` chars,"]
            #[doc = r" `1` forbid, `2` case)."]
            #[inline(always)]
            const fn __typekin_rejected_character(
                value: &str
            ) -> Option<(usize, char, u8)> {
                let bytes = value.as_bytes();
                let mut offset = 0;
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if byte < 0x80 {
                        if 0x7FFFFFE87FFFFFE03FF600100000000_u128 >> byte & 1
                            == 0
                        {
                            return Some((offset, byte as char, 0));
                        }
                        offset += 1;
                    }
                    else {
                        let (code, _) = if byte < 0xE0 {
                            (
                                (byte as u32 & 0x1F) << 6
                                    | bytes[offset + 1] as u32 & 0x3F,
                                2,
                            )
                        }
                        else if byte < 0xF0 {
                            (
                                (byte as u32 & 0x0F) << 12
                                    | (bytes[offset + 1] as u32 & 0x3F) << 6
                                    | bytes[offset + 2] as u32 & 0x3F,
                                3,
                            )
                        }
                        else {
                            (
                                (byte as u32 & 0x07) << 18
                                    | (bytes[offset + 1] as u32 & 0x3F) << 12
                                    | (bytes[offset + 2] as u32 & 0x3F) << 6
                                    | bytes[offset + 3] as u32 & 0x3F,
                                4,
                            )
                        };
                        let character = match core::char::from_u32(code) {
                            Some(character) => character,
                            None => {
                                core::panic!(
                                    "typekin text decoding invariant violated"
                                )
                            }
                        };
                        return Some((offset, character, 0));
                    }
                }
                return None;
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                value.len() <= 64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        value,
                    ))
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
                return Self::try_make(String::from(value));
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
        }
        impl Label {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.push(character);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()>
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
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.truncate(length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<F>(
                self,
                predicate: F,
            ) -> Result<Self, ()>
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
            ) -> Result<(Self, char), ()> {
                let mut value = self.0;
                let removed = value.remove(index);
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, removed)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), ()> {
                let mut value = self.0;
                let popped = value.pop();
                return match Self::try_make(value) {
                    Ok(value) => Ok((value, popped)),
                    Err(error) => Err(error),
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
                return self.0.as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub const fn len(&self) -> usize {
                return self.0.len();
            }
            #[must_use]
            #[inline(always)]
            pub const fn is_empty(&self) -> bool {
                return self.0.is_empty();
            }
            #[must_use]
            #[inline(always)]
            pub const fn capacity(&self) -> usize {
                return self.0.capacity();
            }
        }
        impl core::ops::Add<&str> for Label {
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
                            "Label: text addition result rejected by len, chars"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for Label {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for Label {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for Label {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for Label {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for Label {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("Label")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Label {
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
        impl PartialEq for Label {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl Eq for Label {}
        impl PartialOrd for Label {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for Label {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<Label> for String {
            #[inline(always)]
            fn from(value: Label) -> Self {
                return value.into_inner();
            }
        }
        impl core::fmt::Display for Label {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        trait TextMake {
            fn make_text(self) -> Label;
        }
        impl Label {
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_IMPLIED_0: bool = {
                if <DisplayName>::__TYPEKIN_TEXT_V1_LAX {
                    core::panic!(
                        "DisplayName uses enforcement = lax and publishes no domain; remove typekin"
                    );
                }
                <DisplayName>::__TYPEKIN_TEXT_V1_LENGTH.1 <= 64 && {
                    const fn covered(
                        source: &[(u32, u32)],
                        target: &[(u32, u32)],
                    ) -> bool {
                        let mut index = 0;
                        while index < source.len() {
                            let (lo, hi) = source[index];
                            let mut inner = 0;
                            let mut found = false;
                            while inner < target.len() {
                                if target[inner].0 <= lo
                                    && hi <= target[inner].1
                                {
                                    found = true;
                                }
                                inner += 1;
                            }
                            if !found {
                                return false;
                            }
                            index += 1;
                        }
                        return true;
                    }
                    covered(
                        <DisplayName>::__TYPEKIN_TEXT_V1_CHARS,
                        &[
                            (0x20, 0x20),
                            (0x2D, 0x2E),
                            (0x30, 0x39),
                            (0x41, 0x5A),
                            (0x5F, 0x5F),
                            (0x61, 0x7A),
                        ],
                    )
                } || match <DisplayName>::__TYPEKIN_TEXT_V1_VALUES {
                    None => false,
                    Some(values) => {
                        let mut index = 0;
                        let mut every = true;
                        while index < values.len() {
                            if !(values[index].len() <= 64
                                && Option::is_none(
                                    &Self::__typekin_rejected_character(
                                        values[index],
                                    ),
                                ))
                            {
                                every = false;
                            }
                            index += 1;
                        }
                        every
                    }
                }
            };
        }
        const _: bool = Label::__TYPEKIN_TEXT_IMPLIED_0;
        impl TextMake for DisplayName {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> Label {
                let value = <DisplayName>::into_inner(self);
                if Label::__TYPEKIN_TEXT_IMPLIED_0 {
                    return Label(value);
                }
                return match Label::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "Label: friend value rejected by len, chars"
                        )
                    }
                };
            }
        }
        impl Label {
            #[allow(private_bounds)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(value: T) -> Self
            where
                T: TextMake,
            {
                return TextMake::make_text(value);
            }
        }
        impl Label {
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_VALUES: Option<
                &'static [&'static str],
            > = None;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LAX: bool = false;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LENGTH: (usize, usize) = (0, 64);
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_CHARS: &'static [(u32, u32)] = &[
                (0x20, 0x20),
                (0x2D, 0x2E),
                (0x30, 0x39),
                (0x41, 0x5A),
                (0x5F, 0x5F),
                (0x61, 0x7A),
            ];
        }
    };
}
#[allow(unused_imports)]
pub use __label::Label;

fn main() {
    let name = DisplayName::try_from_str("Ada Lovelace").unwrap();
    println!("valid: {name}");

    let short = DisplayName::try_from_str("Al").unwrap_err();
    println!("{short}");
    assert_eq!(short, DisplayNameError::Length { length: 2 });

    let sign = DisplayName::try_from_str("Ada!").unwrap_err();
    println!("{sign}");
    assert_eq!(
        sign,
        DisplayNameError::Chars {
            character: '!',
            offset: 3,
        },
    );

    let slash = ToolId::try_from_str("bin/tool");
    println!("tool id rejected: {}", slash.is_err());

    let field = FieldValue::try_from_str("a\tb").unwrap();
    println!("tab allowed: {field:?}");
    println!(
        "upper case rejected: {}",
        FieldValue::try_from_str("A").is_err()
    );

    let pushed = name.clone().try_push('?');
    println!("push revalidates: {}", pushed.is_err());

    let label = Label::of(name);
    println!("label: {label}");
}
