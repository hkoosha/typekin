use std::str::FromStr;
use std::sync::Arc;

use serde_test::{
    Token,
    assert_de_tokens_error,
    assert_ser_tokens,
    assert_tokens,
};

use crate::fx_text_owners::*;
use crate::*;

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
        const RAW: &'static str = HTTP.raw();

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
mod constness {
    use super::*;

    #[test]
    fn static_str_literal_macro_builds_a_constant() {
        assert_eq!(HTTP.as_str(), "http");
    }

    #[test]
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
    fn static_str_friend_and_default_run_in_constants_under_nightly() {
        assert_eq!(NIGHTLY_HTTP.as_str(), "http");
        assert_eq!(NIGHTLY_BLANK.as_str(), "");
    }

    #[test]
    fn owned_texts_under_nightly_stay_non_const_where_they_must() {
        let source = StaticTag::try_make("abc").unwrap();
        assert_eq!(NightlyBox::of(source).as_str(), "abc");
        assert_eq!(NightlyBox::default().as_str(), "");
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
}

#[cfg(test)]
mod runtime {
    use typekin::rt::prelude::*;
    use typekin::rt::{
        TextEdit,
        TextString,
    };

    use super::*;

    #[test]
    fn text_reads_every_owner() {
        let string = RtString::try_from_str("ab").unwrap();
        let boxed = RtBox::try_from_str("abc").unwrap();
        let shared = RtArc::try_from_str("abcd").unwrap();
        let borrowed = RtStatic::try_make("abcde").unwrap();
        let lengths = (
            rt_length(&string),
            rt_length(&boxed),
            rt_length(&shared),
            rt_length(&borrowed),
        );
        assert_eq!(lengths, (2, 3, 4, 5));
        assert_eq!(Text::as_str(&borrowed), "abcde");
    }

    #[test]
    fn string_text_and_edit_only_on_string() {
        let string = RtString::try_from_str("ab").unwrap();
        assert_eq!(string.as_string(), "ab");
        assert_eq!(string.try_push('c').unwrap().as_str(), "abc");
        assert_not_impl!(RtBox: TextString);
        assert_not_impl!(RtArc: TextEdit);
        assert_not_impl!(RtStatic: TextString);
    }

    #[test]
    fn typekin_raw_is_the_owner() {
        let shared = RtArc::try_construct(Arc::from("ab")).unwrap();
        let raw: Arc<str> = Typekin::raw(shared);
        assert_eq!(&*raw, "ab");
        assert!(RtStatic::try_construct("").is_err(), "empty");
    }
}
