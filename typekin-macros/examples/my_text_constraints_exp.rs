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
            __formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return match self {
                Self::Length { length: __length } => {
                    __formatter
                        .write_str("DisplayName: length not in 3..=30: ")?;
                    core::fmt::Display::fmt(__length, __formatter)
                }
                Self::Chars {
                    character: __character,
                    ..
                } => {
                    __formatter.write_str(
                        "DisplayName: character not allowed by chars: ",
                    )?;
                    core::fmt::Display::fmt(
                        &__character.escape_debug(),
                        __formatter,
                    )
                }
            };
        }
    }
    impl core::error::Error for DisplayNameError {}
    #[doc = " A literal that [`DisplayName`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __DisplayNameLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_display_name_ac86493abc635733 {
        (const $value: expr) => {{
            let __value = DisplayName::__typekin_literal_proven(
                const {
                    match DisplayName::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "DisplayName: literal rejected by len, chars: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_ac86493abc635733();
            __value
        }};
        ($value: expr) => {{
            const _: () = {
                match DisplayName::__typekin_literal($value) {
                    ::core::option::Option::Some(__proof) => __proof,
                    ::core::option::Option::None => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "DisplayName: literal rejected by len, chars: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            };
            let __value = DisplayName::__typekin_literal_proven(
                const {
                    match DisplayName::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "DisplayName: literal rejected by len, chars: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_ac86493abc635733();
            __value
        }};
    }
    #[doc = " Builds a [`DisplayName`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `display_name!(value)` checks it in a `const` item, checked by `cargo check`; `display_name!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_display_name_ac86493abc635733 as display_name;
    impl DisplayName {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_ac86493abc635733(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl DisplayName {
            #[doc = r" The byte offset of the first character from `__offset` on"]
            #[doc = r" that the character constraints reject."]
            #[inline]
            const fn __typekin_rejected_character(
                __value: &str,
                mut __offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01";
                let __bytes = __value.as_bytes();
                while __offset < __bytes.len() {
                    let __byte = __bytes[__offset];
                    if TABLE[__byte as usize] != 0 {
                        return Some(__offset);
                    }
                    __offset += 1;
                }
                return None;
            }
            #[doc = r" The character at `__offset`, which the scan rejected, and"]
            #[doc = r" the constraint that rejects it (`0` chars, `1` forbid, `2`"]
            #[doc = r" case)."]
            #[cold]
            const fn __typekin_reported_character(
                __value: &str,
                __offset: usize,
            ) -> (char, u8) {
                let __bytes = __value.as_bytes();
                let __byte = __bytes[__offset];
                let mut __code = __byte as u32;
                if __byte >= 0x80 {
                    let __width = __byte.leading_ones() as usize;
                    __code &= 0x7F >> __width;
                    let mut __index = 1;
                    while __index < __width {
                        __code = __code << 6
                            | __bytes[__offset + __index] as u32 & 0x3F;
                        __index += 1;
                    }
                }
                let __character = match core::char::from_u32(__code) {
                    Some(__character) => __character,
                    None => {
                        core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (__character, 0);
            }
            #[doc = r" `__value`, whose first `__base` bytes pass the character"]
            #[doc = r" constraints, checked as `try_make` checks: the length, then"]
            #[doc = r" the characters from `__base` on."]
            #[inline]
            fn __typekin_check_from(
                __value: &str,
                __base: usize,
            ) -> Result<(), DisplayNameError> {
                if !(3u64 <= __value.len() as u64
                    && __value.len() as u64 <= 30u64)
                {
                    return Err(DisplayNameError::Length {
                        length: __value.len(),
                    });
                }
                if let Some(__offset) =
                    Self::__typekin_rejected_character(__value, __base)
                {
                    let __found =
                        Self::__typekin_reported_character(__value, __offset);
                    return Err(DisplayNameError::Chars {
                        character: __found.0,
                        offset: __offset,
                    });
                }
                return Ok(());
            }
            #[doc = r" `__value` checked as `try_make` checks its text."]
            #[inline]
            fn __typekin_check(__value: &str) -> Result<(), DisplayNameError> {
                return Self::__typekin_check_from(__value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(__value: &str) -> bool {
                3u64 <= __value.len() as u64
                    && __value.len() as u64 <= 30u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        0,
                    ))
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, DisplayNameError> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(
                __value: &str
            ) -> Result<Self, DisplayNameError> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, DisplayNameError>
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
        impl DisplayName {
            #[doc = r" The literal macro's check: `__value`'s proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                __value: &'static str
            ) -> Option<__DisplayNameLiteral> {
                return if 3u64 <= __value.len() as u64
                    && __value.len() as u64 <= 30u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        0,
                    )) {
                    Some(__DisplayNameLiteral(__value))
                }
                else {
                    None
                };
            }
            #[doc = r" The literal macro's value, built from a proof without"]
            #[doc = r" validation; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn __typekin_literal_proven(
                __proof: __DisplayNameLiteral
            ) -> Self {
                debug_assert!(
                    Self::is_valid(__proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(__proof.0));
            }
        }
        impl DisplayName {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, DisplayNameError> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push(__character);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                __text: &str,
            ) -> Result<Self, DisplayNameError> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push_str(__text);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, DisplayNameError> {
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
            ) -> Result<Self, DisplayNameError> {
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
            ) -> Result<Self, DisplayNameError>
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
            ) -> Result<Self, DisplayNameError> {
                let mut __value = self.0;
                __value.truncate(__length);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, DisplayNameError> {
                let mut __value = self.0;
                __value.clear();
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                __predicate: __F,
            ) -> Result<Self, DisplayNameError>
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
            ) -> Result<(Self, char), DisplayNameError> {
                let mut __value = self.0;
                let __removed = __value.remove(__index);
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __removed)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_pop(
                self
            ) -> Result<(Self, Option<char>), DisplayNameError> {
                let mut __value = self.0;
                let __popped = __value.pop();
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __popped)),
                    Err(__error) => Err(__error),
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
                __text: &str,
            ) -> Self {
                return match {
                    let mut __value = self.0;
                    let __base = __value.len();
                    __value.push_str(__text);
                    match Self::__typekin_check_from(__value.as_str(), __base) {
                        Ok(()) => Ok(Self(__value)),
                        Err(__error) => Err(__error),
                    }
                } {
                    Ok(__value) => __value,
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
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("DisplayName")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for DisplayName {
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
        impl PartialEq for DisplayName {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl PartialEq<str> for DisplayName {
            #[inline(always)]
            fn eq(
                &self,
                __that: &str,
            ) -> bool {
                return self.0.as_str() == __that;
            }
        }
        impl PartialEq<&str> for DisplayName {
            #[inline(always)]
            fn eq(
                &self,
                __that: &&str,
            ) -> bool {
                return self.0.as_str() == *__that;
            }
        }
        impl Eq for DisplayName {}
        impl PartialOrd for DisplayName {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for DisplayName {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<DisplayName> for String {
            #[inline(always)]
            fn from(__value: DisplayName) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for DisplayName {
            type Err = DisplayNameError;
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, DisplayNameError> {
                return match Self::__typekin_check(__text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__text))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<&str> for DisplayName {
            type Error = DisplayNameError;
            #[inline(always)]
            fn try_from(__value: &str) -> Result<Self, DisplayNameError> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<String> for DisplayName {
            type Error = DisplayNameError;
            #[inline(always)]
            fn try_from(__value: String) -> Result<Self, DisplayNameError> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl core::fmt::Display for DisplayName {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        impl DisplayName {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (3u64, 30u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x20, 0x20),
                (0x2D, 0x2D),
                (0x30, 0x39),
                (0x41, 0x5A),
                (0x5F, 0x5F),
                (0x61, 0x7A),
            ];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
pub use __display_name::__DisplayNameLiteral;
#[allow(unused_imports)]
pub use __display_name::DisplayName;
#[allow(unused_imports)]
pub use __display_name::DisplayNameError;
#[allow(unused_imports)]
pub use __display_name::display_name;

#[doc(hidden)]
mod __tool_id {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct ToolId(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " A literal that [`ToolId`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __ToolIdLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_tool_id_681d021f854a390f {
        (const $value: expr) => {
            {
                let __value = ToolId::__typekin_literal_proven(const {
                    match ToolId::__typekin_literal($value){
                        ::core::option::Option::Some(__proof) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("ToolId: literal rejected by len, chars, forbid: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_681d021f854a390f();
                __value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    match ToolId::__typekin_literal($value){
                        ::core::option::Option::Some(__proof) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("ToolId: literal rejected by len, chars, forbid: ", ::core::stringify!($value)),),
                    };
                };
                let __value = ToolId::__typekin_literal_proven(const {
                    match ToolId::__typekin_literal($value){
                        ::core::option::Option::Some(__proof) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("ToolId: literal rejected by len, chars, forbid: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_681d021f854a390f();
                __value
            }
        };
    }
    #[doc = " Builds a [`ToolId`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `tool_id!(value)` checks it in a `const` item, checked by `cargo check`; `tool_id!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_tool_id_681d021f854a390f as tool_id;
    impl ToolId {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_681d021f854a390f(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl ToolId {
            #[doc = r" The byte offset of the first character from `__offset` on"]
            #[doc = r" that the character constraints reject."]
            #[inline]
            const fn __typekin_rejected_character(
                __value: &str,
                mut __offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01";
                let __bytes = __value.as_bytes();
                while __offset < __bytes.len() {
                    let __byte = __bytes[__offset];
                    if TABLE[__byte as usize] != 0 {
                        return Some(__offset);
                    }
                    __offset += 1;
                }
                return None;
            }
            #[doc = r" The character at `__offset`, which the scan rejected, and"]
            #[doc = r" the constraint that rejects it (`0` chars, `1` forbid, `2`"]
            #[doc = r" case)."]
            #[cold]
            const fn __typekin_reported_character(
                __value: &str,
                __offset: usize,
            ) -> (char, u8) {
                let __bytes = __value.as_bytes();
                let __byte = __bytes[__offset];
                let mut __code = __byte as u32;
                if __byte >= 0x80 {
                    let __width = __byte.leading_ones() as usize;
                    __code &= 0x7F >> __width;
                    let mut __index = 1;
                    while __index < __width {
                        __code = __code << 6
                            | __bytes[__offset + __index] as u32 & 0x3F;
                        __index += 1;
                    }
                }
                let __character = match core::char::from_u32(__code) {
                    Some(__character) => __character,
                    None => {
                        core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (
                    __character,
                    if matches!(__code, 0x0..=0x20|0x7F..=0x10FFFF) {
                        0
                    }
                    else {
                        1
                    },
                );
            }
            #[doc = r" `__value`, whose first `__base` bytes pass the character"]
            #[doc = r" constraints, checked as `try_make` checks: the length, then"]
            #[doc = r" the characters from `__base` on."]
            #[inline]
            fn __typekin_check_from(
                __value: &str,
                __base: usize,
            ) -> Result<(), ()> {
                return if 1u64 <= __value.len() as u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        __base,
                    )) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[doc = r" `__value` checked as `try_make` checks its text."]
            #[inline]
            fn __typekin_check(__value: &str) -> Result<(), ()> {
                return Self::__typekin_check_from(__value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(__value: &str) -> bool {
                1u64 <= __value.len() as u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        0,
                    ))
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(__value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, ()>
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
        impl ToolId {
            #[doc = r" The literal macro's check: `__value`'s proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                __value: &'static str
            ) -> Option<__ToolIdLiteral> {
                return if 1u64 <= __value.len() as u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        0,
                    )) {
                    Some(__ToolIdLiteral(__value))
                }
                else {
                    None
                };
            }
            #[doc = r" The literal macro's value, built from a proof without"]
            #[doc = r" validation; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn __typekin_literal_proven(__proof: __ToolIdLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(__proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(__proof.0));
            }
        }
        impl ToolId {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push(__character);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                __text: &str,
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push_str(__text);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()>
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
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                __value.truncate(__length);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut __value = self.0;
                __value.clear();
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                __predicate: __F,
            ) -> Result<Self, ()>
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
            ) -> Result<(Self, char), ()> {
                let mut __value = self.0;
                let __removed = __value.remove(__index);
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __removed)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), ()> {
                let mut __value = self.0;
                let __popped = __value.pop();
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __popped)),
                    Err(__error) => Err(__error),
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
                __text: &str,
            ) -> Self {
                return match {
                    let mut __value = self.0;
                    let __base = __value.len();
                    __value.push_str(__text);
                    match Self::__typekin_check_from(__value.as_str(), __base) {
                        Ok(()) => Ok(Self(__value)),
                        Err(__error) => Err(__error),
                    }
                } {
                    Ok(__value) => __value,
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
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("ToolId")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for ToolId {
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
        impl PartialEq for ToolId {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl PartialEq<str> for ToolId {
            #[inline(always)]
            fn eq(
                &self,
                __that: &str,
            ) -> bool {
                return self.0.as_str() == __that;
            }
        }
        impl PartialEq<&str> for ToolId {
            #[inline(always)]
            fn eq(
                &self,
                __that: &&str,
            ) -> bool {
                return self.0.as_str() == *__that;
            }
        }
        impl Eq for ToolId {}
        impl PartialOrd for ToolId {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for ToolId {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<ToolId> for String {
            #[inline(always)]
            fn from(__value: ToolId) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for ToolId {
            type Err = ();
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__text))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<&str> for ToolId {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<String> for ToolId {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl core::fmt::Display for ToolId {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        impl ToolId {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (1u64, usize::MAX as u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x21, 0x21),
                (0x23, 0x2E),
                (0x30, 0x7E),
            ];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
pub use __tool_id::__ToolIdLiteral;
#[allow(unused_imports)]
pub use __tool_id::ToolId;
#[allow(unused_imports)]
pub use __tool_id::tool_id;

#[doc(hidden)]
mod __field_value {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct FieldValue(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " A literal that [`FieldValue`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __FieldValueLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_field_value_224bdce887bda329 {
        (const $value: expr) => {
            {
                let __value = FieldValue::__typekin_literal_proven(const {
                    match FieldValue::__typekin_literal($value){
                        ::core::option::Option::Some(__proof) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("FieldValue: literal rejected by forbid, case: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_224bdce887bda329();
                __value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    match FieldValue::__typekin_literal($value){
                        ::core::option::Option::Some(__proof) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("FieldValue: literal rejected by forbid, case: ", ::core::stringify!($value)),),
                    };
                };
                let __value = FieldValue::__typekin_literal_proven(const {
                    match FieldValue::__typekin_literal($value){
                        ::core::option::Option::Some(__proof) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("FieldValue: literal rejected by forbid, case: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_224bdce887bda329();
                __value
            }
        };
    }
    #[doc = " Builds a [`FieldValue`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `field_value!(value)` checks it in a `const` item, checked by `cargo check`; `field_value!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_field_value_224bdce887bda329 as field_value;
    impl FieldValue {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_224bdce887bda329(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl FieldValue {
            #[doc = r" The byte offset of the first character from `__offset` on"]
            #[doc = r" that the character constraints reject."]
            #[inline]
            const fn __typekin_rejected_character(
                __value: &str,
                mut __offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
                let __bytes = __value.as_bytes();
                while __offset < __bytes.len() {
                    let __byte = __bytes[__offset];
                    if TABLE[__byte as usize] != 0 {
                        return Some(__offset);
                    }
                    __offset += 1;
                }
                return None;
            }
            #[doc = r" The character at `__offset`, which the scan rejected, and"]
            #[doc = r" the constraint that rejects it (`0` chars, `1` forbid, `2`"]
            #[doc = r" case)."]
            #[cold]
            const fn __typekin_reported_character(
                __value: &str,
                __offset: usize,
            ) -> (char, u8) {
                let __bytes = __value.as_bytes();
                let __byte = __bytes[__offset];
                let __code = __byte as u32;
                return (
                    __byte as char,
                    if matches!(__code, 0x0..=0x8|0xA..=0x1F|0x7F) {
                        1
                    }
                    else {
                        2
                    },
                );
            }
            #[doc = r" `__value`, whose first `__base` bytes pass the character"]
            #[doc = r" constraints, checked as `try_make` checks: the length, then"]
            #[doc = r" the characters from `__base` on."]
            #[inline]
            fn __typekin_check_from(
                __value: &str,
                __base: usize,
            ) -> Result<(), ()> {
                return if Option::is_none(&Self::__typekin_rejected_character(
                    __value,
                    __base,
                )) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[doc = r" `__value` checked as `try_make` checks its text."]
            #[inline]
            fn __typekin_check(__value: &str) -> Result<(), ()> {
                return Self::__typekin_check_from(__value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(__value: &str) -> bool {
                Option::is_none(&Self::__typekin_rejected_character(__value, 0))
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(__value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, ()>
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
        impl FieldValue {
            #[doc = r" The literal macro's check: `__value`'s proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                __value: &'static str
            ) -> Option<__FieldValueLiteral> {
                return if Option::is_none(&Self::__typekin_rejected_character(
                    __value,
                    0,
                )) {
                    Some(__FieldValueLiteral(__value))
                }
                else {
                    None
                };
            }
            #[doc = r" The literal macro's value, built from a proof without"]
            #[doc = r" validation; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn __typekin_literal_proven(
                __proof: __FieldValueLiteral
            ) -> Self {
                debug_assert!(
                    Self::is_valid(__proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(__proof.0));
            }
        }
        impl FieldValue {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push(__character);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                __text: &str,
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push_str(__text);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()>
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
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                __value.truncate(__length);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut __value = self.0;
                __value.clear();
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                __predicate: __F,
            ) -> Result<Self, ()>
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
            ) -> Result<(Self, char), ()> {
                let mut __value = self.0;
                let __removed = __value.remove(__index);
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __removed)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), ()> {
                let mut __value = self.0;
                let __popped = __value.pop();
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __popped)),
                    Err(__error) => Err(__error),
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
                __text: &str,
            ) -> Self {
                return match {
                    let mut __value = self.0;
                    let __base = __value.len();
                    __value.push_str(__text);
                    match Self::__typekin_check_from(__value.as_str(), __base) {
                        Ok(()) => Ok(Self(__value)),
                        Err(__error) => Err(__error),
                    }
                } {
                    Ok(__value) => __value,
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
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("FieldValue")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for FieldValue {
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
        impl PartialEq for FieldValue {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl PartialEq<str> for FieldValue {
            #[inline(always)]
            fn eq(
                &self,
                __that: &str,
            ) -> bool {
                return self.0.as_str() == __that;
            }
        }
        impl PartialEq<&str> for FieldValue {
            #[inline(always)]
            fn eq(
                &self,
                __that: &&str,
            ) -> bool {
                return self.0.as_str() == *__that;
            }
        }
        impl Eq for FieldValue {}
        impl PartialOrd for FieldValue {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for FieldValue {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<FieldValue> for String {
            #[inline(always)]
            fn from(__value: FieldValue) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for FieldValue {
            type Err = ();
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__text))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<&str> for FieldValue {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<String> for FieldValue {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl core::fmt::Display for FieldValue {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        impl FieldValue {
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
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x9, 0x9),
                (0x20, 0x40),
                (0x5B, 0x7E),
                (0x80, 0x10FFFF),
            ];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
pub use __field_value::__FieldValueLiteral;
#[allow(unused_imports)]
pub use __field_value::FieldValue;
#[allow(unused_imports)]
pub use __field_value::field_value;

#[doc(hidden)]
mod __label {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    #[doc = " Every `DisplayName` is a `Label`: its construction skips validation."]
    pub struct Label(String);

    #[allow(unused_imports)]
    use super::*;
    #[doc = " A literal that [`Label`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __LabelLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_label_510ae418f352e24e {
        (const $value: expr) => {{
            let __value = Label::__typekin_literal_proven(
                const {
                    match Label::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Label: literal rejected by len, chars: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_510ae418f352e24e();
            __value
        }};
        ($value: expr) => {{
            const _: () = {
                match Label::__typekin_literal($value) {
                    ::core::option::Option::Some(__proof) => __proof,
                    ::core::option::Option::None => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "Label: literal rejected by len, chars: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            };
            let __value = Label::__typekin_literal_proven(
                const {
                    match Label::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "Label: literal rejected by len, chars: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_510ae418f352e24e();
            __value
        }};
    }
    #[doc = " Builds a [`Label`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `label!(value)` checks it in a `const` item, checked by `cargo check`; `label!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_label_510ae418f352e24e as label;
    impl Label {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_510ae418f352e24e(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl Label {
            #[doc = r" The byte offset of the first character from `__offset` on"]
            #[doc = r" that the character constraints reject."]
            #[inline]
            const fn __typekin_rejected_character(
                __value: &str,
                mut __offset: usize,
            ) -> Option<usize> {
                const TABLE: [u8;
                256] =  *b"\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\0\0\x01\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\0\x01\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01\x01";
                let __bytes = __value.as_bytes();
                while __offset < __bytes.len() {
                    let __byte = __bytes[__offset];
                    if TABLE[__byte as usize] != 0 {
                        return Some(__offset);
                    }
                    __offset += 1;
                }
                return None;
            }
            #[doc = r" The character at `__offset`, which the scan rejected, and"]
            #[doc = r" the constraint that rejects it (`0` chars, `1` forbid, `2`"]
            #[doc = r" case)."]
            #[cold]
            const fn __typekin_reported_character(
                __value: &str,
                __offset: usize,
            ) -> (char, u8) {
                let __bytes = __value.as_bytes();
                let __byte = __bytes[__offset];
                let mut __code = __byte as u32;
                if __byte >= 0x80 {
                    let __width = __byte.leading_ones() as usize;
                    __code &= 0x7F >> __width;
                    let mut __index = 1;
                    while __index < __width {
                        __code = __code << 6
                            | __bytes[__offset + __index] as u32 & 0x3F;
                        __index += 1;
                    }
                }
                let __character = match core::char::from_u32(__code) {
                    Some(__character) => __character,
                    None => {
                        core::panic!("typekin text decoding invariant violated")
                    }
                };
                return (__character, 0);
            }
            #[doc = r" `__value`, whose first `__base` bytes pass the character"]
            #[doc = r" constraints, checked as `try_make` checks: the length, then"]
            #[doc = r" the characters from `__base` on."]
            #[inline]
            fn __typekin_check_from(
                __value: &str,
                __base: usize,
            ) -> Result<(), ()> {
                return if __value.len() as u64 <= 64u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        __base,
                    )) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[doc = r" `__value` checked as `try_make` checks its text."]
            #[inline]
            fn __typekin_check(__value: &str) -> Result<(), ()> {
                return Self::__typekin_check_from(__value, 0);
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(__value: &str) -> bool {
                __value.len() as u64 <= 64u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        0,
                    ))
            }
            #[inline(always)]
            pub fn try_make(__value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(__value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                __function: __F,
            ) -> Result<Self, ()>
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
        impl Label {
            #[doc = r" The literal macro's check: `__value`'s proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                __value: &'static str
            ) -> Option<__LabelLiteral> {
                return if __value.len() as u64 <= 64u64
                    && Option::is_none(&Self::__typekin_rejected_character(
                        __value,
                        0,
                    )) {
                    Some(__LabelLiteral(__value))
                }
                else {
                    None
                };
            }
            #[doc = r" The literal macro's value, built from a proof without"]
            #[doc = r" validation; debug builds still check it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn __typekin_literal_proven(__proof: __LabelLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(__proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(__proof.0));
            }
        }
        impl Label {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push(__character);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_push_str(
                self,
                __text: &str,
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                let __base = __value.len();
                __value.push_str(__text);
                return match Self::__typekin_check_from(
                    __value.as_str(),
                    __base,
                ) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert(
                self,
                __index: usize,
                __character: char,
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()> {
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
            ) -> Result<Self, ()>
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
            ) -> Result<Self, ()> {
                let mut __value = self.0;
                __value.truncate(__length);
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut __value = self.0;
                __value.clear();
                return Self::try_make(__value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                __predicate: __F,
            ) -> Result<Self, ()>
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
            ) -> Result<(Self, char), ()> {
                let mut __value = self.0;
                let __removed = __value.remove(__index);
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __removed)),
                    Err(__error) => Err(__error),
                };
            }
            #[inline(always)]
            pub fn try_pop(self) -> Result<(Self, Option<char>), ()> {
                let mut __value = self.0;
                let __popped = __value.pop();
                return match Self::try_make(__value) {
                    Ok(__value) => Ok((__value, __popped)),
                    Err(__error) => Err(__error),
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
                __text: &str,
            ) -> Self {
                return match {
                    let mut __value = self.0;
                    let __base = __value.len();
                    __value.push_str(__text);
                    match Self::__typekin_check_from(__value.as_str(), __base) {
                        Ok(()) => Ok(Self(__value)),
                        Err(__error) => Err(__error),
                    }
                } {
                    Ok(__value) => __value,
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
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return __formatter
                    .debug_tuple("Label")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for Label {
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
        impl PartialEq for Label {
            #[inline(always)]
            fn eq(
                &self,
                __that: &Self,
            ) -> bool {
                return self.0.as_str() == __that.0.as_str();
            }
        }
        impl PartialEq<str> for Label {
            #[inline(always)]
            fn eq(
                &self,
                __that: &str,
            ) -> bool {
                return self.0.as_str() == __that;
            }
        }
        impl PartialEq<&str> for Label {
            #[inline(always)]
            fn eq(
                &self,
                __that: &&str,
            ) -> bool {
                return self.0.as_str() == *__that;
            }
        }
        impl Eq for Label {}
        impl PartialOrd for Label {
            #[inline(always)]
            fn partial_cmp(
                &self,
                __that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(__that));
            }
        }
        impl Ord for Label {
            #[inline(always)]
            fn cmp(
                &self,
                __that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(__that.0.as_str());
            }
        }
        impl From<Label> for String {
            #[inline(always)]
            fn from(__value: Label) -> Self {
                return __value.into_inner();
            }
        }
        impl core::str::FromStr for Label {
            type Err = ();
            #[inline(always)]
            fn from_str(__text: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__text))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<&str> for Label {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(__value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(__value))),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl TryFrom<String> for Label {
            type Error = ();
            #[inline(always)]
            fn try_from(__value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(__value.as_str()) {
                    Ok(()) => Ok(Self(__value)),
                    Err(__error) => Err(__error),
                };
            }
        }
        impl core::fmt::Display for Label {
            #[inline(always)]
            fn fmt(
                &self,
                __formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), __formatter);
            }
        }
        trait __TextMake {
            fn make_text(self) -> Label;

            fn try_make_text(self) -> Result<Label, ()>;
        }
        impl Label {
            #[doc(hidden)]
            const __TYPEKIN_TEXT_IMPLIED_0: bool =
                <DisplayName>::TEXT_LENGTH.1 <= 64u64 && {
                    const fn covered(
                        __source: &[(u32, u32)],
                        __target: &[(u32, u32)],
                    ) -> bool {
                        let mut __index = 0;
                        while __index < __source.len() {
                            let (lo, hi) = __source[__index];
                            let mut __inner = 0;
                            let mut __found = false;
                            while __inner < __target.len() {
                                if __target[__inner].0 <= lo
                                    && hi <= __target[__inner].1
                                {
                                    __found = true;
                                }
                                __inner += 1;
                            }
                            if !__found {
                                return false;
                            }
                            __index += 1;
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
                    Some(__values) => {
                        let mut __index = 0;
                        let mut __every = true;
                        while __index < __values.len() {
                            if !(__values[__index].len() as u64 <= 64u64
                                && Option::is_none(
                                    &Self::__typekin_rejected_character(
                                        __values[__index],
                                        0,
                                    ),
                                ))
                            {
                                __every = false;
                            }
                            __index += 1;
                        }
                        __every
                    }
                };
        }
        const _: bool = Label::__TYPEKIN_TEXT_IMPLIED_0;
        trait __TextOwnerInto {
            fn into_owner(self) -> String;
        }
        impl __TextOwnerInto for String {
            #[inline(always)]
            fn into_owner(self) -> String {
                return self;
            }
        }
        impl __TextOwnerInto for Box<str> {
            #[inline(always)]
            fn into_owner(self) -> String {
                return <String as From<Box<str>>>::from(self);
            }
        }
        impl __TextOwnerInto for std::sync::Arc<str> {
            #[inline(always)]
            fn into_owner(self) -> String {
                return <String as From<&str>>::from(&*self);
            }
        }
        impl __TextOwnerInto for &'static str {
            #[inline(always)]
            fn into_owner(self) -> String {
                return <String as From<&str>>::from(self);
            }
        }
        impl __TextMake for DisplayName {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> Label {
                let __value = __TextOwnerInto::into_owner(
                    <DisplayName>::into_inner(self),
                );
                if Label::__TYPEKIN_TEXT_IMPLIED_0 {
                    return Label(__value);
                }
                return match Label::try_make(__value) {
                    Ok(__value) => __value,
                    Err(_) => {
                        core::panic!(
                            "Label: friend value rejected by len, chars"
                        )
                    }
                };
            }
            #[inline(always)]
            fn try_make_text(self) -> Result<Label, ()> {
                let __value = __TextOwnerInto::into_owner(
                    <DisplayName>::into_inner(self),
                );
                if Label::__TYPEKIN_TEXT_IMPLIED_0 {
                    return Ok(Label(__value));
                }
                return Label::try_make(__value);
            }
        }
        impl Label {
            #[allow(private_bounds)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<__T>(__value: __T) -> Self
            where
                __T: __TextMake,
            {
                return __TextMake::make_text(__value);
            }
            #[allow(private_bounds)]
            #[inline(always)]
            pub fn try_of<__T>(__value: __T) -> Result<Self, ()>
            where
                __T: __TextMake,
            {
                return __TextMake::try_make_text(__value);
            }
        }
        impl Label {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (0u64, 64u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[
                (0x20, 0x20),
                (0x2D, 0x2E),
                (0x30, 0x39),
                (0x41, 0x5A),
                (0x5F, 0x5F),
                (0x61, 0x7A),
            ];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 0u8;
        }
    };
}
#[allow(unused_imports)]
pub use __label::__LabelLiteral;
#[allow(unused_imports)]
pub use __label::Label;
#[allow(unused_imports)]
pub use __label::label;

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
