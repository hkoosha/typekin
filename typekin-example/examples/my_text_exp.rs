// Expanded by `just expand`: generated code as source, which lints
// typekin's macro output is exempt from would otherwise reach.
#![allow(clippy::all, unused, non_shorthand_field_patterns)]
use std::sync::Arc;

use typekin::prelude::*;

#[doc(hidden)]
mod __my_tag {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    pub struct MyTag(String);

    #[allow(dead_code)]
    trait MarkerTreeRoot {}
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[allow(dead_code)]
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
    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct __MyTagLiteral(&'static str);

    #[doc(hidden)]
    pub struct MyTagItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_my_tag_d7124a1c67cda21a {
        (const $value: expr) => {
            {
                let __value = MyTag::__TYPEKIN.literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let __proof = match MyTag::__TYPEKIN.literal($value){
                            ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                        };
                        __proof
                    }
                });
                const _: () =  ::core::assert!(<MyTag as ::typekin::proof::TextKin> ::DOMAIN.declaration()==15497530753596367386u64);
                __value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let __proof = match MyTag::__TYPEKIN.literal($value){
                            ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                        };
                        __proof
                    };
                };
                let __value = MyTag::__TYPEKIN.literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let __proof = match MyTag::__TYPEKIN.literal($value){
                            ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyTag: literal not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}: ", ::core::stringify!($value)),),
                        };
                        __proof
                    }
                });
                const _: () =  ::core::assert!(<MyTag as ::typekin::proof::TextKin> ::DOMAIN.declaration()==15497530753596367386u64);
                __value
            }
        };
    }
    #[doc = " A compile-time checked [`MyTag`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_my_tag_d7124a1c67cda21a as my_tag;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl MyTagItems {
            #[inline]
            fn check(value: &str) -> Result<(), ()> {
                return if MyTagItems::is_valid(value) {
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
        }
        impl MyTag {
            #[inline(always)]
            pub fn try_make(value: String) -> Result<Self, ()> {
                return match MyTagItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match MyTagItems::check(value) {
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
        impl typekin::facet::Typekin for MyTag {
            type Raw = String;
            type Error = ();
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str = "MyTag: value not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}";
            const FAILURE_RESULT: &'static str = "MyTag: operation result not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}";
            const FAILURE_MAP: &'static str = "MyTag: map result not in {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}";
            const FAILURE_OVERFLOW: &'static str = "MyTag: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyTag: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyTag: text not ";
            #[inline(always)]
            fn try_construct(it: String) -> Result<Self, ()> {
                let value = it;
                return match MyTagItems::check(value.as_str()) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> String {
                return self.0;
            }
        }
        impl typekin::facet::Text for MyTag {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0.as_str();
            }
        }
        impl typekin::facet::TextString for MyTag {
            #[inline(always)]
            fn as_string(&self) -> &String {
                return &self.0;
            }
        }
        impl typekin::facet::TextEdit for MyTag {}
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
                return match MyTagItems::check(text) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(text))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<&str> for MyTag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: &str) -> Result<Self, ()> {
                return match MyTagItems::check(value) {
                    Ok(()) => Ok(Self(<String as From<&str>>::from(value))),
                    Err(error) => Err(error),
                };
            }
        }
        impl TryFrom<String> for MyTag {
            type Error = ();
            #[inline(always)]
            fn try_from(value: String) -> Result<Self, ()> {
                return match MyTagItems::check(value.as_str()) {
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
        pub struct Token;

        impl typekin::facet::Seal<MyTag, Token> for super::MyHeadline<'_> {
            #[inline(always)]
            fn conversion(self) -> String {
                return super::into_my_tag(self);
            }
        }
        impl typekin::facet::TryMake<MyTag, Token> for super::MyHeadline<'_> {
            type Rejection = ();
            #[inline(always)]
            fn try_make(self) -> Result<MyTag, ()> {
                let value = super::into_my_tag(self);
                return MyTag::try_make(value);
            }
        }
        impl typekin::facet::Make<MyTag, Token> for super::MyHeadline<'_> {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> MyTag {
                let value = super::into_my_tag(self);
                return match MyTag::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!(
                            "MyTag: friend value not in {{\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}}"
                        )
                    }
                };
            }
        }
        impl MyTag {
            #[allow(private_bounds)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(value: T) -> Self
            where
                T: typekin::facet::Make<MyTag, Token>,
            {
                return <T as typekin::facet::Make<MyTag, Token>>::make(value);
            }
            #[allow(private_bounds)]
            #[inline(always)]
            pub fn try_of<T>(value: T) -> Result<Self, ()>
            where
                T: typekin::facet::TryMake<MyTag, Token, Rejection = ()>,
            {
                return <T as typekin::facet::TryMake<MyTag, Token>>::try_make(
                    value,
                );
            }
        }
        impl typekin::proof::TextKin for MyTag {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain:: <MyTag> ::new(typekin::proof::TextOwner::String).with_values(&["draft", "published", "published-new", "archive", "-"]).with_domain_dsl("domain = {\"draft\", \"published\", \"published-new\", \"archive\", \"-\"}").with_declaration(15497530753596367386u64).vouched()
            };
        }
        impl MyTag {
            #[doc(hidden)]
            pub const __TYPEKIN: MyTagItems = MyTagItems;
        }
        impl MyTagItems {
            #[must_use]
            #[inline(always)]
            pub const fn literal(
                &self,
                value: &'static str,
            ) -> Option<__MyTagLiteral> {
                return if typekin::proof::internal::hot::same(value, "draft")
                    || typekin::proof::internal::hot::same(value, "published")
                    || typekin::proof::internal::hot::same(
                        value,
                        "published-new",
                    )
                    || typekin::proof::internal::hot::same(value, "archive")
                    || typekin::proof::internal::hot::same(value, "-")
                {
                    Some(__MyTagLiteral(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub fn literal_proven(
                &self,
                proof: __MyTagLiteral,
            ) -> MyTag {
                debug_assert!(
                    self::MyTagItems::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return MyTag(<String as From<&str>>::from(proof.0));
            }
        }
    };
}
#[allow(unused_imports)]
pub use __my_tag::__MyTagLiteral;
#[allow(unused_imports)]
pub use __my_tag::Invalid;
#[allow(unused_imports)]
pub use __my_tag::MyTag;
#[allow(unused_imports)]
pub use __my_tag::TextState;
#[allow(unused_imports)]
pub use __my_tag::Valid;
#[allow(unused_imports)]
pub use __my_tag::my_tag;
const _: fn(MyTag) -> String = MyTag::into_inner;

#[doc(hidden)]
mod __my_stage {
    #[repr(transparent)]
    #[derive(
        ::core::clone::Clone,
        ::core::marker::Copy,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = " Text borrowed for `\'static`: `Copy`, and `try_make` and the literal"]
    #[doc = " macro work in constants."]
    pub struct MyStage(&'static str);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct __MyStageLiteral(&'static str);

    #[doc(hidden)]
    pub struct MyStageItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_my_stage_bc0c749263618b60 {
        (const $value: expr) => {
            {
                let __value = MyStage::__TYPEKIN.literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let __proof = match MyStage::__TYPEKIN.literal($value){
                            ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                        };
                        __proof
                    }
                });
                const _: () =  ::core::assert!(<MyStage as ::typekin::proof::TextKin> ::DOMAIN.declaration()==13550333550932364128u64);
                __value
            }
        };
        ($value: expr) => {
            {
                const _: () = {
                    {
                        #[allow(clippy::redundant_pattern)]let __proof = match MyStage::__TYPEKIN.literal($value){
                            ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                        };
                        __proof
                    };
                };
                let __value = MyStage::__TYPEKIN.literal_proven(const {
                    {
                        #[allow(clippy::redundant_pattern)]let __proof = match MyStage::__TYPEKIN.literal($value){
                            ::core::option::Option::Some(__proof@_) => __proof, ::core::option::Option::None =>  ::core::panic!("{}", ::core::concat!("MyStage: literal not in {\"draft\", \"published\"}: ", ::core::stringify!($value)),),
                        };
                        __proof
                    }
                });
                const _: () =  ::core::assert!(<MyStage as ::typekin::proof::TextKin> ::DOMAIN.declaration()==13550333550932364128u64);
                __value
            }
        };
    }
    #[doc = " A compile-time checked [`MyStage`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_my_stage_bc0c749263618b60 as my_stage;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl MyStageItems {
            #[inline]
            const fn check(value: &str) -> Result<(), ()> {
                return if MyStageItems::is_valid(value) {
                    Ok(())
                }
                else {
                    Err(())
                };
            }
            #[must_use]
            #[inline(always)]
            const fn is_valid(value: &str) -> bool {
                typekin::proof::internal::hot::same(value, "draft")
                    || typekin::proof::internal::hot::same(value, "published")
            }
        }
        impl MyStage {
            #[inline(always)]
            pub const fn try_make(value: &'static str) -> Result<Self, ()> {
                return match MyStageItems::check(value) {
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
        impl typekin::facet::Typekin for MyStage {
            type Raw = &'static str;
            type Error = ();
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "MyStage: value not in {\"draft\", \"published\"}";
            const FAILURE_RESULT: &'static str =
                "MyStage: operation result not in {\"draft\", \"published\"}";
            const FAILURE_MAP: &'static str =
                "MyStage: map result not in {\"draft\", \"published\"}";
            const FAILURE_OVERFLOW: &'static str =
                "MyStage: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyStage: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyStage: text not ";
            #[inline(always)]
            fn try_construct(it: &'static str) -> Result<Self, ()> {
                let value = it;
                return match MyStageItems::check(value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> &'static str {
                return self.0;
            }
        }
        impl typekin::facet::Text for MyStage {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return self.0;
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
        impl typekin::proof::TextKin for MyStage {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain::<MyStage>::new(
                    typekin::proof::TextOwner::StaticStr,
                )
                .with_values(&[
                    "draft",
                    "published",
                ])
                .with_domain_dsl("domain = {\"draft\", \"published\"}")
                .with_declaration(13550333550932364128u64)
                .vouched()
            };
        }
        impl MyStage {
            #[doc(hidden)]
            pub const __TYPEKIN: MyStageItems = MyStageItems;
        }
        impl MyStageItems {
            #[must_use]
            #[inline(always)]
            pub const fn literal(
                &self,
                value: &'static str,
            ) -> Option<__MyStageLiteral> {
                return if typekin::proof::internal::hot::same(value, "draft")
                    || typekin::proof::internal::hot::same(value, "published")
                {
                    Some(__MyStageLiteral(value))
                }
                else {
                    None
                };
            }
            #[must_use]
            #[inline(always)]
            pub const fn literal_proven(
                &self,
                proof: __MyStageLiteral,
            ) -> MyStage {
                debug_assert!(
                    self::MyStageItems::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return MyStage(proof.0);
            }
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
    #[derive(
        ::core::clone::Clone,
        ::core::cmp::PartialEq,
        ::core::cmp::Eq,
        ::core::cmp::PartialOrd,
        ::core::cmp::Ord,
    )]
    #[doc = " Text in a shared allocation: a clone does not copy it."]
    pub struct MyLabel(std::sync::Arc<str>);

    #[doc(hidden)]
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    pub struct __MyLabelLiteral(&'static str);

    #[doc(hidden)]
    pub struct MyLabelItems;

    #[doc(hidden)]
    #[macro_export]
    macro_rules! __typekin_my_label_2da2ce22ee565904 {
        (const $value: expr) => {{
            let __value = MyLabel::__TYPEKIN.literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let __proof = match MyLabel::__TYPEKIN.literal($value) {
                            ::core::option::Option::Some(__proof @ _) => {
                                __proof
                            }
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "MyLabel: literal rejected by len: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        __proof
                    }
                },
            );
            const _: () = ::core::assert!(
                <MyLabel as ::typekin::proof::TextKin>::DOMAIN.declaration()
                    == 3288417327356729604u64
            );
            __value
        }};
        ($value: expr) => {{
            const _: () = {
                {
                    #[allow(clippy::redundant_pattern)]
                    let __proof = match MyLabel::__TYPEKIN.literal($value) {
                        ::core::option::Option::Some(__proof @ _) => __proof,
                        ::core::option::Option::None => ::core::panic!(
                            "{}",
                            ::core::concat!(
                                "MyLabel: literal rejected by len: ",
                                ::core::stringify!($value)
                            ),
                        ),
                    };
                    __proof
                };
            };
            let __value = MyLabel::__TYPEKIN.literal_proven(
                const {
                    {
                        #[allow(clippy::redundant_pattern)]
                        let __proof = match MyLabel::__TYPEKIN.literal($value) {
                            ::core::option::Option::Some(__proof @ _) => {
                                __proof
                            }
                            ::core::option::Option::None => ::core::panic!(
                                "{}",
                                ::core::concat!(
                                    "MyLabel: literal rejected by len: ",
                                    ::core::stringify!($value)
                                ),
                            ),
                        };
                        __proof
                    }
                },
            );
            const _: () = ::core::assert!(
                <MyLabel as ::typekin::proof::TextKin>::DOMAIN.declaration()
                    == 3288417327356729604u64
            );
            __value
        }};
    }
    #[doc = " A compile-time checked [`MyLabel`] literal."]
    #[doc(inline)]
    #[allow(unused_imports)]
    pub use __typekin_my_label_2da2ce22ee565904 as my_label;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    #[allow(clippy::self_named_constructors)]
    #[allow(clippy::diverging_sub_expression)]
    #[allow(clippy::multiple_bound_locations)]
    const _: () = {
        impl MyLabelItems {
            #[inline]
            fn check(value: &str) -> Result<(), ()> {
                return if MyLabelItems::is_valid(value) {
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
        }
        impl MyLabel {
            #[inline(always)]
            pub fn try_make(value: std::sync::Arc<str>) -> Result<Self, ()> {
                return match MyLabelItems::check(&*value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            pub fn try_from_str(value: &str) -> Result<Self, ()> {
                return match MyLabelItems::check(value) {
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
        impl typekin::facet::Typekin for MyLabel {
            type Raw = std::sync::Arc<str>;
            type Error = ();
            type Conversions = typekin::facet::conversions::None;
            const FAILURE_VALUE: &'static str =
                "MyLabel: value rejected by len";
            const FAILURE_RESULT: &'static str =
                "MyLabel: operation result rejected by len";
            const FAILURE_MAP: &'static str =
                "MyLabel: map result rejected by len";
            const FAILURE_OVERFLOW: &'static str =
                "MyLabel: arithmetic overflow";
            const FAILURE_DIVISION_BY_ZERO: &'static str =
                "MyLabel: division by zero";
            const FAILURE_SYNTAX: &'static str = "MyLabel: text not ";
            #[inline(always)]
            fn try_construct(it: std::sync::Arc<str>) -> Result<Self, ()> {
                let value = it;
                return match MyLabelItems::check(&*value) {
                    Ok(()) => Ok(Self(value)),
                    Err(error) => Err(error),
                };
            }
            #[inline(always)]
            fn raw(self) -> std::sync::Arc<str> {
                return self.0;
            }
        }
        impl typekin::facet::Text for MyLabel {
            #[inline(always)]
            fn as_str(&self) -> &str {
                return &*self.0;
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
                return match MyLabelItems::check(text) {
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
                return match MyLabelItems::check(value) {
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
                return match MyLabelItems::check(value.as_str()) {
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
        pub struct Token;

        impl MyLabelItems {
            #[doc(hidden)]
            const IMPLIED_0: bool =
                <super::MyStage as typekin::proof::TextKin>::DOMAIN
                    .is_vouched()
                    && typekin::proof::internal::text_within::implies(
                        &<super::MyStage as typekin::proof::TextKin>::DOMAIN,
                        &<MyLabel as typekin::proof::TextKin>::DOMAIN,
                    );
        }
        const _: bool = MyLabelItems::IMPLIED_0;
        const _: () = {
            let _ = &<super::MyStage as typekin::proof::TextKin>::DOMAIN;
        };
        trait TextOwnerInto {
            fn into_owner(self) -> std::sync::Arc<str>;
        }
        impl TextOwnerInto for String {
            #[inline(always)]
            fn into_owner(self) -> std::sync::Arc<str> {
                return <std::sync::Arc<str> as From<String>>::from(self);
            }
        }
        impl TextOwnerInto for Box<str> {
            #[inline(always)]
            fn into_owner(self) -> std::sync::Arc<str> {
                return <std::sync::Arc<str> as From<Box<str>>>::from(self);
            }
        }
        impl TextOwnerInto for std::sync::Arc<str> {
            #[inline(always)]
            fn into_owner(self) -> std::sync::Arc<str> {
                return self;
            }
        }
        impl TextOwnerInto for &'static str {
            #[inline(always)]
            fn into_owner(self) -> std::sync::Arc<str> {
                return <std::sync::Arc<str> as From<&str>>::from(self);
            }
        }
        impl typekin::facet::Seal<MyLabel, Token> for super::MyStage {
            #[inline(always)]
            fn conversion(self) -> std::sync::Arc<str> {
                return TextOwnerInto::into_owner(
                    <super::MyStage>::into_inner(self),
                );
            }
        }
        impl typekin::facet::TryMake<MyLabel, Token> for super::MyStage {
            type Rejection = ();
            #[inline(always)]
            fn try_make(self) -> Result<MyLabel, ()> {
                let value = TextOwnerInto::into_owner(
                    <super::MyStage>::into_inner(self),
                );
                if MyLabelItems::IMPLIED_0 {
                    return Ok(MyLabel(value));
                }
                return MyLabel::try_make(value);
            }
        }
        impl typekin::facet::Make<MyLabel, Token> for super::MyStage {
            #[inline(always)]
            #[track_caller]
            fn make(self) -> MyLabel {
                let value = TextOwnerInto::into_owner(
                    <super::MyStage>::into_inner(self),
                );
                if MyLabelItems::IMPLIED_0 {
                    return MyLabel(value);
                }
                return match MyLabel::try_make(value) {
                    Ok(value) => value,
                    Err(_) => {
                        core::panic!("MyLabel: friend value rejected by len")
                    }
                };
            }
        }
        impl MyLabel {
            #[allow(private_bounds)]
            #[must_use]
            #[inline(always)]
            #[track_caller]
            pub fn of<T>(value: T) -> Self
            where
                T: typekin::facet::Make<MyLabel, Token>,
            {
                return <T as typekin::facet::Make<MyLabel, Token>>::make(
                    value,
                );
            }
            #[allow(private_bounds)]
            #[inline(always)]
            pub fn try_of<T>(value: T) -> Result<Self, ()>
            where
                T: typekin::facet::TryMake<MyLabel, Token, Rejection = ()>,
            {
                return<T as typekin::facet::TryMake<MyLabel, Token> > ::try_make(value);
            }
        }
        impl typekin::proof::TextKin for MyLabel {
            const DOMAIN: typekin::proof::TextDomain<Self> = unsafe {
                typekin::proof::TextDomain::<MyLabel>::new(
                    typekin::proof::TextOwner::ArcStr,
                )
                .with_length(1u64, 64u64)
                .with_domain_dsl("len = 1..=64")
                .with_declaration(3288417327356729604u64)
                .vouched()
            };
        }
        impl MyLabel {
            #[doc(hidden)]
            pub const __TYPEKIN: MyLabelItems = MyLabelItems;
        }
        impl MyLabelItems {
            #[must_use]
            #[inline(always)]
            pub const fn literal(
                &self,
                value: &'static str,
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
            #[must_use]
            #[inline(always)]
            pub fn literal_proven(
                &self,
                proof: __MyLabelLiteral,
            ) -> MyLabel {
                debug_assert!(
                    self::MyLabelItems::is_valid(proof.0),
                    "typekin literal proof violated",
                );
                return MyLabel(<std::sync::Arc<str> as From<&str>>::from(
                    proof.0,
                ));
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
