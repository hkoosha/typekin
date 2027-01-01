use std::str::FromStr;
use std::sync::Arc;

use serde_test::{
    Token,
    assert_de_tokens_error,
    assert_ser_tokens,
    assert_tokens,
};
use typekin::prelude::*;

use crate::fx_text_owners::*;
use crate::*;

#[cfg(test)]
mod domains {
    use typekin::proof::TextOwner;

    use super::*;

    #[test]
    fn string_publishes_its_owner() {
        assert_eq!(StringTag::DOMAIN.owner(), TextOwner::String);
    }

    #[test]
    fn boxed_text_publishes_its_owner() {
        assert_eq!(BoxTag::DOMAIN.owner(), TextOwner::BoxStr);
    }

    #[test]
    fn shared_text_publishes_its_owner() {
        assert_eq!(FacetArc::DOMAIN.owner(), TextOwner::ArcStr);
    }

    #[test]
    fn unvalidated_borrowed_text_publishes_its_owner() {
        assert_eq!(StaticNote::DOMAIN.owner(), TextOwner::StaticStr);
    }
}

#[cfg(test)]
mod construction {
    use super::*;

    #[test]
    fn box_str_text_builds_and_rejects() {
        let (valid, invalid) =
            (Box::<str>::from("abc"), Box::<str>::from("ABC"));
        let this = BoxTag::try_make(valid);
        assert!(this.is_ok(), "abc");
        assert_eq!(&*this.unwrap().into_inner(), "abc");
        assert_eq!(BoxTag::try_make(invalid), Err(()));
    }

    #[test]
    fn arc_str_text_builds_and_rejects() {
        let (valid, invalid) = (Arc::<str>::from("abc"), Arc::<str>::from(""));
        let this = ArcTag::try_make(valid);
        assert!(this.is_ok(), "abc");
        assert_eq!(&*this.unwrap().into_inner(), "abc");
        assert_eq!(ArcTag::try_make(invalid), Err(()));
    }

    #[test]
    fn static_str_text_builds_and_rejects() {
        let (valid, invalid) = ("abc", "a-c");
        let this = StaticTag::try_make(valid);
        assert!(this.is_ok(), "{valid}");
        assert_eq!(this.unwrap().into_inner(), valid);
        assert_eq!(StaticTag::try_make(invalid), Err(()));
    }

    #[test]
    fn owned_texts_build_from_a_borrowed_str() {
        let value = "abc";
        assert_eq!(BoxTag::try_from_str(value).unwrap().as_str(), value);
        assert_eq!(ArcTag::try_from_str(value).unwrap().as_str(), value);
    }

    #[test]
    fn named_errors_report_per_owner() {
        let (proto, code) = ("icmp", "abcde");
        assert_eq!(StaticProto::try_make(proto), Err(StaticProtoError));
        assert_eq!(BoxProto::try_from_str(proto), Err(BoxProtoError));
        let rejected = ArcCode::try_from_str(code).unwrap_err();
        assert_eq!(rejected, ArcCodeError::Length { length: 5 });
        assert_eq!(rejected.to_string(), "ArcCode: length not in 1..=4: 5");
    }
}

#[cfg(test)]
mod reads {
    use super::*;

    #[test]
    fn every_owner_reads_as_str() {
        let boxed = BoxTag::try_from_str("abc").unwrap();
        let shared = ArcTag::try_from_str("abc").unwrap();
        let borrowed = StaticTag::try_make("abc").unwrap();
        assert_eq!((boxed.as_str(), boxed.len()), ("abc", 3));
        assert_eq!(
            (shared.as_bytes(), shared.is_empty()),
            (&b"abc"[..], false)
        );
        assert_eq!((borrowed.as_str(), borrowed.len()), ("abc", 3));
    }

