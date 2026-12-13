use std::sync::Arc;

#[doc(hidden)]
mod __my_tag {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct MyTag(String);

    #[doc = " A literal that [`MyTag`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __MyTagLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_my_tag_d7124a1c67cda21a {
        (const $value: expr) => {
            {
                let __value = MyTag::__typekin_literal_proven(const {
                    match MyTag::__typekin_literal($value){
                        ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_d7124a1c67cda21a();
                __value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    match MyTag::__typekin_literal($value){
                        ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                    };
                };
                let __value = MyTag::__typekin_literal_proven(const {
                    match MyTag::__typekin_literal($value){
                        ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_d7124a1c67cda21a();
                __value
            }
        };
    }
    #[doc = " Builds a [`MyTag`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `my_tag!(value)` checks it in a `const` item, checked by `cargo check`; `my_tag!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_my_tag_d7124a1c67cda21a as my_tag;
    impl MyTag {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_d7124a1c67cda21a(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl MyTag {
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            fn __typekin_check(value: &str) -> Result<(), ()> {
                return if Self::is_valid(value) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                value == "draft"
                    || value == "published"
                    || value == "published-new"
                    || value == "archive"
                    || value == "-"
            }
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn map<__F>(
                self,
                function: __F,
            ) -> Result<Self, ()>
            where
                __F: FnOnce(&mut String),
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
            #[doc = r" The text."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl MyTag {
            #[doc = r" The literal macro's check: the text's proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                value: &'static str
            ) -> Option<__MyTagLiteral> {
                const fn same(
                    lhs: &str,
                    rhs: &str,
                ) -> bool {
                    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                    if lhs.len() != rhs.len() {
                        return false;
                    }
                    let mut __index = 0;
                    while __index < lhs.len() {
                        if lhs[__index] != rhs[__index] {
                            return false;
                        }
                        __index += 1;
                    }
                    return true;
                }
                return if same(value, "draft")
                    || same(value, "published")
                    || same(value, "published-new")
                    || same(value, "archive")
                    || same(value, "-")
                {
                    Some(__MyTagLiteral(value))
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
            pub fn __typekin_literal_proven(proof: __MyTagLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<String as From<&str>>::from(proof.0));
            }
        }
        impl MyTag {
            #[inline(always)]
            pub fn try_push(
                self,
                __character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.push(__character);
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
                __index: usize,
                __character: char,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.insert(__index, __character);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_insert_str(
                self,
                __index: usize,
                text: &str,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.insert_str(__index, text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_replace_range<__R>(
                self,
                range: __R,
                text: &str,
            ) -> Result<Self, ()>
            where
                __R: core::ops::RangeBounds<usize>,
            {
                let mut value = self.0;
                value.replace_range(range, text);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_truncate(
                self,
                __length: usize,
            ) -> Result<Self, ()> {
                let mut value = self.0;
                value.truncate(__length);
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_clear(self) -> Result<Self, ()> {
                let mut value = self.0;
                value.clear();
                return Self::try_make(value);
            }
            #[inline(always)]
            pub fn try_retain<__F>(
                self,
                predicate: __F,
            ) -> Result<Self, ()>
            where
                __F: FnMut(char) -> bool,
            {
                let mut value = self.0;
                value.retain(predicate);
                return Self::try_make(value);
            }
            #[inline(always)]
            #[track_caller]
            pub fn try_remove(
                self,
                __index: usize,
            ) -> Result<(Self, char), ()> {
                let mut value = self.0;
                let removed = value.remove(__index);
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
        impl core::ops::Add<&str> for MyTag {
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
                            "MyTag: text addition result not in {{\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}}"
                        )
                    }
                };
            }
        }
        impl AsRef<str> for MyTag {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl AsRef<[u8]> for MyTag {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_str().as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for MyTag {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl core::ops::Deref for MyTag {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0.as_str();
            }
        }
        impl core::fmt::Debug for MyTag {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("MyTag")
                    .field(&self.0.as_str())
                    .finish();
            }
        }
        impl core::hash::Hash for MyTag {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0.as_str(), state);
            }
        }
        impl PartialEq for MyTag {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0.as_str() == that.0.as_str();
            }
        }
        impl PartialEq<str> for MyTag {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0.as_str() == that;
            }
        }
        impl PartialEq<&str> for MyTag {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0.as_str() == *that;
            }
        }
        impl Eq for MyTag {}
        impl PartialOrd for MyTag {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for MyTag {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.as_str().cmp(that.0.as_str());
            }
        }
        impl From<MyTag> for String {
            #[inline(always)]
            fn from(value: MyTag) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for MyTag {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for MyTag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for MyTag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for MyTag {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        impl MyTag {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = Some(&[
                "draft",
                "published",
                "published-new",
                "archive",
                "-",
            ]);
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
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        trait __TextMake {
            fn make_text(self) -> MyTag;

            fn try_make_text(self) -> Result<MyTag, ()>;
        }
        impl __TextMake for MyHeadline<'_> {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> MyTag {
                let __value = into_my_tag(self);
                return match MyTag::try_make(__value) {
                    Ok(__value @ _) => __value,
                    Err(_) => {
                        core::panic!(
                            "MyTag: friend value not in {{\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}}"
                        )
                    }
                };
            }
            #[inline(always)]
            fn try_make_text(self) -> Result<MyTag, ()> {
                let __value = into_my_tag(self);
                return MyTag::try_make(__value);
            }
        }
        impl MyTag {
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
    };
}
#[allow(unused_imports)]
pub use __my_tag::__MyTagLiteral;
#[allow(unused_imports)]
pub use __my_tag::MyTag;
#[allow(unused_imports)]
pub use __my_tag::my_tag;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod __typekin_marker_tree_for_MyTag {
    trait MarkerTreeRoot {}
    #[allow(private_bounds)]
    pub trait TextState:
        MarkerTreeRoot
        + Clone
        + Copy
        + core::fmt::Debug
        + Default
        + PartialEq
        + Eq
        + core::hash::Hash
        + PartialOrd
        + Ord
    {
    }
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::default::Default,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Valid;

    impl MarkerTreeRoot for Valid {}
    impl TextState for Valid {}
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::fmt::Debug,
        ::core::default::Default,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::hash::Hash,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct Invalid;

    impl MarkerTreeRoot for Invalid {}
    impl TextState for Invalid {}
}
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyTag::Invalid;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyTag::TextState;
#[allow(unused_imports)]
pub use __typekin_marker_tree_for_MyTag::Valid;
const _: fn(MyTag) -> String = MyTag::into_inner;

#[doc(hidden)]
mod __my_stage {
    #[repr(transparent)]
    #[derive(::core::clone::Clone, ::core::marker::Copy)]
    #[doc = " Text borrowed for `\'static`: `Copy`, and `try_make` and the literal"]
    #[doc = " macro work in constants."]
    pub struct MyStage(&'static str);

    #[doc = " A literal that [`MyStage`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __MyStageLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_my_stage_bc0c749263618b60 {
        (const $value: expr) => {
            {
                let __value = MyStage::__typekin_literal_proven(const {
                    match MyStage::__typekin_literal($value){
                        ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_bc0c749263618b60();
                __value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    match MyStage::__typekin_literal($value){
                        ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                    };
                };
                let __value = MyStage::__typekin_literal_proven(const {
                    match MyStage::__typekin_literal($value){
                        ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                    }
                });
                __value.__typekin_lit_bc0c749263618b60();
                __value
            }
        };
    }
    #[doc = " Builds a [`MyStage`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `my_stage!(value)` checks it in a `const` item, checked by `cargo check`; `my_stage!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_my_stage_bc0c749263618b60 as my_stage;
    impl MyStage {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_bc0c749263618b60(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl MyStage {
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            const fn __typekin_check(value: &str) -> Result<(), ()> {
                return if Self::is_valid(value) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: &str) -> bool {
                const fn same(
                    lhs: &str,
                    rhs: &str,
                ) -> bool {
                    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                    if lhs.len() != rhs.len() {
                        return false;
                    }
                    let mut __index = 0;
                    while __index < lhs.len() {
                        if lhs[__index] != rhs[__index] {
                            return false;
                        }
                        __index += 1;
                    }
                    return true;
                }
                same(value, "draft") || same(value, "published")
            }
            #[inline(always)]
            pub const fn try_make(value: &'static str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_inner(self) -> &'static str {
                return self.0;
            }
            #[doc = r" The text."]
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> &'static str {
                return self.0;
            }
        }
        impl MyStage {
            #[doc = r" The literal macro's check: the text's proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                value: &'static str
            ) -> Option<__MyStageLiteral> {
                const fn same(
                    lhs: &str,
                    rhs: &str,
                ) -> bool {
                    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                    if lhs.len() != rhs.len() {
                        return false;
                    }
                    let mut __index = 0;
                    while __index < lhs.len() {
                        if lhs[__index] != rhs[__index] {
                            return false;
                        }
                        __index += 1;
                    }
                    return true;
                }
                return if same(value, "draft") || same(value, "published") {
                    Some(__MyStageLiteral(value))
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
            pub const fn __typekin_literal_proven(
                proof: __MyStageLiteral
            ) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(proof.0);
            }
        }
        impl MyStage {
            #[must_use]
            #[inline(always)]
            pub const fn as_str(&self) -> &str {
                return self.0;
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
        }
        impl AsRef<str> for MyStage {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return self.0;
            }
        }
        impl AsRef<[u8]> for MyStage {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return self.0.as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for MyStage {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return self.0;
            }
        }
        impl core::ops::Deref for MyStage {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return self.0;
            }
        }
        impl core::fmt::Debug for MyStage {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("MyStage")
                    .field(&self.0)
                    .finish();
            }
        }
        impl core::hash::Hash for MyStage {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(self.0, state);
            }
        }
        impl PartialEq for MyStage {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return self.0 == that.0;
            }
        }
        impl PartialEq<str> for MyStage {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return self.0 == that;
            }
        }
        impl PartialEq<&str> for MyStage {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return self.0 == *that;
            }
        }
        impl Eq for MyStage {}
        impl PartialOrd for MyStage {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for MyStage {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return self.0.cmp(that.0);
            }
        }
        impl From<MyStage> for &'static str {
            #[inline(always)]
            fn from(value: MyStage) -> Self {
                return value.into_inner();
            }
        }
        impl core::fmt::Display for MyStage {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0, formatter);
            }
        }
        impl MyStage {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = Some(&[
                "draft",
                "published",
            ]);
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
            pub const TEXT_OWNER: u8 = 3u8;
        }
    };
}
#[allow(unused_imports)]
pub use __my_stage::__MyStageLiteral;
#[allow(unused_imports)]
pub use __my_stage::MyStage;
#[allow(unused_imports)]
pub use __my_stage::my_stage;
const _: fn(MyStage) -> &'static str = MyStage::into_inner;

pub const DRAFT: MyStage = my_stage!("draft");

#[doc(hidden)]
mod __my_label {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    #[doc = " Text in a shared allocation: a clone does not copy it."]
    pub struct MyLabel(std::sync::Arc<str>);

