// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
#[doc(hidden)]
mod display_name {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct DisplayName(String);

    #[doc = " Why a [`DisplayName`] could not be built."]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
    )]
    pub enum DisplayNameError {
        Length { length: usize },
        Chars { character: char, offset: usize },
    }
    impl DisplayNameError {
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> &'static str {
            return match self {
                Self::Length { .. } => "DisplayName: length not in 3..=30",
                Self::Chars { .. } => {
                    "DisplayName: character not allowed by chars"
                }
            };
        }
    }
    impl core::fmt::Display for DisplayNameError {
        #[inline(always)]
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Length { length: length } => {
                    formatter
                        .write_str("DisplayName: length not in 3..=30: ")?;
                    core::fmt::Display::fmt(length, formatter)
                }
                Self::Chars {
                    character: character,
                    ..
                } => {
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
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct DisplayNameLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_display_name_ac86493abc635733 {
        (const $value: expr) => {
            {
                let value = DisplayName::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match DisplayName::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("DisplayName: literal rejected by len, chars: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_ac86493abc635733();
                value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match DisplayName::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("DisplayName: literal rejected by len, chars: ", ::core::stringify!($value)),),
                        };
                        proof
                    };
                };
                let value = DisplayName::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match DisplayName::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("DisplayName: literal rejected by len, chars: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_ac86493abc635733();
                value
            }
        };
    }
    #[doc = " A compile-time checked [`DisplayName`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_display_name_ac86493abc635733 as display_name;
    #[allow(clippy::multiple_bound_locations)]
    impl DisplayName {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_ac86493abc635733(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl DisplayName {
            #[inline]
            const fn typekin_rejected_character(
                value: &str,
                mut offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01";
                let bytes = value.as_bytes();
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if TABLE[byte as usize] != 0 {
                        return Some(offset);
                    }
                    offset += 1;
                }
                return None;
            }
            #[cold]
            const fn typekin_reported_character(
                value: &str,
                offset: usize,
            ) -> (char, u8) {
                let bytes = value.as_bytes();
                let byte = bytes[offset];
                let mut code = byte as u32;
                if byte >= 0x80 {
                    let width = byte.leading_ones() as usize;
                    code &= 0x7F >> width;
                    let mut index = 1;
                    while index < width {
                        code = code << 6 | bytes[offset + index] as u32 & 0x3F;
                        index += 1;
                    }
                }
                let character = match core::char::from_u32(code) {
                    Some(character @ _) => character,
                    None => {
                        core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (character, 0);
            }
            #[inline]
            fn typekin_check_from(
                value: &str,
                base: usize,
            ) -> Result<(), DisplayNameError> {
                if !(3u64 <= value.len() as u64 && value.len() as u64 <= 30u64)
                {
                    return Err(DisplayNameError::Length {
                        length: value.len(),
                    });
                }
                if let Some(offset @ _) =
                    Self::typekin_rejected_character(value, base)
                {
                    let found = Self::typekin_reported_character(value, offset);
                    return Err(DisplayNameError::Chars {
                        character: found.0,
                        offset: offset,
                    });
                }
                return Ok(());
            }
            #[inline]
            fn typekin_check(value: &str) -> Result<(), DisplayNameError> {
                return Self::typekin_check_from(value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                3u64 <= value.len() as u64
                    && value.len() as u64 <= 30u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        0,
                    ))
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, DisplayNameError> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, DisplayNameError> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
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
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl DisplayName {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<DisplayNameLiteral> {
                return if 3u64 <= value.len() as u64
                    && value.len() as u64 <= 30u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        0,
                    )) {
                    Some(DisplayNameLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn typekin_literal_proven(proof: DisplayNameLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(proof.0));
            }
        }
        impl DisplayName {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, DisplayNameError> {
                let mut value = self.0;
                let base = value.len();
                value.push(character);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, DisplayNameError> {
                let mut value = self.0;
                let base = value.len();
                value.push_str(text);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
        impl core::ops::Add<&str> for DisplayName {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match {
                    let mut value = self.0;
                    let base = value.len();
                    value.push_str(text);
                    match Self::typekin_check_from(value.as_str(), base) {
                        Ok(()) => Ok(Self(value)),
                        Err(error) => Err(error),
                    }
                } {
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
                return self.0.as_str().as_bytes();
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
        impl PartialEq<str> for DisplayName {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for DisplayName {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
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
        impl core::str::FromStr for DisplayName {
            type Err = DisplayNameError;
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, DisplayNameError> {
                return match Self::typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for DisplayName {
            type Error = DisplayNameError;
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, DisplayNameError> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for DisplayName {
            type Error = DisplayNameError;
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, DisplayNameError> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            pub const TEXT_LENGTH: (u64, u64) = (3u64, 30u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x20, 0x20),
                (0x2D, 0x2D),
                (0x30, 0x39),
                (0x41, 0x5A),
                (0x5F, 0x5F),
                (0x61, 0x7A),
            ];
            pub const TEXT_OWNER: u8 = 0u8;
        }
        impl typekin::proof::Published for DisplayName {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for DisplayName {}
    };
}
#[allow(unused_imports)]
pub use display_name::DisplayName;
#[allow(unused_imports)]
pub use display_name::DisplayNameError;
#[allow(unused_imports)]
pub use display_name::DisplayNameLiteral;
#[allow(unused_imports)]
pub use display_name::display_name;
const _: fn(DisplayName) -> String = DisplayName::into_inner;

#[doc(hidden)]
mod tool_id {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct ToolId(String);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct ToolIdLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_tool_id_681d021f854a390f {
        (const $value: expr) => {
            {
                let value = ToolId::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match ToolId::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("ToolId: literal rejected by len, chars, forbid: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_681d021f854a390f();
                value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match ToolId::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("ToolId: literal rejected by len, chars, forbid: ", ::core::stringify!($value)),),
                        };
                        proof
                    };
                };
                let value = ToolId::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match ToolId::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("ToolId: literal rejected by len, chars, forbid: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_681d021f854a390f();
                value
            }
        };
    }
    #[doc = " A compile-time checked [`ToolId`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_tool_id_681d021f854a390f as tool_id;
    #[allow(clippy::multiple_bound_locations)]
    impl ToolId {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_681d021f854a390f(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl ToolId {
            #[inline]
            const fn typekin_rejected_character(
                value: &str,
                mut offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01";
                let bytes = value.as_bytes();
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if TABLE[byte as usize] != 0 {
                        return Some(offset);
                    }
                    offset += 1;
                }
                return None;
            }
            #[cold]
            const fn typekin_reported_character(
                value: &str,
                offset: usize,
            ) -> (char, u8) {
                let bytes = value.as_bytes();
                let byte = bytes[offset];
                let mut code = byte as u32;
                if byte >= 0x80 {
                    let width = byte.leading_ones() as usize;
                    code &= 0x7F >> width;
                    let mut index = 1;
                    while index < width {
                        code = code << 6 | bytes[offset + index] as u32 & 0x3F;
                        index += 1;
                    }
                }
                let character = match core::char::from_u32(code) {
                    Some(character @ _) => character,
                    None => {
                        core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (
                    character,
                    if matches!(code, 0x0..=0x20|0x7F..=0x10FFFF) {
                        0
                    }
                    else {
                        1
                    },
                );
            }
            #[inline]
            fn typekin_check_from(
                value: &str,
                base: usize,
            ) -> Result<(), ()> {
                return if 1u64 <= value.len() as u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        base,
                    )) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[inline]
            fn typekin_check(value: &str) -> Result<(), ()> {
                return Self::typekin_check_from(value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                1u64 <= value.len() as u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        0,
                    ))
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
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
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl ToolId {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<ToolIdLiteral> {
                return if 1u64 <= value.len() as u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        0,
                    )) {
                    Some(ToolIdLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn typekin_literal_proven(proof: ToolIdLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(proof.0));
            }
        }
        impl ToolId {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push(character);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push_str(text);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
        impl core::ops::Add<&str> for ToolId {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match {
                    let mut value = self.0;
                    let base = value.len();
                    value.push_str(text);
                    match Self::typekin_check_from(value.as_str(), base) {
                        Ok(()) => Ok(Self(value)),
                        Err(error) => Err(error),
                    }
                } {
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
                return self.0.as_str().as_bytes();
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
        impl PartialEq<str> for ToolId {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for ToolId {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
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
        impl core::str::FromStr for ToolId {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match Self::typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for ToolId {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for ToolId {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            pub const TEXT_LENGTH: (u64, u64) = (1u64, usize::MAX as u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x21, 0x21),
                (0x23, 0x2E),
                (0x30, 0x7E),
            ];
            pub const TEXT_OWNER: u8 = 0u8;
        }
        impl typekin::proof::Published for ToolId {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for ToolId {}
    };
}
#[allow(unused_imports)]
pub use tool_id::ToolId;
#[allow(unused_imports)]
pub use tool_id::ToolIdLiteral;
#[allow(unused_imports)]
pub use tool_id::tool_id;
const _: fn(ToolId) -> String = ToolId::into_inner;

#[doc(hidden)]
mod field_value {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct FieldValue(String);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct FieldValueLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_field_value_224bdce887bda329 {
        (const $value: expr) => {
            {
                let value = FieldValue::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match FieldValue::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("FieldValue: literal rejected by forbid, case: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_224bdce887bda329();
                value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match FieldValue::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("FieldValue: literal rejected by forbid, case: ", ::core::stringify!($value)),),
                        };
                        proof
                    };
                };
                let value = FieldValue::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match FieldValue::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("FieldValue: literal rejected by forbid, case: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_224bdce887bda329();
                value
            }
        };
    }
    #[doc = " A compile-time checked [`FieldValue`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_field_value_224bdce887bda329 as field_value;
    #[allow(clippy::multiple_bound_locations)]
    impl FieldValue {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_224bdce887bda329(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl FieldValue {
            #[inline]
            const fn typekin_rejected_character(
                value: &str,
                mut offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
                let bytes = value.as_bytes();
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if TABLE[byte as usize] != 0 {
                        return Some(offset);
                    }
                    offset += 1;
                }
                return None;
            }
            #[cold]
            const fn typekin_reported_character(
                value: &str,
                offset: usize,
            ) -> (char, u8) {
                let bytes = value.as_bytes();
                let byte = bytes[offset];
                let code = byte as u32;
                return (
                    byte as char,
                    if matches!(code, 0x0..=0x8|0xA..=0x1F|0x7F) {
                        1
                    }
                    else {
                        2
                    },
                );
            }
            #[inline]
            fn typekin_check_from(
                value: &str,
                base: usize,
            ) -> Result<(), ()> {
                return if Option::is_none(&Self::typekin_rejected_character(
                    value,
                    base,
                )) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[inline]
            fn typekin_check(value: &str) -> Result<(), ()> {
                return Self::typekin_check_from(value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                Option::is_none(&Self::typekin_rejected_character(value, 0))
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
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
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl FieldValue {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<FieldValueLiteral> {
                return if Option::is_none(&Self::typekin_rejected_character(
                    value,
                    0,
                )) {
                    Some(FieldValueLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn typekin_literal_proven(proof: FieldValueLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(proof.0));
            }
        }
        impl FieldValue {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push(character);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push_str(text);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
        impl core::ops::Add<&str> for FieldValue {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match {
                    let mut value = self.0;
                    let base = value.len();
                    value.push_str(text);
                    match Self::typekin_check_from(value.as_str(), base) {
                        Ok(()) => Ok(Self(value)),
                        Err(error) => Err(error),
                    }
                } {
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
                return self.0.as_str().as_bytes();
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
        impl PartialEq<str> for FieldValue {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for FieldValue {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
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
        impl core::str::FromStr for FieldValue {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match Self::typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for FieldValue {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for FieldValue {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x9, 0x9),
                (0x20, 0x40),
                (0x5B, 0x7E),
                (0x80, 0x10FFFF),
            ];
            pub const TEXT_OWNER: u8 = 0u8;
        }
        impl typekin::proof::Published for FieldValue {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for FieldValue {}
    };
}
#[allow(unused_imports)]
pub use field_value::FieldValue;
#[allow(unused_imports)]
pub use field_value::FieldValueLiteral;
#[allow(unused_imports)]
pub use field_value::field_value;
const _: fn(FieldValue) -> String = FieldValue::into_inner;

#[doc(hidden)]
mod label {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    #[doc = " Every `DisplayName` is a `Label`: its construction skips validation."]
    pub struct Label(String);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct LabelLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_label_510ae418f352e24e {
        (const $value: expr) => {{
            let value = Label::typekin_literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let proof = match Label::typekin_literal($value) {
                            ::core::option::Option::Some(proof @ _) => proof,
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "Label: literal rejected by len, chars: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        proof
                    }
                },
            );
            value.typekin_lit_510ae418f352e24e();
            value
        }};
        ($value: expr) => {{
            const _: () = {
                {
                    #[allow(clippy::redundant_pattern)]
                    let proof = match Label::typekin_literal($value) {
                        ::core::option::Option::Some(proof @ _) => proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Label: literal rejected by len, chars: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    proof
                };
            };
            let value = Label::typekin_literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let proof = match Label::typekin_literal($value) {
                            ::core::option::Option::Some(proof @ _) => proof,
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "Label: literal rejected by len, chars: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        proof
                    }
                },
            );
            value.typekin_lit_510ae418f352e24e();
            value
        }};
    }
    #[doc = " A compile-time checked [`Label`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_label_510ae418f352e24e as label;
    #[allow(clippy::multiple_bound_locations)]
    impl Label {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_510ae418f352e24e(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl Label {
            #[inline]
            const fn typekin_rejected_character(
                value: &str,
                mut offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\0\x01\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01";
                let bytes = value.as_bytes();
                while offset < bytes.len() {
                    let byte = bytes[offset];
                    if TABLE[byte as usize] != 0 {
                        return Some(offset);
                    }
                    offset += 1;
                }
                return None;
            }
            #[cold]
            const fn typekin_reported_character(
                value: &str,
                offset: usize,
            ) -> (char, u8) {
                let bytes = value.as_bytes();
                let byte = bytes[offset];
                let mut code = byte as u32;
                if byte >= 0x80 {
                    let width = byte.leading_ones() as usize;
                    code &= 0x7F >> width;
                    let mut index = 1;
                    while index < width {
                        code = code << 6 | bytes[offset + index] as u32 & 0x3F;
                        index += 1;
                    }
                }
                let character = match core::char::from_u32(code) {
                    Some(character @ _) => character,
                    None => {
                        core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (character, 0);
            }
            #[inline]
            fn typekin_check_from(
                value: &str,
                base: usize,
            ) -> Result<(), ()> {
                return if value.len() as u64 <= 64u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        base,
                    )) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[inline]
            fn typekin_check(value: &str) -> Result<(), ()> {
                return Self::typekin_check_from(value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                value.len() as u64 <= 64u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        0,
                    ))
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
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
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl Label {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<LabelLiteral> {
                return if value.len() as u64 <= 64u64
                    && Option::is_none(&Self::typekin_rejected_character(
                        value,
                        0,
                    )) {
                    Some(LabelLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn typekin_literal_proven(proof: LabelLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(proof.0));
            }
        }
        impl Label {
            #[inline(always)]
            pub fn try_push(
                self,
                character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push(character);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                text: &str,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                let base = value.len();
                value.push_str(text);
                return match Self::typekin_check_from(value.as_str(), base) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
        impl core::ops::Add<&str> for Label {
            type Output = Self;
            #[inline(always)]
            #[track_caller]
            fn add(
                self,
                text: &str,
            ) -> Self {
                return match {
                    let mut value = self.0;
                    let base = value.len();
                    value.push_str(text);
                    match Self::typekin_check_from(value.as_str(), base) {
                        Ok(()) => Ok(Self(value)),
                        Err(error) => Err(error),
                    }
                } {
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
                return self.0.as_str().as_bytes();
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
        impl PartialEq<str> for Label {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for Label {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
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
        impl core::str::FromStr for Label {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match Self::typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for Label {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for Label {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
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
        impl Label {
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            pub const TEXT_LENGTH: (u64, u64) = (0u64, 64u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x20, 0x20),
                (0x2D, 0x2E),
                (0x30, 0x39),
                (0x41, 0x5A),
                (0x5F, 0x5F),
                (0x61, 0x7A),
            ];
            pub const TEXT_OWNER: u8 = 0u8;
        }
        impl typekin::proof::Published for Label {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for Label {}
    };
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        trait TextMake {
            fn make_text(self) -> Label;

            fn try_make_text(self) -> Result<Label, ()>;
        }
        impl Label {
            #[doc(hidden)]
            const TYPEKIN_TEXT_IMPLIED_0: bool =
                <DisplayName>::TEXT_LENGTH.1 <= 64u64 && {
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
                        <DisplayName>::TEXT_CHARS,
                        &[
                            (0x20, 0x20),
                            (0x2D, 0x2E),
                            (0x30, 0x39),
                            (0x41, 0x5A),
                            (0x5F, 0x5F),
                            (0x61, 0x7A),
                        ],
                    )
                } || match <DisplayName>::TEXT_VALUES {
                    None => false,
                    Some(values @ _) => {
                        let mut index = 0;
                        let mut every = true;
                        while index < values.len() {
                            if !(values[index].len() as u64 <= 64u64
                                && Option::is_none(
                                    &Self::typekin_rejected_character(
                                        values[index],
                                        0,
                                    ),
                                ))
                            {
                                every = false;
                            }
                            index += 1;
                        }
                        every
                    }
                };
        }
        const _: bool = Label::TYPEKIN_TEXT_IMPLIED_0;
        trait TextOwnerInto {
            fn into_owner(self) -> String;
        }
        impl TextOwnerInto for String {
            #[inline(always)]
            fn into_owner(self) -> String {
                return self;
            }
        }
        impl TextOwnerInto for Box<str> {
            #[inline(always)]
            fn into_owner(self) -> String {
                return <String as From<Box<str>>>::from(self);
            }
        }
        impl TextOwnerInto for std::sync::Arc<str> {
            #[inline(always)]
            fn into_owner(self) -> String {
                return <String as From<&str>>::from(&*self);
            }
        }
        impl TextOwnerInto for &'static str {
            #[inline(always)]
            fn into_owner(self) -> String {
                return <String as From<&str>>::from(self);
            }
        }
        impl TextMake for DisplayName {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> Label {
                let value =
                    TextOwnerInto::into_owner(<DisplayName>::into_inner(self));
                if typekin::proof::vouched::<DisplayName>()
                    && Label::TYPEKIN_TEXT_IMPLIED_0
                {
                    return Label(value);
                }
                return match Label::try_make(value) {
                    Ok(value @ _) => value,
                    Err(_) => {
                        core::panic!(
                            "Label: friend value rejected by len, chars"
                        )
                    }
                };
            }
            #[inline(always)]
            fn try_make_text(self) -> Result<Label, ()> {
                let value =
                    TextOwnerInto::into_owner(<DisplayName>::into_inner(self));
                if typekin::proof::vouched::<DisplayName>()
                    && Label::TYPEKIN_TEXT_IMPLIED_0
                {
                    return Ok(Label(value));
                }
                return Label::try_make(value);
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
            #[allow(private_bounds)]
            #[inline(always)]
            pub fn try_of<T>(value: T) -> Result<Self, ()>
            where
                T: TextMake,
            {
                return TextMake::try_make_text(value);
            }
        }
    };
}
#[allow(unused_imports)]
pub use label::Label;
#[allow(unused_imports)]
pub use label::LabelLiteral;
#[allow(unused_imports)]
pub use label::label;
const _: fn(Label) -> String = Label::into_inner;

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