    #[test]
    fn owned_texts_lend_their_text_as_raw() {
        let string = StringTag::try_from_str("abc").unwrap();
        let boxed = BoxTag::try_from_str("abc").unwrap();
        let shared = ArcTag::try_from_str("abc").unwrap();

        let raws: [&str; 3] = [
            string.raw(),
            boxed.raw(),
            shared.raw(),
        ];

        assert_eq!(raws, ["abc"; 3]);
    }

    #[test]
    fn static_text_gives_its_static_str_as_raw_in_a_constant() {
        const RAW: &str = HTTP.raw();

        assert_eq!(RAW, "http");
    }

    #[test]
    fn every_owner_derefs_to_str() {
        let boxed = BoxTag::try_from_str("abc").unwrap();
        let shared = ArcTag::try_from_str("abc").unwrap();
        let borrowed = StaticTag::try_make("abc").unwrap();
        assert!(boxed.starts_with("ab"), "{boxed}");
        assert!(shared.ends_with("bc"), "{shared}");
        assert_eq!(borrowed.to_uppercase(), "ABC");
    }

    #[test]
    fn every_owner_compares_formats_and_hashes_by_text() {
        let (left, right) = (StaticTag::try_make("ab").unwrap(), HTTP);
        assert!(left < right, "{left:?} < {right:?}");
        assert_eq!(format!("{left:?}"), "StaticTag(\"ab\")");
        assert_eq!(
            BoxTag::try_from_str("ab").unwrap(),
            BoxTag::try_from_str("ab").unwrap()
        );
        let set = std::collections::HashSet::from([
            ArcTag::try_from_str("ab").unwrap(),
        ]);
        assert!(set.contains("ab"), "Borrow<str>");
    }

    #[test]
    fn every_owner_equals_a_str() {
        let string = StringTag::try_from_str("abc").unwrap();
        let boxed = BoxTag::try_from_str("abc").unwrap();
        let shared = ArcTag::try_from_str("abc").unwrap();
        let borrowed = StaticTag::try_make("abc").unwrap();
        assert!(string == "abc" && string == *"abc", "{string}");
        assert!(boxed == "abc" && boxed == *"abc", "{boxed}");
        assert!(shared == "abc" && shared == *"abc", "{shared}");
        assert!(borrowed == "abc" && borrowed == *"abc", "{borrowed}");
        assert!(string != "abd" && boxed != *"ab", "{string} {boxed}");
        assert_eq!(shared, "abc");
    }

    #[test]
    fn static_str_text_is_copy() {
        let tag = StaticTag::try_make("abc").unwrap();
        let copy = tag;
        assert_eq!((tag.as_str(), copy.as_str()), ("abc", "abc"));
    }

    #[test]
    fn arc_str_clone_shares_the_allocation() {
        let tag = ArcTag::try_from_str("abc").unwrap();
        let clone = tag.clone();
        assert!(
            Arc::ptr_eq(&tag.into_inner(), &clone.into_inner()),
            "shared"
        );
    }
}

#[cfg(test)]
mod absent {
    use super::*;