    #[doc = " A literal that [`MyLabel`]'s validation admits; only its literal check builds one."]
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    pub struct __MyLabelLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_my_label_2da2ce22ee565904 {
        (const $value: expr) => {{
            let __value = MyLabel::__typekin_literal_proven(
                const {
                    match MyLabel::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof @ _) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "MyLabel: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_2da2ce22ee565904();
            __value
        }};
        ($value: expr) => {{
            const _: () = {
                match MyLabel::__typekin_literal($value) {
                    ::core::option::Option::Some(__proof @ _) => __proof,
                    ::core::option::Option::None => ::core::panic!(
                        "{}",
                        ::core::concat!(
                            "MyLabel: literal rejected by len: ",
                            ::core::stringify!($value)
                        ),
                    ),
                };
            };
            let __value = MyLabel::__typekin_literal_proven(
                const {
                    match MyLabel::__typekin_literal($value) {
                        ::core::option::Option::Some(__proof @ _) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "MyLabel: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    }
                },
            );
            __value.__typekin_lit_2da2ce22ee565904();
            __value
        }};
    }
    #[doc = " Builds a [`MyLabel`] from a constant checked at compile time: an invalid value is a compile error."]
    #[doc = ""]
    #[doc = " `my_label!(value)` checks it in a `const` item, checked by `cargo check`; `my_label!(const value)` only in an inline `const` block, which a build evaluates. The value itself is built at runtime, without a check."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_my_label_2da2ce22ee565904 as my_label;
    impl MyLabel {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn __typekin_lit_2da2ce22ee565904(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl MyLabel {
            #[doc = r" The text checked as `try_make` checks it."]
            #[inline]
            fn __typekin_check(value: &str) -> Result<(), ()> {
                return if Self::is_valid(value) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[must_use]
            #[inline(always)]
            fn is_valid(value: &str) -> bool {
                1u64 <= value.len() as u64 && value.len() as u64 <= 64u64
            }
            #[inline(always)]
            pub fn try_make(value: std::sync::Arc<str>) -> Result<Self, ()> {
                return match Self::__typekin_check(&*value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(
                        <std::sync::Arc<str> as From<&str>>::from(value),
                    )),
                    Err(error) => Err(error),
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn into_inner(self) -> std::sync::Arc<str> {
                return self.0;
            }
            #[doc = r" The text."]
            #[must_use]
            #[inline(always)]
            pub fn raw(&self) -> &str {
                return &*self.0;
            }
        }
        impl MyLabel {
            #[doc = r" The literal macro's check: the text's proof when"]
            #[doc = r" validation admits it."]
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn __typekin_literal(
                value: &'static str
            ) -> Option<__MyLabelLiteral> {
                return if 1u64 <= value.len() as u64
                    && value.len() as u64 <= 64u64
                {
                    Some(__MyLabelLiteral(value))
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
            pub fn __typekin_literal_proven(proof: __MyLabelLiteral) -> Self {
                debug_assert!(
                    Self::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return Self(<std::sync::Arc<str> as From<&str>>::from(
                    proof.0,
                ));
            }
        }
        impl MyLabel {
            #[must_use]
            #[inline(always)]
            pub fn as_str(&self) -> &str {
                return &*self.0;
            }
            #[must_use]
            #[inline(always)]
            pub fn as_bytes(&self) -> &[u8] {
                return (&*self.0).as_bytes();
            }
            #[must_use]
            #[inline(always)]
            pub fn len(&self) -> usize {
                return (&*self.0).len();
            }
            #[must_use]
            #[inline(always)]
            pub fn is_empty(&self) -> bool {
                return (&*self.0).is_empty();
            }
        }
        impl AsRef<str> for MyLabel {
            #[inline(always)]
            fn as_ref(&self) -> &str {
                return &*self.0;
            }
        }
        impl AsRef<[u8]> for MyLabel {
            #[inline(always)]
            fn as_ref(&self) -> &[u8] {
                return (&*self.0).as_bytes();
            }
        }
        impl core::borrow::Borrow<str> for MyLabel {
            #[inline(always)]
            fn borrow(&self) -> &str {
                return &*self.0;
            }
        }
        impl core::ops::Deref for MyLabel {
            type Target = str;
            #[inline(always)]
            fn deref(&self) -> &Self::Target {
                return &*self.0;
            }
        }
        impl core::fmt::Debug for MyLabel {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return formatter
                    .debug_tuple("MyLabel")
                    .field(&&*self.0)
                    .finish();
            }
        }
        impl core::hash::Hash for MyLabel {
            #[inline(always)]
            fn hash<__H>(
                &self,
                state: &mut __H,
            ) where
                __H: core::hash::Hasher,
            {
                return core::hash::Hash::hash(&*self.0, state);
            }
        }
        impl PartialEq for MyLabel {
            #[inline(always)]
            fn eq(
                &self,
                that: &Self,
            ) -> bool {
                return &*self.0 == &*that.0;
            }
        }
        impl PartialEq<str> for MyLabel {
            #[inline(always)]
            fn eq(
                &self,
                that: &str,
            ) -> bool {
                return &*self.0 == that;
            }
        }
        impl PartialEq<&str> for MyLabel {
            #[inline(always)]
            fn eq(
                &self,
                that: &&str,
            ) -> bool {
                return &*self.0 == *that;
            }
        }
        impl Eq for MyLabel {}
        impl PartialOrd for MyLabel {
            #[inline(always)]
            fn partial_cmp(
                &self,
                that: &Self,
            ) -> Option<core::cmp::Ordering> {
                return Some(self.cmp(that));
            }
        }
        impl Ord for MyLabel {
            #[inline(always)]
            fn cmp(
                &self,
                that: &Self,
            ) -> core::cmp::Ordering {
                return (&*self.0).cmp(&*that.0);
            }
        }
        impl From<MyLabel> for std::sync::Arc<str> {
            #[inline(always)]
            fn from(value: MyLabel) -> Self {
                return value.into_inner();
            }
        }
        impl core::str::FromStr for MyLabel {
            type Err = ();
            #[inline(always)]
            fn from_str(text: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(text) {
                    Ok(()) => Ok(Self(
                        <std::sync::Arc<str> as From<&str>>::from(text),
                    )),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for MyLabel {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::__typekin_check(value) {
                    Ok(()) => Ok(Self(
                        <std::sync::Arc<str> as From<&str>>::from(value),
                    )),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for MyLabel {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::__typekin_check(value.as_str()) {
                    Ok(()) => Ok(Self(
                        <std::sync::Arc<str> as From<String>>::from(value),
                    )),
                    Err(error) => Err(error),
                };
            }
        }
        impl core::fmt::Display for MyLabel {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(&*self.0, formatter);
            }
        }
        impl MyLabel {
            #[doc = r" The literals this type admits, for `typekin` friends of"]
            #[doc = r" other text types; `None` without a literal `domain` or"]
            #[doc = r" with a visible field."]
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            #[doc = r" The least and greatest byte length of this type's"]
            #[doc = r" texts, for `typekin` friends; every length without"]
            #[doc = r" `len` or with a visible field."]
            pub const TEXT_LENGTH: (u64, u64) = (1u64, 64u64);
            #[doc = r" The characters this type's texts hold, as sorted"]
            #[doc = r" inclusive ranges of code points, for `typekin` friends;"]
            #[doc = r" every character without character constraints or with a"]
            #[doc = r" visible field."]
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            #[doc = " This type's owner, for `typekin` friends: `0` `String`, `1` `Box<str>`, `2` `Arc<str>`, `3` `&'static str`."]
            pub const TEXT_OWNER: u8 = 2u8;
        }
    };
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        #[allow(unused_imports)]
        use super::*;
        trait __TextMake {
            fn make_text(self) -> MyLabel;

            fn try_make_text(self) -> Result<MyLabel, ()>;
        }
        impl MyLabel {
            #[doc(hidden)]
            const __TYPEKIN_TEXT_IMPLIED_0: bool = 1u64
                <= <MyStage>::TEXT_LENGTH.0
                && <MyStage>::TEXT_LENGTH.1 <= 64u64
                || match <MyStage>::TEXT_VALUES {
                    None => false,
                    Some(__values @ _) => {
                        let mut __index = 0;
                        let mut __every = true;
                        while __index < __values.len() {
                            if !(1u64 <= __values[__index].len() as u64
                                && __values[__index].len() as u64 <= 64u64)
                            {
                                __every = false;
                            }
                            __index += 1;
                        }
                        __every
                    }
                };
        }
        const _: bool = MyLabel::__TYPEKIN_TEXT_IMPLIED_0;
        trait __TextOwnerInto {
            fn into_owner(self) -> Arc<str>;
        }
        impl __TextOwnerInto for String {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return <Arc<str> as From<String>>::from(self);
            }
        }
        impl __TextOwnerInto for Box<str> {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return <Arc<str> as From<Box<str>>>::from(self);
            }
        }
        impl __TextOwnerInto for Arc<str> {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return self;
            }
        }
        impl __TextOwnerInto for &'static str {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return <Arc<str> as From<&str>>::from(self);
            }
        }
        impl __TextMake for MyStage {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> MyLabel {
                let __value =
                    __TextOwnerInto::into_owner(<MyStage>::into_inner(self));
                if MyLabel::__TYPEKIN_TEXT_IMPLIED_0 {
                    return MyLabel(__value);
                }
                return match MyLabel::try_make(__value) {
                    Ok(__value @ _) => __value,
                    Err(_) => {
                        core::panic!("MyLabel: friend value rejected by len")
                    }
                };
            }
            #[inline(always)]
            fn try_make_text(self) -> Result<MyLabel, ()> {
                let __value =
                    __TextOwnerInto::into_owner(<MyStage>::into_inner(self));
                if MyLabel::__TYPEKIN_TEXT_IMPLIED_0 {
                    return Ok(MyLabel(__value));
                }
                return MyLabel::try_make(__value);
            }
        }
        impl MyLabel {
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
    };
}
#[allow(unused_imports)]
pub use __my_label::__MyLabelLiteral;
#[allow(unused_imports)]
pub use __my_label::MyLabel;
#[allow(unused_imports)]
pub use __my_label::my_label;
const _: fn(MyLabel) -> Arc<str> = MyLabel::into_inner;

const fn tag_len(tag: &MyTag) -> usize {
    return tag.len();
}

pub struct MyHeadline<'a>(pub &'a str);

fn into_my_tag(source: MyHeadline) -> String {
    return source
        .0
        .split(':')
        .next()
        .expect("missing tag in headline")
        .to_string()
        .to_lowercase();
}

fn main() {
    fn assert_panics<T>(f: impl FnOnce() -> T + std::panic::UnwindSafe) {
        std::panic::set_hook(Box::new(move |_| {}));
        let result = std::panic::catch_unwind(f);
        let _ = std::panic::take_hook();
        assert!(result.is_err());
    }

    let it = my_tag!("draft");
    assert_eq!(tag_len(&it), 5);
    let it = it.try_replace_range(.., "published").unwrap();

    assert!(it.clone().try_clear().is_err());
    println!("empty text rejected: true");

    assert_panics(|| it.clone() + "-foo");
    println!("invalid suffix rejected: true");

    assert_panics(|| MyTag::of(MyHeadline("draft bad friend")));
    println!("from invalid friend rejected: true");
    assert!(MyTag::try_of(MyHeadline("draft bad friend")).is_err());
    println!("try_of invalid friend: Err");

    let stage = DRAFT;
    assert_eq!(MyStage::try_make("final").ok(), None);
    let label = MyLabel::of(stage);
    let shared = label.clone();
    println!("stage: {stage}, label: {shared}, len: {}", label.len());

    let that = MyHeadline("Archive: something happened");
    println!("from valid friend: {}", MyTag::of(that));
    println!("from valid string op: `{}`", it.clone() + "-new");
}
