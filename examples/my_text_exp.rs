#[doc(hidden)]
mod __my_tag {
    #[repr(transparent)]
    #[derive(::core::clone::Clone)]
    pub struct MyTag(String);

    #[allow(unused_imports)]
    use super::*;
    #[allow(dead_code)]
    #[allow(unused_qualifications)]
    const _: () = {
        impl MyTag {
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
                return self.0.as_bytes();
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
        impl core::fmt::Display for MyTag {
            #[inline(always)]
            fn fmt(
                &self,
                formatter: &mut core::fmt::Formatter<'_>,
            ) -> core::fmt::Result {
                return core::fmt::Display::fmt(self.0.as_str(), formatter);
            }
        }
        trait TextMake {
            fn make_text(self) -> MyTag;
        }
        impl TextMake for MyHeadline<'_> {
            #[inline(always)]
            #[track_caller]
            fn make_text(self) -> MyTag {
                let value = into_my_tag(self);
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
                T: TextMake,
            {
                return TextMake::make_text(value);
            }
        }
        impl MyTag {
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_VALUES: Option<
                &'static [&'static str],
            > = Some(&[
                "draft",
                "published",
                "published-new",
                "archive",
                "-",
            ]);
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LAX: bool = false;
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_LENGTH: (usize, usize) =
                (0, usize::MAX);
            #[doc(hidden)]
            pub const __TYPEKIN_TEXT_V1_CHARS: &'static [(u32, u32)] =
                &[(0x0, 0x10FFFF)];
        }
    };
}
#[allow(unused_imports)]
pub use __my_tag::MyTag;
#[doc(hidden)]
#[allow(dead_code)]
#[allow(non_snake_case)]
mod __typekin_marker_tree_for_MyTag {
    #[allow(unused_imports)]
    use super::*;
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

const fn tag_len(tag: &MyTag) -> usize {
    return tag.len();
}

pub struct MyHeadline<'a>(pub &'a str);

fn into_my_tag(source: MyHeadline) -> String {
    return source
        .0
        .splitn(2, ':')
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

    let it = MyTag::try_make("draft".to_string()).unwrap();
    assert_eq!(tag_len(&it), 5);
    let it = it.try_replace_range(.., "published").unwrap();

    assert!(it.clone().try_clear().is_err());
    println!("empty text rejected: true");

    assert_panics(|| it.clone() + "-foo");
    println!("invalid suffix rejected: true");

    assert_panics(|| MyTag::of(MyHeadline("draft bad friend")));
    println!("from invalid friend rejected: true");

    let that = MyHeadline("Archive: something happened");
    println!("from valid friend: {}", MyTag::of(that));
    println!("from valid string op: `{}`", it.clone() + "-new");
}