    #[test]
    fn non_string_owners_have_no_string_api() {
        assert_no_method!(BoxTag, capacity);
        assert_no_method!(BoxTag, into_bytes);
        assert_no_method!(BoxTag, try_push);
        assert_no_method!(ArcTag, capacity);
        assert_no_method!(ArcTag, try_push_str);
        assert_no_method!(StaticTag, capacity);
        assert_no_method!(StaticTag, try_clear);
        assert_no_method!(StaticTag, map);
        assert_not_impl!(BoxTag: core::ops::Add<&'static str>);
        assert_not_impl!(ArcTag: core::ops::Add<&'static str>);
    }

    #[test]
    fn static_str_text_is_not_built_from_a_borrowed_str() {
        assert_not_impl!(StaticTag: FromStr);
        assert_not_impl!(StaticTag: serde::de::DeserializeOwned);
        assert_no_associated_fn!(StaticTag, try_from_str);
        assert_not_impl!(StaticTag: TryFrom<&'static str>);
        assert_not_impl!(StaticTag: TryFrom<String>);
    }

    #[test]
    fn str_does_not_compare_with_text() {
        assert_not_impl!(str: PartialEq<BoxTag>);
        assert_not_impl!(&'static str: PartialEq<StaticTag>);
    }

    #[test]
    #[allow(non_snake_case, reason = "`EMPTY` is the absent constant")]
    fn owned_texts_other_than_string_have_no_empty_constant() {
        assert_no_associated_fn!(BoxNote, EMPTY);
        assert_no_associated_fn!(ArcNote, EMPTY);
        assert_not_impl!(ArcTag: Copy);
    }
}

#[cfg(test)]
mod from_str {
    use super::*;

    #[test]
    fn owned_texts_parse() {
        let value = "abc";
        assert_eq!(value.parse::<BoxTag>().unwrap().as_str(), value);
        assert_eq!(ArcTag::from_str(value).unwrap().as_str(), value);
        assert_eq!("ABC".parse::<ArcTag>(), Err(()));
    }

    #[test]
    fn parse_reports_the_named_error() {
        let value = "icmp";
        assert_eq!(value.parse::<BoxProto>(), Err(BoxProtoError));
    }
}

#[cfg(test)]
mod try_from {
    use super::*;

    #[test]
    fn string_text_tries_from_str_and_string() {
        let tag = StringTag::try_from("abc").unwrap();
        let owned: StringTag = String::from("abc").try_into().unwrap();
        assert_eq!((tag.as_str(), owned.as_str()), ("abc", "abc"));
        assert_eq!(StringTag::try_from("ABC"), Err(()));
        assert_eq!(StringTag::try_from(String::from("")), Err(()));
    }

    #[test]
    fn box_str_text_tries_from_str_and_string() {
        let tag = BoxTag::try_from("abc").unwrap();
        let owned: BoxTag = String::from("abc").try_into().unwrap();
        assert_eq!((tag.as_str(), owned.as_str()), ("abc", "abc"));
        assert_eq!(BoxTag::try_from("ABC"), Err(()));
        assert_eq!(BoxTag::try_from(String::from("a-c")), Err(()));
    }

    #[test]
    fn arc_str_text_tries_from_str_and_string() {
        let tag = ArcTag::try_from("abc").unwrap();
        let owned: ArcTag = String::from("abc").try_into().unwrap();
        assert_eq!((tag.as_str(), owned.as_str()), ("abc", "abc"));
        assert_eq!(ArcTag::try_from(""), Err(()));
        assert_eq!(ArcTag::try_from(String::from("ABC")), Err(()));
    }

    #[test]
    fn try_from_reports_the_from_str_error() {
        let (proto, code) = ("icmp", "abcde");
        let parsed = proto.parse::<BoxProto>();
        assert_eq!(parsed, Err(BoxProtoError));
        assert_eq!(BoxProto::try_from(proto), parsed);
        assert_eq!(BoxProto::try_from(String::from(proto)), parsed);
        let expected = code.parse::<ArcCode>();
        assert_eq!(expected, Err(ArcCodeError::Length { length: 5 }));
        assert_eq!(ArcCode::try_from(code), expected);
        assert_eq!(ArcCode::try_from(String::from(code)), expected);
    }

    #[test]
    fn unvalidated_box_str_text_tries_from_string() {
        let note = BoxNote::try_from(String::from("abc"));
        assert_eq!(note.map(|it| it.into_inner()), Ok(Box::<str>::from("abc")));
    }
}

#[cfg(test)]
mod constness {
    use super::*;

    #[test]
    fn static_str_literal_macro_builds_a_constant() {
        assert_eq!(HTTP.as_str(), "http");
    }

    #[test]
    fn static_str_constant_matches_as_a_pattern() {
        let tag = StaticTag::try_make("http").unwrap();

        assert!(matches!(tag, HTTP), "{tag:?}");
    }

    #[test]
    #[allow(
        clippy::assertions_on_constants,
        reason = "the constant is what const code computed"
    )]
    fn static_str_try_make_runs_in_a_constant() {
        assert_eq!(FTP.map(StaticTag::into_inner), Some("ftp"));
        assert!(REJECTED, "FTP");
    }

    #[test]
    fn static_str_empty_is_a_constant() {
        assert_eq!(BLANK.as_str(), "");
        assert_eq!(StaticNote::default(), BLANK);
    }

    #[test]
    fn owned_texts_construct_where_const_cannot() {
        let source = StaticTag::try_make("abc").unwrap();
        assert_eq!(NightlyBox::of(source).as_str(), "abc");
        assert_eq!(NightlyBox::default().as_str(), "");
        assert_eq!(NightlyString::of(source).as_str(), "abc");
        let moved = StringTag::try_from_str("abc").unwrap();
        assert_eq!(NightlyString::of(moved).as_str(), "abc");
        assert_eq!(NightlyArc::try_from_str("abc").unwrap().len(), 3);
    }

    #[test]
    fn owned_literal_macros_build_at_runtime() {
        assert_eq!(box_tag!("abc").as_str(), "abc");
        assert_eq!(arc_tag!("abc").as_str(), "abc");
    }
}

#[cfg(test)]
mod defaults {
    use super::*;

    #[test]
    fn owned_defaults_are_empty() {
        assert_eq!(BoxNote::default().as_str(), "");
        assert_eq!(ArcNote::default().as_str(), "");
    }

    #[test]
    fn unvalidated_owners_convert_both_ways() {
        let note = BoxNote::from("abc");
        let raw: Box<str> = note.into();
        assert_eq!(&*raw, "abc");
        let note = StaticNote::from("abc");
        let raw: &'static str = note.into();
        assert_eq!(raw, "abc");
    }
}

#[cfg(test)]
mod serde_text {
    use super::*;

    #[test]
    fn box_str_text_round_trips() {
        let tag = BoxTag::try_from_str("abc").unwrap();
        assert_tokens(&tag, &[Token::Str("abc")]);
        assert_de_tokens_error::<BoxTag>(
            &[Token::Str("ABC")],
            "BoxTag: character not allowed by chars: A",
        );
    }

    #[test]
    fn arc_str_text_round_trips() {
        let tag = ArcTag::try_from_str("abc").unwrap();
        assert_tokens(&tag, &[Token::Str("abc")]);
        assert_de_tokens_error::<ArcTag>(
            &[Token::Str("")],
            "ArcTag: length not in 1..=8: 0",
        );
    }

    #[test]
    fn static_str_text_serializes_only() {
        let tag = StaticTag::try_make("abc").unwrap();
        assert_ser_tokens(&tag, &[Token::Str("abc")]);
    }
}

#[cfg(test)]
mod friends {
    use super::*;

    #[test]
    fn string_source_converts_to_box_str() {
        let source = StringTag::try_from_str("abc").unwrap();
        assert_eq!(BoxLabel::of(source).as_str(), "abc");
    }

    #[test]
    fn static_source_converts_to_arc_str() {
        let source = StaticTag::try_make("abc").unwrap();
        assert_eq!(ArcLabel::of(source).as_str(), "abc");
        let short = StaticTag::try_make("a").unwrap();
        assert!(ArcLabel::try_of(short).is_err(), "validated");
    }

    #[test]
    fn arc_source_copies_into_string() {
        let source = ArcTag::try_from_str("abc").unwrap();
        assert_eq!(StringLabel::of(source).as_str(), "abc");
    }

    #[test]
    fn static_source_moves_into_static_target() {
        let source = StaticTag::try_make("abc").unwrap();
        let label = StaticLabel::try_of(source).unwrap();
        assert_eq!(label.as_str().as_ptr(), source.as_str().as_ptr());
    }

    #[test]
    fn callback_friend_returns_the_owner() {
        let headline = Headline("news");
        assert_eq!(StaticHeadline::of(headline).as_str(), "news");
        assert!(StaticHeadline::try_of(Headline("")).is_err(), "empty");
    }
}

#[cfg(test)]
mod allocation {
    use super::*;

    #[test]
    fn arc_str_clone_does_not_allocate() {
        let tag = ArcTag::try_from_str("abc").unwrap();
        let (clone, allocations) = allocations_during(|| tag.clone());
        assert_eq!((clone.as_str(), allocations), ("abc", 0));
    }

    #[test]
    fn static_str_construction_does_not_allocate() {
        let value = "abc";
        let (tag, allocations) =
            allocations_during(|| StaticTag::try_make(value));
        assert_eq!(
            (tag.map(StaticTag::into_inner), allocations),
            (Ok(value), 0)
        );
    }

    /// A `String` holding `text` with room to spare, so converting it to a
    /// `Box<str>` would reallocate.
    fn roomy(text: &str) -> String {
        let mut value = String::with_capacity(32);
        value.push_str(text);
        return value;
    }

    #[test]
    fn try_from_str_rejects_without_allocating() {
        let (rejected, allocations) =
            allocations_during(|| StringTag::try_from_str("Abc"));

        assert_eq!((rejected.is_err(), allocations), (true, 0));
        assert_eq!(
            StringTag::try_from_str("abc"),
            StringTag::try_make("abc".to_owned()),
        );
    }

    #[test]
    fn from_str_rejects_without_allocating() {
        let (rejected, allocations) =
            allocations_during(|| "Abc".parse::<StringTag>());

        assert_eq!((rejected.is_err(), allocations), (true, 0));
        assert_eq!(
            "abc".parse::<StringTag>(),
            StringTag::try_make("abc".to_owned()),
        );
    }

    #[test]
    fn try_from_a_str_rejects_without_allocating() {
        let (rejected, allocations) =
            allocations_during(|| BoxProto::try_from("sctp"));

        assert_eq!((rejected.unwrap_err(), allocations), (BoxProtoError, 0));
        assert_eq!(
            BoxProto::try_from("tcp"),
            BoxProto::try_make(Box::from("tcp")),
        );
    }

    #[test]
    fn box_str_try_from_a_string_rejects_without_allocating() {
        let value = roomy("Abc");

        let (rejected, allocations) =
            allocations_during(|| BoxTag::try_from(value));

        assert_eq!((rejected.is_err(), allocations), (true, 0));
        assert_eq!(
            BoxTag::try_from(roomy("abc")),
            BoxTag::try_make(Box::from("abc")),
        );
    }

    #[test]
    fn arc_str_try_from_a_string_rejects_without_allocating() {
        let value = roomy("abcdefghi");

        let (rejected, allocations) =
            allocations_during(|| ArcCode::try_from(value));

        assert_eq!(
            (rejected.unwrap_err(), allocations),
            (ArcCodeError::Length { length: 9 }, 0),
        );
        assert_eq!(
            ArcCode::try_from(roomy("abc")),
            ArcCode::try_make(Arc::from("abc")),
        );
    }

    /// A deserializer error that keeps nothing, so it allocates nothing:
    /// what remains is the text's own allocations.
    #[derive(Debug)]
    struct Rejected;

    impl core::fmt::Display for Rejected {
        fn fmt(
            &self,
            formatter: &mut core::fmt::Formatter<'_>,
        ) -> core::fmt::Result {
            return formatter.write_str("rejected");
        }
    }

    impl std::error::Error for Rejected {}

    impl serde::de::Error for Rejected {
        fn custom<T: core::fmt::Display>(_: T) -> Self {
            return Rejected;
        }
    }

    fn from_str_deserializer(
        text: &str
    ) -> serde::de::value::StrDeserializer<'_, Rejected> {
        return serde::de::IntoDeserializer::into_deserializer(text);
    }

    fn from_string_deserializer(
        text: String
    ) -> serde::de::value::StringDeserializer<Rejected> {
        return serde::de::IntoDeserializer::into_deserializer(text);
    }

    #[test]
    fn deserialize_of_a_str_rejects_without_allocating() {
        let deserializer = from_str_deserializer("Abc");

        let (rejected, allocations) = allocations_during(|| {
            return <BoxTag as serde::Deserialize>::deserialize(deserializer);
        });

        assert_eq!((rejected.is_err(), allocations), (true, 0));
        assert_eq!(
            <BoxTag as serde::Deserialize>::deserialize(from_str_deserializer(
                "abc"
            ))
            .unwrap(),
            BoxTag::try_from_str("abc").unwrap(),
        );
    }

    #[test]
    fn deserialize_of_a_string_rejects_without_allocating() {
        let deserializer = from_string_deserializer(roomy("Abc"));

        let (rejected, allocations) = allocations_during(|| {
            return <ArcTag as serde::Deserialize>::deserialize(deserializer);
        });

        assert_eq!((rejected.is_err(), allocations), (true, 0));
        assert_eq!(
            <ArcTag as serde::Deserialize>::deserialize(
                from_string_deserializer(roomy("abc"))
            )
            .unwrap(),
            ArcTag::try_from_str("abc").unwrap(),
        );
    }
}

#[cfg(test)]
mod facet {
    use typekin::facet::Typekin;

