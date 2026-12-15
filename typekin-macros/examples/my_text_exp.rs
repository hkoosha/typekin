// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
use std::sync::Arc;

#[doc(hidden)]
mod my_tag {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct MyTag(String);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct MyTagLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_my_tag_d7124a1c67cda21a {
        (const $value: expr) => {
            {
                let value = MyTag::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match MyTag::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_d7124a1c67cda21a();
                value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match MyTag::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                        };
                        proof
                    };
                };
                let value = MyTag::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match MyTag::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_d7124a1c67cda21a();
                value
            }
        };
    }
    #[doc = " A compile-time checked [`MyTag`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_my_tag_d7124a1c67cda21a as my_tag;
    #[allow(clippy::multiple_bound_locations)]
    impl MyTag {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_d7124a1c67cda21a(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl MyTag {
            #[inline]
            fn typekin_check(value: &str) -> Result<(), ()> {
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
        impl MyTag {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<MyTagLiteral> {
                const fn same(
                    lhs: &str,
                    rhs: &str,
                ) -> bool {
                    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                    if lhs.len() != rhs.len() {
                        return false;
                    }
                    let mut index = 0;
                    while index < lhs.len() {
                        if lhs[index] != rhs[index] {
                            return false;
                        }
                        index += 1;
                    }
                    return true;
                }
                return if same(value, "draft")
                    || same(value, "published")
                    || same(value, "published-new")
                    || same(value, "archive")
                    || same(value, "-")
                {
                    Some(MyTagLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn typekin_literal_proven(proof: MyTagLiteral) -> Self {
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
                return match Self::typekin_check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for MyTag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for MyTag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match Self::typekin_check(value.as_str()) {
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
            pub const TEXT_VALUES: Option<&'static [&'static str]> = Some(&[
                "draft",
                "published",
                "published-new",
                "archive",
                "-",
            ]);
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            pub const TEXT_OWNER: u8 = 0u8;
        }
        impl typekin::proof::Published for MyTag {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for MyTag {}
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
            fn make_text(self) -> MyTag;

            fn try_make_text(self) -> Result<MyTag, ()>;
        }
        impl TextMake for MyHeadline<'_> {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> MyTag {
                let value = into_my_tag(self);
                return match MyTag::try_make(value) {
                    Ok(value @ _) => value,
                    Err(_) => {
                        core::panic!(
                            "MyTag: friend value not in {{\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}}"
                        )
                    }
                };
            }
            #[inline(always)]
            fn try_make_text(self) -> Result<MyTag, ()> {
                let value = into_my_tag(self);
                return MyTag::try_make(value);
            }
        }
        impl MyTag {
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
pub use my_tag::MyTag;
#[allow(unused_imports)]
pub use my_tag::MyTagLiteral;
#[allow(unused_imports)]
pub use my_tag::my_tag;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod typekin_marker_tree_for_MyTag {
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
pub use typekin_marker_tree_for_MyTag::Invalid;
#[allow(unused_imports)]
pub use typekin_marker_tree_for_MyTag::TextState;
#[allow(unused_imports)]
pub use typekin_marker_tree_for_MyTag::Valid;
const _: fn(MyTag) -> String = MyTag::into_inner;

#[doc(hidden)]
mod my_stage {
    #[repr(transparent)]
    #[derive(::core::clone::Clone, ::core::marker::Copy)]
    #[doc = " Text borrowed for `\'static`: `Copy`, and `try_make` and the literal"]
    #[doc = " macro work in constants."]
    pub struct MyStage(&'static str);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct MyStageLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_my_stage_bc0c749263618b60 {
        (const $value: expr) => {
            {
                let value = MyStage::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match MyStage::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_bc0c749263618b60();
                value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match MyStage::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                        };
                        proof
                    };
                };
                let value = MyStage::typekin_literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let proof = match MyStage::typekin_literal($value){
                            ::core::option::Option::Some(proof@_) => proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                        };
                        proof
                    }
                });
                value.typekin_lit_bc0c749263618b60();
                value
            }
        };
    }
    #[doc = " A compile-time checked [`MyStage`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_my_stage_bc0c749263618b60 as my_stage;
    #[allow(clippy::multiple_bound_locations)]
    impl MyStage {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_bc0c749263618b60(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl MyStage {
            #[inline]
            const fn typekin_check(value: &str) -> Result<(), ()> {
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
                    let mut index = 0;
                    while index < lhs.len() {
                        if lhs[index] != rhs[index] {
                            return false;
                        }
                        index += 1;
                    }
                    return true;
                }
                same(value, "draft") || same(value, "published")
            }
            #[inline(always)]
            pub const fn try_make(value: &'static str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn into_inner(self) -> &'static str {
                return self.0;
            }
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> &'static str {
                return self.0;
            }
        }
        impl MyStage {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<MyStageLiteral> {
                const fn same(
                    lhs: &str,
                    rhs: &str,
                ) -> bool {
                    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
                    if lhs.len() != rhs.len() {
                        return false;
                    }
                    let mut index = 0;
                    while index < lhs.len() {
                        if lhs[index] != rhs[index] {
                            return false;
                        }
                        index += 1;
                    }
                    return true;
                }
                return if same(value, "draft") || same(value, "published") {
                    Some(MyStageLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal_proven(proof: MyStageLiteral) -> Self {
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
            pub const TEXT_VALUES: Option<&'static [&'static str]> = Some(&[
                "draft",
                "published",
            ]);
            pub const TEXT_LENGTH: (u64, u64) = (0u64, usize::MAX as u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            pub const TEXT_OWNER: u8 = 3u8;
        }
        impl typekin::proof::Published for MyStage {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for MyStage {}
    };
}
#[allow(unused_imports)]
pub use my_stage::MyStage;
#[allow(unused_imports)]
pub use my_stage::MyStageLiteral;
#[allow(unused_imports)]
pub use my_stage::my_stage;
const _: fn(MyStage) -> &'static str = MyStage::into_inner;

pub const DRAFT: MyStage = my_stage!("draft");

#[doc(hidden)]
mod my_label {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    #[doc = " Text in a shared allocation: a clone does not copy it."]
    pub struct MyLabel(std::sync::Arc<str>);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct MyLabelLiteral(&'static str);

    #[doc(hidden)]
    #[macro_export]
    macro_rules! typekin_my_label_2da2ce22ee565904 {
        (const $value: expr) => {{
            let value = MyLabel::typekin_literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let proof = match MyLabel::typekin_literal($value) {
                            ::core::option::Option::Some(proof @ _) => proof,
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "MyLabel: literal rejected by len: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        proof
                    }
                },
            );
            value.typekin_lit_2da2ce22ee565904();
            value
        }};
        ($value: expr) => {{
            const _: () = {
                {
                    #[allow(clippy::redundant_pattern)]
                    let proof = match MyLabel::typekin_literal($value) {
                        ::core::option::Option::Some(proof @ _) => proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "MyLabel: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    proof
                };
            };
            let value = MyLabel::typekin_literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let proof = match MyLabel::typekin_literal($value) {
                            ::core::option::Option::Some(proof @ _) => proof,
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "MyLabel: literal rejected by len: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        proof
                    }
                },
            );
            value.typekin_lit_2da2ce22ee565904();
            value
        }};
    }
    #[doc = " A compile-time checked [`MyLabel`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use typekin_my_label_2da2ce22ee565904 as my_label;
    #[allow(clippy::multiple_bound_locations)]
    impl MyLabel {
        #[doc(hidden)]
        #[inline(always)]
        pub const fn typekin_lit_2da2ce22ee565904(&self) {}
    }
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::redundant_pattern)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl MyLabel {
            #[inline]
            fn typekin_check(value: &str) -> Result<(), ()> {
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
                return match Self::typekin_check(&*value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match Self::typekin_check(value) {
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
            #[must_use]
            #[inline(always)]
            pub fn raw(&self) -> &str {
                return &*self.0;
            }
        }
        impl MyLabel {
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub const fn typekin_literal(
                value: &'static str
            ) -> Option<MyLabelLiteral> {
                return if 1u64 <= value.len() as u64
                    && value.len() as u64 <= 64u64
                {
                    Some(MyLabelLiteral(value))
                }
                else {
                    None
                };
            }
            #[doc(hidden)]
            #[must_use]
            #[inline(always)]
            pub fn typekin_literal_proven(proof: MyLabelLiteral) -> Self {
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
            fn hash<H>(
                &self,
                state: &mut H,
            ) where
                H: core::hash::Hasher,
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
                return match Self::typekin_check(text) {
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
                return match Self::typekin_check(value) {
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
                return match Self::typekin_check(value.as_str()) {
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
            pub const TEXT_VALUES: Option<&'static [&'static str]> = None;
            pub const TEXT_LENGTH: (u64, u64) = (1u64, 64u64);
            pub const TEXT_CHARS: &'static [(u32, u32)] = &[(0x0, 0x10FFFF)];
            pub const TEXT_OWNER: u8 = 2u8;
        }
        impl typekin::proof::Published for MyLabel {
            type Trust = typekin::proof::VouchedBy<Self>;
        }
        unsafe impl typekin::proof::Vouched for MyLabel {}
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
            fn make_text(self) -> MyLabel;

            fn try_make_text(self) -> Result<MyLabel, ()>;
        }
        impl MyLabel {
            #[doc(hidden)]
            const TYPEKIN_TEXT_IMPLIED_0: bool = 1u64
                <= <MyStage>::TEXT_LENGTH.0
                && <MyStage>::TEXT_LENGTH.1 <= 64u64
                || match <MyStage>::TEXT_VALUES {
                    None => false,
                    Some(values @ _) => {
                        let mut index = 0;
                        let mut every = true;
                        while index < values.len() {
                            if !(1u64 <= values[index].len() as u64
                                && values[index].len() as u64 <= 64u64)
                            {
                                every = false;
                            }
                            index += 1;
                        }
                        every
                    }
                };
        }
        const _: bool = MyLabel::TYPEKIN_TEXT_IMPLIED_0;
        trait TextOwnerInto {
            fn into_owner(self) -> Arc<str>;
        }
        impl TextOwnerInto for String {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return <Arc<str> as From<String>>::from(self);
            }
        }
        impl TextOwnerInto for Box<str> {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return <Arc<str> as From<Box<str>>>::from(self);
            }
        }
        impl TextOwnerInto for Arc<str> {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return self;
            }
        }
        impl TextOwnerInto for &'static str {
            #[inline(always)]
            fn into_owner(self) -> Arc<str> {
                return <Arc<str> as From<&str>>::from(self);
            }
        }
        impl TextMake for MyStage {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> MyLabel {
                let value =
                    TextOwnerInto::into_owner(<MyStage>::into_inner(self));
                if typekin::proof::vouched::<MyStage>()
                    && MyLabel::TYPEKIN_TEXT_IMPLIED_0
                {
                    return MyLabel(value);
                }
                return match MyLabel::try_make(value) {
                    Ok(value @ _) => value,
                    Err(_) => {
                        core::panic!("MyLabel: friend value rejected by len")
                    }
                };
            }
            #[inline(always)]
            fn try_make_text(self) -> Result<MyLabel, ()> {
                let value =
                    TextOwnerInto::into_owner(<MyStage>::into_inner(self));
                if typekin::proof::vouched::<MyStage>()
                    && MyLabel::TYPEKIN_TEXT_IMPLIED_0
                {
                    return Ok(MyLabel(value));
                }
                return MyLabel::try_make(value);
            }
        }
        impl MyLabel {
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
pub use my_label::MyLabel;
#[allow(unused_imports)]
pub use my_label::MyLabelLiteral;
#[allow(unused_imports)]
pub use my_label::my_label;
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