    use super::*;

    #[test]
    fn text_reads_every_owner() {
        let string = FacetString::try_from_str("ab").unwrap();
        let boxed = FacetBox::try_from_str("abc").unwrap();
        let shared = FacetArc::try_from_str("abcd").unwrap();
        let borrowed = FacetStatic::try_make("abcde").unwrap();
        let lengths = (
            facet_length(&string),
            facet_length(&boxed),
            facet_length(&shared),
            facet_length(&borrowed),
        );
        assert_eq!(lengths, (2, 3, 4, 5));
        assert_eq!(Text::as_str(&borrowed), "abcde");
    }

    #[test]
    fn string_text_and_edit_only_on_string() {
        let string = FacetString::try_from_str("ab").unwrap();
        assert_eq!(string.as_string(), "ab");
        assert_eq!(string.try_push('c').unwrap().as_str(), "abc");
        assert_not_impl!(FacetBox: TextString);
        assert_not_impl!(FacetArc: TextEdit);
        assert_not_impl!(FacetStatic: TextString);
    }

    #[test]
    fn typekin_raw_is_the_owner() {
        let shared = FacetArc::try_construct(Arc::from("ab")).unwrap();
        let raw: Arc<str> = Typekin::raw(shared);
        assert_eq!(&*raw, "ab");
        assert!(FacetStatic::try_construct("").is_err(), "empty");
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn static_str_friend_and_default_run_in_constants_under_nightly() {
        assert_eq!(NIGHTLY_HTTP.as_str(), "http");
        assert_eq!(NIGHTLY_BLANK.as_str(), "");
    }
}

#[cfg(all(test, feature = "unsafe"))]
mod vouched {
    use super::*;

    #[test]
    fn implied_string_source_skips_validation_into_box_str() {
        let outside = string_tag_outside("NOT A TAG!");

        let label = BoxLabel::of(outside);

        assert_eq!(label.as_str(), "NOT A TAG!");
    }

    #[test]
    fn implied_static_source_skips_validation_into_box_str() {
        let outside = static_tag_outside("NOT A TAG!");

        let label = BoxLabel::of(outside);

        assert_eq!(label.as_str(), "NOT A TAG!");
    }
}

/// Without the feature `unsafe` nothing vouches: a source is checked even where
/// its published domain implies the target's.
#[cfg(all(test, not(feature = "unsafe")))]
mod unvouched_by_default {
    use super::*;

    #[test]
    fn string_source_is_validated_into_box_str() {
        let outside = string_tag_outside("NOT A TAG!");

        let label = BoxLabel::try_of(outside);

        assert!(label.is_err());
    }

    #[test]
    fn static_source_is_validated_into_box_str() {
        let outside = static_tag_outside("NOT A TAG!");

        let label = BoxLabel::try_of(outside);

        assert!(label.is_err());
    }
}
