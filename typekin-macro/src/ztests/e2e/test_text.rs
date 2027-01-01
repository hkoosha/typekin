use serde_test::{
    Configure,
    Token,
    assert_de_tokens_error,
    assert_tokens,
};
use typekin::prelude::*;

use crate::fx_text::*;
use crate::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_serde_uses_owned_strings_and_revalidates() {
        assert_tokens(
            &SerdeText::try_from_str("valid").unwrap().readable(),
            &[Token::Str("valid")],
        );
        assert_tokens(
            &SerdeText::try_from_str("valid").unwrap().compact(),
            &[Token::Str("valid")],
        );
        assert_de_tokens_error::<SerdeText>(
            &[Token::Str("invalid")],
            "SerdeText: value rejected by is_serde_text_valid: invalid",
        );
    }

    #[test]
    fn full_text_generates_layout_and_clone() {
        accepts_clone::<FullyGeneratedText>();
        accepts_debug::<FullyGeneratedText>();
        accepts_eq::<FullyGeneratedText>();
        accepts_hash::<FullyGeneratedText>();
        accepts_ord::<FullyGeneratedText>();

        let text = FullyGeneratedText::try_from_str("full").unwrap().clone();
        assert_eq!(text.as_str(), "full");
        assert_eq!(size_of::<FullyGeneratedText>(), size_of::<String>());
        assert_eq!(align_of::<FullyGeneratedText>(), align_of::<String>());
    }

    #[test]
    fn formats_debug_with_the_type_name() {
        let text = FullyGeneratedText::try_from_str("full").unwrap();
        assert_eq!(format!("{text:?}"), r#"FullyGeneratedText("full")"#,);
    }

    #[test]
    fn text_clone_can_be_supplied_manually() {
        accepts_clone::<ManuallyDerivedText>();
        let text = ManuallyDerivedText::try_from_str("manual").unwrap().clone();
        assert_eq!(text.as_str(), "manual");
    }

    #[test]
    fn accepts_draft_and_rejects_case_variant() {
        let value = "draft";
        assert_eq!(
            Slug::try_make(value.into()).map(Slug::into_inner),
            Ok(value.into())
        );
        assert_eq!(
            Slug::try_from_str(value).map(Slug::into_inner),
            Ok(value.into())
        );

        let value = "Draft";
        assert_eq!(Slug::try_make(value.into()), Err(()));
        assert_eq!(Slug::try_from_str(value), Err(()));
    }

    #[test]
    fn accepts_published_and_rejects_case_variant() {
        let value = "published";
        assert_eq!(
            Slug::try_make(value.into()).map(Slug::into_inner),
            Ok(value.into())
        );
        assert_eq!(
            Slug::try_from_str(value).map(Slug::into_inner),
            Ok(value.into())
        );

        let value = "Draft";
        assert_eq!(Slug::try_make(value.into()), Err(()));
        assert_eq!(Slug::try_from_str(value), Err(()));
    }

    #[test]
    fn callback_validation_works_without_literal_membership() {
        assert_eq!(
            CallbackText::try_from_str("reserved")
                .map(CallbackText::into_inner),
            Ok("reserved".into())
        );
        assert_eq!(CallbackChainText::try_from_str("reserved"), Err(()));
        assert_eq!(CallbackText::try_from_str("Draft"), Err(()));
        assert_eq!(CallbackChainText::try_from_str("Draft"), Err(()));
        assert_eq!(
            CallbackChainText::try_from_str("other")
                .map(CallbackChainText::into_inner),
            Ok("other".into())
        );
    }

    #[test]
    fn static_text_runs_a_runtime_validator_under_none() {
        let short = ShortStatic::try_make("tag").unwrap();
        assert_eq!(short.as_str(), "tag");
        assert!(ShortStatic::try_make("longer than ten").is_err());
    }

    #[test]
    fn empty_literal_membership_rejects_decomposed_accent() {
        let value = "";
        assert_eq!(
            LiteralText::try_from_str(value).map(LiteralText::into_inner),
            Ok(value.into())
        );

        let value = "e\u{301}";
        assert_eq!(LiteralText::try_from_str(value), Err(()));
    }

    #[test]
    fn accented_literal_membership_rejects_decomposed_accent() {
        let value = "é";
        assert_eq!(
            LiteralText::try_from_str(value).map(LiteralText::into_inner),
            Ok(value.into())
        );

        let value = "e\u{301}";
        assert_eq!(LiteralText::try_from_str(value), Err(()));
    }

    #[test]
    fn map_rejects_case_variant() {
        let published = Slug::try_from_str("draft")
            .unwrap()
            .map(|value| value.replace_range(.., "published"));
        assert_eq!(published.map(Slug::into_inner), Ok("published".into()));

        let invalid = "Draft";
        let result = Slug::try_from_str("draft").unwrap().map(|value| {
            value.clear();
            value.push_str(invalid);
        });
        assert_eq!(result, Err(()));
    }

    #[test]
    fn exposes_read_only_string_surface() {
        let draft = Slug::try_from_str("draft").unwrap();
        assert_eq!(draft.as_str(), "draft");
        assert_eq!(draft.as_bytes(), b"draft");
        assert_eq!(draft.len(), 5);
        assert!(!draft.is_empty());
        assert!(draft.capacity() >= draft.len());
        assert_eq!((&*draft), "draft");
        assert_eq!(draft.to_string(), "draft");
        assert_eq!(draft.into_bytes(), b"draft");
    }

    #[test]
    fn hash_map_borrowed_str_finds_draft() {
        let hashed = std::collections::HashMap::from([
            (Slug::try_from_str("published").unwrap(), 2),
            (Slug::try_from_str("draft").unwrap(), 1),
        ]);

        let (key, expected) = ("draft", Some(&1));
        assert_eq!(hashed.get(key), expected);
    }

    #[test]
    fn hash_map_borrowed_str_rejects_other() {
        let hashed = std::collections::HashMap::from([
            (Slug::try_from_str("published").unwrap(), 2),
            (Slug::try_from_str("draft").unwrap(), 1),
        ]);

        let (key, expected) = ("other", None);
        assert_eq!(hashed.get(key), expected);
    }

    #[test]
    fn btree_map_borrowed_str_finds_draft() {
        let ordered = std::collections::BTreeMap::from([
            (Slug::try_from_str("published").unwrap(), 2),
            (Slug::try_from_str("draft").unwrap(), 1),
        ]);

        let (key, expected) = ("draft", Some(&1));
        assert_eq!(ordered.get(key), expected);

        assert_eq!(
            ordered.keys().map(Slug::as_str).collect::<Vec<_>>(),
            [
                "draft",
                "published"
            ]
        );
    }

    #[test]
    fn btree_map_borrowed_str_rejects_other() {
        let ordered = std::collections::BTreeMap::from([
            (Slug::try_from_str("published").unwrap(), 2),
            (Slug::try_from_str("draft").unwrap(), 1),
        ]);

        let (key, expected) = ("other", None);
        assert_eq!(ordered.get(key), expected);

        assert_eq!(
            ordered.keys().map(Slug::as_str).collect::<Vec<_>>(),
            [
                "draft",
                "published"
            ]
        );
    }

    #[test]
    fn read_only_unicode_views_are_usable() {
        let value = DisplayText::from("é🦀Z");
        let text = <DisplayText as AsRef<str>>::as_ref(&value);
        let bytes = <DisplayText as AsRef<[u8]>>::as_ref(&value);

        assert_eq!(text, "é🦀Z");
        assert_eq!(bytes, "é🦀Z".as_bytes());
        assert_eq!(text.as_ptr(), value.as_str().as_ptr());
        assert_eq!(bytes.as_ptr(), value.as_bytes().as_ptr());
        assert_eq!(
            value.char_indices().collect::<Vec<_>>(),
            [
                (0, 'é'),
                (2, '🦀'),
                (6, 'Z')
            ]
        );
        assert_eq!(value.get(2..6), Some("🦀"));
        assert_eq!(value.get(1..2), None);
    }

    #[test]
    fn text_orders_same_type_values() {
        let value = DisplayText::from("é🦀Z");
        let earlier = DisplayText::from("é🦀A");
        assert_eq!(value, DisplayText::from("é🦀Z"));
        assert!(value > earlier);
        assert_eq!(value.cmp(&earlier), core::cmp::Ordering::Greater);
        assert_eq!(
            value.partial_cmp(&earlier),
            Some(core::cmp::Ordering::Greater)
        );
    }

    #[test]
    fn display_preserves_unicode_precision_alignment_and_fill() {
        let value = DisplayText::from("é🦀Z");

        assert_eq!(format!("{value:.2}"), "é🦀");
        assert_eq!(format!("{value:>6.2}"), "    é🦀");
        assert_eq!(format!("{value:*^7.2}"), "**é🦀***");
        assert_eq!(format!("{value:<5}"), "é🦀Z  ");
    }

    #[test]
    fn display_reports_exhausted_output_capacity() {
        use core::fmt::{
            self,
            Write,
        };

        struct FixedWriter {
            bytes: [u8; 8],
            len: usize,
        }

        impl Write for FixedWriter {
            fn write_str(
                &mut self,
                value: &str,
            ) -> fmt::Result {
                if value.len() > self.bytes.len() - self.len {
                    return Err(fmt::Error);
                }
                let end = self.len + value.len();
                self.bytes[self.len..end].copy_from_slice(value.as_bytes());
                self.len = end;
                return Ok(());
            }
        }

        let value = DisplayText::from("é🦀Z");
        let mut writer = FixedWriter {
            bytes: [0; 8],
            len: 0,
        };
        write!(&mut writer, "{value}").unwrap();
        assert_eq!(&writer.bytes[..writer.len], value.as_bytes());

        let mut writer = FixedWriter {
            bytes: [0; 8],
            len: 0,
        };
        assert_eq!(write!(&mut writer, "{value:>9}"), Err(fmt::Error));
    }

    #[test]
    fn friendship_rejects_untrusted_draft_source() {
        let valid = Slug::of(SlugSource("draft".into()));
        assert_eq!(valid.as_str(), "draft");

        let invalid = "Draft";
        assert_panics(|| {
            let _ = Slug::of(SlugSource(invalid.into()));
        });
    }

    #[test]
    fn try_of_reports_an_untrusted_source() {
        let invalid = "Draft";

        let slug = Slug::try_of(SlugSource(invalid.into()));

        assert!(slug.is_err(), "{invalid}");
    }

    #[test]
    fn try_of_accepts_a_valid_source() {
        let valid = "draft";

        let text = CallbackText::try_of(SlugSource(valid.into()));

        assert!(text.is_ok(), "{valid}");
        assert_eq!(text.unwrap().as_str(), valid);
    }

    #[test]
    fn owned_friend_accepts_draft_without_reallocation() {
        let mut raw = String::with_capacity(64);
        raw.push_str("draft");
        let pointer = raw.as_ptr();
        let capacity = raw.capacity();
        let text = CallbackText::of(SlugSource(raw));
        assert_eq!(text.as_str(), "draft");
        assert_eq!(text.as_str().as_ptr(), pointer);
        assert_eq!(text.into_inner().capacity(), capacity);

        let invalid = "Draft";
        assert_panics(|| {
            let _ = CallbackText::of(SlugSource(String::from(invalid)));
        });
    }

    #[test]
    fn unvalidated_text_has_infallible_conversions() {
        let from_string: FullyGeneratedText = String::from("any value").into();
        let from_str: FullyGeneratedText = "another value".into();

        assert_eq!(from_string.into_inner(), "any value");
        assert_eq!(String::from(from_str), "another value");
    }

    #[test]
    fn transparent_text_preserves_string_layout_and_owned_allocation() {
        assert_eq!(size_of::<Slug>(), size_of::<String>());
        assert_eq!(align_of::<Slug>(), align_of::<String>());

        let mut raw = String::with_capacity(64);
        raw.push_str("draft");
        let pointer = raw.as_ptr();
        let capacity = raw.capacity();

        let value = Slug::try_make(raw).unwrap();
        assert_eq!(value.as_str().as_ptr(), pointer);
        assert_eq!(value.capacity(), capacity);

        let raw = String::from(value);
        assert_eq!(raw.as_ptr(), pointer);
        assert_eq!(raw.capacity(), capacity);
    }

    #[test]
    fn checked_mutations_transform_unicode_and_return_removed_characters() {
        let text = FullyGeneratedText::from("a").try_push('é').unwrap();
        assert_eq!(text.as_str(), "aé");
        let text = text.try_push_str("🍆z").unwrap();
        assert_eq!(text.as_str(), "aé🍆z");
        let text = text.try_insert(1, 'ø').unwrap();
        assert_eq!(text.as_str(), "aøé🍆z");
        let text = text.try_insert_str(3, "界").unwrap();
        assert_eq!(text.as_str(), "aø界é🍆z");

        let (text, removed) = text.try_remove(3).unwrap();
        assert_eq!(removed, '界');
        assert_eq!(text.as_str(), "aøé🍆z");
        let (text, removed) = text.try_pop().unwrap();
        assert_eq!(removed, Some('z'));
        let (text, removed) = text.try_pop().unwrap();
        assert_eq!(removed, Some('🍆'));
        assert_eq!(text.as_str(), "aøé");
        let text = text.try_truncate(3).unwrap();
        assert_eq!(text.as_str(), "aø");
        let text = text.try_clear().unwrap();
        assert_eq!(text.as_str(), "");
        let (text, removed) = text.try_pop().unwrap();
        assert_eq!(removed, None);
        assert_eq!(text.as_str(), "");

        let (text, removed) =
            FullyGeneratedText::from("é").try_remove(0).unwrap();
        assert_eq!(removed, 'é');
        assert_eq!(text.as_str(), "");
    }

    #[test]
    fn checked_replacement_supports_byte_range_variants() {
        fn text() -> FullyGeneratedText {
            return FullyGeneratedText::from("aé🍆z");
        }

        assert_eq!(
            text().try_replace_range(1..3, "ø").unwrap().as_str(),
            "aø🍆z"
        );
        assert_eq!(
            text().try_replace_range(1..=2, "ø").unwrap().as_str(),
            "aø🍆z"
        );
        assert_eq!(
            text().try_replace_range(..3, "ø").unwrap().as_str(),
            "ø🍆z"
        );
        assert_eq!(
            text().try_replace_range(..=2, "ø").unwrap().as_str(),
            "ø🍆z"
        );
        assert_eq!(text().try_replace_range(3.., "ø").unwrap().as_str(), "aéø");
        assert_eq!(text().try_replace_range(.., "ø").unwrap().as_str(), "ø");
        assert_eq!(
            text().try_replace_range(3..3, "ø").unwrap().as_str(),
            "aéø🍆z"
        );
        assert_eq!(
            text()
                .try_replace_range(
                    (
                        core::ops::Bound::Excluded(0),
                        core::ops::Bound::Included(2)
                    ),
                    "ø",
                )
                .unwrap()
                .as_str(),
            "aø🍆z"
        );
    }

    #[test]
    fn checked_retain_accepts_move_only_state_and_visits_characters() {
        struct RetainState {
            index: usize,
        }

        impl RetainState {
            fn keep(
                &mut self,
                character: char,
                visited: &mut Vec<char>,
            ) -> bool {
                visited.push(character);
                let keep = self.index % 2 == 0;
                self.index += 1;
                return keep;
            }
        }

        let mut state = RetainState { index: 0 };
        let mut visited = Vec::new();
        let visited_ref = &mut visited;
        let text = FullyGeneratedText::from("aé🍆界")
            .try_retain(move |character| state.keep(character, visited_ref))
            .unwrap();
        assert_eq!(text.as_str(), "a🍆");
        assert_eq!(
            visited,
            [
                'a',
                'é',
                '🍆',
                '界'
            ]
        );
    }

    #[test]
    fn push_validates_once() {
        let initial = "abc";
        for (pushed, expected) in [
            ('!', None),
            ('d', Some("abcd")),
        ] {
            let result = validated_once(initial, |text| text.try_push(pushed));

            assert_eq!(result.as_deref(), expected, "{initial:?} + {pushed:?}");
        }
    }

    #[test]
    fn push_str_validates_once() {
        let initial = "abc";
        for (pushed, expected) in [
            ("!", None),
            ("de", Some("abcde")),
        ] {
            let result =
                validated_once(initial, |text| text.try_push_str(pushed));

            assert_eq!(result.as_deref(), expected, "{initial:?} + {pushed:?}");
        }
    }

    #[test]
    fn insert_validates_once() {
        let initial = "abc";
        for (inserted, expected) in [
            ('!', None),
            ('d', Some("dabc")),
        ] {
            let result =
                validated_once(initial, |text| text.try_insert(0, inserted));

            assert_eq!(
                result.as_deref(),
                expected,
                "{inserted:?} before {initial:?}"
            );
        }
    }

    #[test]
    fn insert_str_validates_once() {
        let initial = "abc";
        for (inserted, expected) in [
            ("!", None),
            ("de", Some("deabc")),
        ] {
            let result = validated_once(initial, |text| {
                text.try_insert_str(0, inserted)
            });

            assert_eq!(
                result.as_deref(),
                expected,
                "{inserted:?} before {initial:?}"
            );
        }
    }

    #[test]
    fn replace_range_validates_once() {
        let initial = "abc";
        for (with, expected) in [
            ("!", None),
            ("é", Some("é")),
        ] {
            let result = validated_once(initial, |text| {
                text.try_replace_range(.., with)
            });

            assert_eq!(result.as_deref(), expected, "{initial:?} by {with:?}");
        }
    }

    #[test]
    fn truncate_validates_once() {
        let initial = "abc";
        for (length, expected) in [
            (0, None),
            (2, Some("ab")),
        ] {
            let result =
                validated_once(initial, |text| text.try_truncate(length));

            assert_eq!(result.as_deref(), expected, "{initial:?} to {length}");
        }
    }

    #[test]
    fn retain_validates_once() {
        let initial = "ab";
        for (dropped, expected) in [
            ('a', None),
            ('b', Some("a")),
        ] {
            let result = validated_once(initial, |text| {
                text.try_retain(|character| character != dropped)
            });

            assert_eq!(
                result.as_deref(),
                expected,
                "{initial:?} without {dropped:?}"
            );
        }
    }

    #[test]
    fn remove_validates_once() {
        for (initial, expected) in [
            ("ab", None),
            ("abc", Some("bc")),
        ] {
            let result = validated_once(initial, |text| {
                text.try_remove(0).map(|(text, _)| text)
            });

            assert_eq!(result.as_deref(), expected, "{initial:?}");
        }
    }

    #[test]
    fn pop_validates_once() {
        for (initial, expected) in [
            ("abc", Some("ab")),
            ("ba", None),
        ] {
            let result = validated_once(initial, |text| {
                text.try_pop().map(|(text, _)| text)
            });

            assert_eq!(result.as_deref(), expected, "{initial:?}");
        }
    }

    #[test]
    fn clear_validates_once() {
        let initial = "abc";
        let result = validated_once(initial, |text| text.try_clear());

        assert_eq!(result, None, "{initial:?}");
    }

    #[test]
    fn add_validates_once() {
        let (initial, added) = ("abc", "d");
        let result = validated_once(initial, |text| Ok(text + added));

        assert_eq!(result.as_deref(), Some("abcd"), "{initial:?} + {added:?}");
    }

    #[test]
    fn rejected_add_validates_once_and_panics() {
        let text = CheckedMutationText::try_from_str("abc").unwrap();
        reset();

        assert_panics(|| text + "!");

        require(1);
    }

    #[test]
    fn push_checks_membership() {
        let initial = "a";
        for (pushed, expected) in [
            ('b', Some("ab")),
            ('x', None),
        ] {
            let result = accepted(member(initial).try_push(pushed));

            assert_eq!(result.as_deref(), expected, "{initial:?} + {pushed:?}");
        }
    }

    #[test]
    fn push_str_checks_membership() {
        let initial = "a";
        for (pushed, expected) in [
            ("bc", Some("abc")),
            ("xy", None),
        ] {
            let result = accepted(member(initial).try_push_str(pushed));

            assert_eq!(result.as_deref(), expected, "{initial:?} + {pushed:?}");
        }
    }

    #[test]
    fn insert_checks_membership() {
        let initial = "a";
        for (inserted, expected) in [
            ('b', Some("ab")),
            ('x', None),
        ] {
            let result = accepted(member(initial).try_insert(1, inserted));

            assert_eq!(
                result.as_deref(),
                expected,
                "{initial:?} + {inserted:?}"
            );
        }
    }

    #[test]
    fn insert_str_checks_membership() {
        let initial = "a";
        for (inserted, expected) in [
            ("bc", Some("abc")),
            ("xy", None),
        ] {
            let result = accepted(member(initial).try_insert_str(1, inserted));

            assert_eq!(
                result.as_deref(),
                expected,
                "{initial:?} + {inserted:?}"
            );
        }
    }

    #[test]
    fn replace_range_checks_membership() {
        let initial = "a";
        for (with, expected) in [
            ("ab", Some("ab")),
            ("x", None),
        ] {
            let result = accepted(member(initial).try_replace_range(.., with));

            assert_eq!(result.as_deref(), expected, "{initial:?} by {with:?}");
        }
    }

    #[test]
    fn truncate_checks_membership() {
        let initial = "abc";
        for (length, expected) in [
            (0, None),
            (1, Some("a")),
        ] {
            let result = accepted(member(initial).try_truncate(length));

            assert_eq!(result.as_deref(), expected, "{initial:?} to {length}");
        }
    }

    #[test]
    fn retain_checks_membership() {
        let initial = "ab";
        for (dropped, expected) in [
            ('a', None),
            ('b', Some("a")),
        ] {
            let result = accepted(
                member(initial).try_retain(|character| character != dropped),
            );

            assert_eq!(
                result.as_deref(),
                expected,
                "{initial:?} without {dropped:?}"
            );
        }
    }

    #[test]
    fn remove_checks_membership() {
        let initial = "abc";
        for (index, expected) in [
            (0, None),
            (2, Some("ab")),
        ] {
            let result = accepted(
                member(initial).try_remove(index).map(|(text, _)| text),
            );

            assert_eq!(result.as_deref(), expected, "{initial:?} at {index}");
        }
    }

    #[test]
    fn pop_checks_membership() {
        for (initial, expected) in [
            ("a", None),
            ("ab", Some("a")),
        ] {
            let result =
                accepted(member(initial).try_pop().map(|(text, _)| text));

            assert_eq!(result.as_deref(), expected, "{initial:?}");
        }
    }

    #[test]
    fn clear_checks_membership() {
        let initial = "a";

        assert_eq!(accepted(member(initial).try_clear()), None, "{initial:?}");
    }

    #[test]
    fn add_checks_membership() {
        assert_eq!((member("a") + "bc").as_str(), "abc");
        assert_panics(|| member("a") + "x");
    }

    #[test]
    fn insert_keeps_the_index_panic_of_string() {
        let initial = "é";
        for index in [
            1,
            3,
        ] {
            let panics = panics_unvalidated(initial, move |text| {
                let _ = text.try_insert(index, 'x');
            });

            assert!(panics, "{initial:?} at {index}");
        }
    }

    #[test]
    fn insert_str_keeps_the_index_panic_of_string() {
        let initial = "é";
        for index in [
            1,
            3,
        ] {
            let panics = panics_unvalidated(initial, move |text| {
                let _ = text.try_insert_str(index, "x");
            });

            assert!(panics, "{initial:?} at {index}");
        }
    }

    #[test]
    fn remove_keeps_the_index_panic_of_string() {
        let initial = "é";
        for index in [
            1,
            2,
        ] {
            let panics = panics_unvalidated(initial, move |text| {
                let _ = text.try_remove(index);
            });

            assert!(panics, "{initial:?} at {index}");
        }
    }

    #[test]
    fn replace_range_keeps_the_index_panic_of_string() {
        let initial = "é";
        for (start, end) in [
            (0, 1),
            (0, 3),
            (1, 2),
            (2, 0),
            (3, 3),
        ] {
            let panics = panics_unvalidated(initial, move |text| {
                let _ = text.try_replace_range(start..end, "x");
            });

            assert!(panics, "{initial:?} at {start}..{end}");
        }
    }

    #[test]
    fn open_range_keeps_the_index_panic_of_string() {
        let initial = "é";
        let panics = panics_unvalidated(initial, |text| {
            let _ = text.try_replace_range(3.., "x");
        });

        assert!(panics, "{initial:?} at 3..");
    }

    #[test]
    fn truncate_keeps_the_index_panic_of_string() {
        let initial = "é";
        let panics = panics_unvalidated(initial, |text| {
            let _ = text.try_truncate(1);
        });

        assert!(panics, "{initial:?} at 1");
    }

    #[test]
    fn remove_from_an_empty_text_panics() {
        assert_panics(|| {
            let _ = FullyGeneratedText::from("").try_remove(0);
        });
    }

    #[test]
    fn checked_truncate_beyond_length_keeps_text_and_still_validates() {
        let text = CheckedMutationText::try_from_str("é").unwrap();
        reset();
        let text = text.try_truncate(usize::MAX).unwrap();
        assert_eq!(text.as_str(), "é");
        require(1);

        let text = CheckedMutationText::try_from_str("é").unwrap();
        reset();
        let text = text.try_truncate(2).unwrap();
        assert_eq!(text.as_str(), "é");
        require(1);
    }

    //noinspection SpellCheckingInspection
    #[test]
    fn checked_mutations_preserve_the_owned_allocation() {
        fn check(
            text: &MutationAllocationText,
            pointer: *const u8,
            capacity: usize,
            expected: &str,
        ) {
            assert_eq!(text.as_str(), expected);
            assert_eq!(text.as_str().as_ptr(), pointer);
            assert_eq!(text.capacity(), capacity);
        }

        let mut raw = String::with_capacity(64);
        raw.push_str("aé");
        let pointer = raw.as_ptr();
        let capacity = raw.capacity();
        let text = MutationAllocationText::try_make(raw).unwrap();
        let text = text.try_push('🍆').unwrap();
        check(&text, pointer, capacity, "aé🍆");
        let text = text.try_push_str("z").unwrap();
        check(&text, pointer, capacity, "aé🍆z");
        let text = text.try_insert(1, 'x').unwrap();
        check(&text, pointer, capacity, "axé🍆z");
        let text = text.try_insert_str(2, "y").unwrap();
        check(&text, pointer, capacity, "axyé🍆z");
        let text = text.try_replace_range(1..3, "b").unwrap();
        check(&text, pointer, capacity, "abé🍆z");
        let text = text.try_truncate(4).unwrap();
        check(&text, pointer, capacity, "abé");
        let text = text.try_retain(|character| character != 'b').unwrap();
        check(&text, pointer, capacity, "aé");
        let (text, removed) = text.try_remove(1).unwrap();
        assert_eq!(removed, 'é');
        check(&text, pointer, capacity, "a");
        let (text, removed) = text.try_pop().unwrap();
        assert_eq!(removed, Some('a'));
        check(&text, pointer, capacity, "");
        let text = text.try_push_str("abc").unwrap();
        let text = text.try_clear().unwrap();
        check(&text, pointer, capacity, "");
    }

    #[test]
    fn text_add_preserves_the_owned_allocation() {
        let mut raw = String::with_capacity(64);
        raw.push_str("aé");
        let pointer = raw.as_ptr();
        let capacity = raw.capacity();

        let text = MutationAllocationText::try_make(raw).unwrap() + "🍆";
        assert_eq!(text.as_str(), "aé🍆");
        assert_eq!(text.as_str().as_ptr(), pointer);
        assert_eq!(text.capacity(), capacity);
    }

    #[test]
    fn checked_empty_pop_still_validates_once() {
        let text = CheckedEmptyText::try_from_str("").unwrap();
        reset();
        let (text, removed) = text.try_pop().unwrap();
        assert_eq!(removed, None);
        assert_eq!(text.as_str(), "");
        require(1);
    }

    #[test]
    fn checked_empty_clear_still_validates_once() {
        let text = CheckedEmptyText::try_from_str("").unwrap();
        reset();
        let text = text.try_clear().unwrap();
        assert_eq!(text.as_str(), "");
        require(1);
    }

    #[test]
    fn validated_text_orders_by_its_string() {
        let earlier = OrderedText::try_from_str("draft").unwrap();
        let later = OrderedText::try_from_str("published").unwrap();
        assert!(earlier < later);
        assert_eq!(earlier.cmp(&later), core::cmp::Ordering::Less);
        assert_eq!(earlier, OrderedText::try_from_str("draft").unwrap());
    }

    #[test]
    fn validated_text_rejects_owned_and_borrowed_text() {
        for invalid in [
            "",
            "Draft",
            "é",
        ] {
            let owned = OrderedText::try_make(String::from(invalid));
            let borrowed = OrderedText::try_from_str(invalid);

            assert_eq!(owned, Err(()), "{invalid:?}");
            assert_eq!(borrowed, Err(()), "{invalid:?}");
        }
    }

    #[test]
    fn empty_membership_rejects_every_input() {
        for value in [
            "",
            "\0",
            "draft",
            "reserved",
            "é🦀",
        ] {
            let owned = CallbackEmptyDomain::try_make(String::from(value));
            let borrowed = CallbackEmptyDomain::try_from_str(value);

            assert_eq!(owned.err(), Some(()), "{value:?}");
            assert_eq!(borrowed.err(), Some(()), "{value:?}");
        }
    }

    #[test]
    fn empty_membership_beside_a_friend_rejects_every_input() {
        for value in [
            "",
            "\0",
            "draft",
            "reserved",
            "é🦀",
        ] {
            let owned = EmptyDomain::try_make(String::from(value));
            let borrowed = EmptyDomain::try_from_str(value);

            assert_eq!(owned.err(), Some(()), "{value:?}");
            assert_eq!(borrowed.err(), Some(()), "{value:?}");
        }
    }

    #[test]
    fn empty_literal_rejects_non_empty_value() {
        assert_eq!(
            EmptyStringOnly::try_make(String::new())
                .map(EmptyStringOnly::into_inner),
            Ok(String::new()),
        );
        assert_eq!(
            EmptyStringOnly::try_from_str("").map(EmptyStringOnly::into_inner),
            Ok(String::new()),
        );
        let value = "é";
        assert_eq!(EmptyStringOnly::try_make(value.into()), Err(()));
        assert_eq!(EmptyStringOnly::try_from_str(value), Err(()));
    }

    #[test]
    fn empty_domain_rejects_other_untrusted_source() {
        let value = "é🦀";
        let checked = CheckedSource(String::from(value));
        assert_panics(|| EmptyDomain::of(checked));
    }

    #[test]
    fn validated_text_has_no_infallible_from() {
        assert_not_impl!(ValidatedSlug: core::convert::From<String>);
    }

    #[test]
    fn validated_text_has_no_infallible_str_from() {
        assert_not_impl!(ValidatedSlug: core::convert::From<&'static str>);
    }

    #[test]
    fn validated_text_has_no_as_mut() {
        assert_not_impl!(ValidatedSlug: core::convert::AsMut<str>);
    }

    #[test]
    fn validated_text_has_no_deref_mut() {
        assert_not_impl!(ValidatedSlug: core::ops::DerefMut);
    }

    #[test]
    fn validated_text_has_no_mutable_string() {
        assert_not_impl!(ValidatedSlug: core::convert::AsMut<String>);
        assert_not_impl!(ValidatedSlug: core::borrow::BorrowMut<String>);
    }

    #[test]
    fn empty_friend_list_generates_no_constructor() {
        assert_no_associated_fn!(NoFriendText, of);
    }

    #[test]
    fn self_make_friend_constructs_from_self() {
        let value = "draft";
        let this = SelfMakeText::try_from_str(value);
        assert!(this.is_ok(), "{value}");

        let rebuilt = SelfMakeText::of(this.unwrap());
        assert_eq!(rebuilt.as_str(), value);
    }

    #[test]
    fn unit_error_rejects_with_unit() {
        let value = "Draft";
        let this: Result<UnitErrorText, ()> =
            UnitErrorText::try_from_str(value);
        assert_eq!(this, Err(()), "{value}");
    }

    #[test]
    fn disabled_serde_generates_no_serialize() {
        assert_not_impl!(NoSerdeText: serde::Serialize);
    }

    #[test]
    fn disabled_serde_generates_no_deserialize() {
        assert_not_impl!(NoSerdeText: serde::de::DeserializeOwned);
    }

    #[test]
    fn unbracketed_display_flag_generates_display() {
        let value = "shown";
        let text = SingleDisplayFlagText::from(value);
        assert_eq!(format!("{text}"), value);
    }

    #[test]
    fn explicit_traits_generate_clone_debug_and_hash() {
        accepts_clone::<ExplicitTraitsText>();
        accepts_debug::<ExplicitTraitsText>();
        accepts_hash::<ExplicitTraitsText>();

        let value = "explicit";
        let text = ExplicitTraitsText::from(value).clone();
        assert_eq!(format!("{text:?}"), r#"ExplicitTraitsText("explicit")"#);
    }

    #[test]
    fn disabled_debug_is_not_generated() {
        assert_not_impl!(NoTraitsText: core::fmt::Debug);
    }

    #[test]
    fn disabled_hash_is_not_generated() {
        assert_not_impl!(NoTraitsText: core::hash::Hash);
    }

    #[test]
    fn disabled_clone_is_not_generated() {
        assert_not_impl!(NoTraitsText: core::clone::Clone);
    }

    #[test]
    fn default_konst_makes_read_only_accessors_const() {
        const fn read(text: &FullyGeneratedText) -> (&str, &[u8], usize, bool) {
            let _ = text.capacity();
            return (
                text.as_str(),
                text.as_bytes(),
                text.len(),
                text.is_empty(),
            );
        }

        let value = "full";
        let text = FullyGeneratedText::from(value);
        assert_eq!(read(&text), (value, value.as_bytes(), 4, false));
    }
}

#[cfg(test)]
mod test_mutation_drop {
    use std::cell::Cell;
    use std::panic::AssertUnwindSafe;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn try_make_releases_rejected_text() {
        for value in [
            "",
            "safe",
            "é🦀",
        ] {
            let release = release_by(value, |raw| {
                return CallbackEmptyDomain::try_make(raw).is_err();
            });

            assert_eq!(release, RELEASED, "{value:?}");
        }
    }

    #[test]
    fn try_make_beside_a_friend_releases_rejected_text() {
        for value in [
            "",
            "safe",
            "é🦀",
        ] {
            let release = release_by(value, |raw| {
                return EmptySetText::try_make(raw).is_err();
            });

            assert_eq!(release, RELEASED, "{value:?}");
        }
    }

    #[test]
    fn friend_construction_releases_rejected_text() {
        for value in [
            "",
            "safe",
            "é🦀",
        ] {
            let release = release_by(value, |raw| {
                return std::panic::catch_unwind(|| {
                    return EmptySetText::of(EmptySetSource(raw));
                })
                .is_err();
            });

            assert_eq!(release, RELEASED, "{value:?}");
        }
    }

    #[test]
    fn successful_mutation_keeps_the_allocation_until_the_owner_is_dropped() {
        let (text, watch) = tracked_text("safe");
        let original_address = text.as_str().as_ptr() as usize;
        let text = text.try_push('é').unwrap();
        assert_eq!(text.as_str(), MY_WORD);
        assert_eq!(text.as_str().as_ptr() as usize, original_address);
        assert_eq!(watch.deallocations(), 0);
        drop(text);
        watch.assert_released();
    }

    #[test]
    fn rejected_push_releases_the_buffer() {
        let release = release_by_rejection(|text| text.try_push('!'));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_push_str_releases_the_buffer() {
        let release = release_by_rejection(|text| text.try_push_str("!"));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_insert_releases_the_buffer() {
        let release = release_by_rejection(|text| text.try_insert(1, '!'));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_insert_str_releases_the_buffer() {
        let release = release_by_rejection(|text| text.try_insert_str(1, "!"));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_replace_range_releases_the_buffer() {
        let release =
            release_by_rejection(|text| text.try_replace_range(0..1, "x"));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_truncate_releases_the_buffer() {
        let release = release_by_rejection(|text| text.try_truncate(3));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_clear_releases_the_buffer() {
        let release = release_by_rejection(|text| text.try_clear());

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_retain_releases_the_buffer() {
        let release = release_by_rejection(|text| {
            text.try_retain(|character| character != 's')
        });

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_remove_releases_the_buffer() {
        let release = release_by_rejection(|text| {
            text.try_remove(0).map(|(text, _)| text)
        });

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_pop_releases_the_buffer() {
        let release =
            release_by_rejection(|text| text.try_pop().map(|(text, _)| text));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn rejected_map_releases_the_buffer() {
        let release =
            release_by_rejection(|text| text.map(|value| value.clear()));

        assert_eq!(release, RELEASED);
    }

    #[test]
    fn invalid_add_panics_and_releases_the_consumed_buffer() {
        let (text, watch) = tracked_text("safe");
        assert_panics(move || text + "!");
        watch.assert_released();
    }

    #[test]
    fn insert_index_panic_releases_the_buffer() {
        for index in [
            5,
            99,
        ] {
            let release = release_by_panic(move |text| {
                let _ = text.try_insert(index, 'x');
            });

            assert_eq!(release, RELEASED, "{MY_WORD:?} at {index}");
        }
    }

    #[test]
    fn insert_str_index_panic_releases_the_buffer() {
        for index in [
            5,
            99,
        ] {
            let release = release_by_panic(move |text| {
                let _ = text.try_insert_str(index, "x");
            });

            assert_eq!(release, RELEASED, "{MY_WORD:?} at {index}");
        }
    }

    #[test]
    fn remove_index_panic_releases_the_buffer() {
        for index in [
            5,
            99,
        ] {
            let release = release_by_panic(move |text| {
                let _ = text.try_remove(index);
            });

            assert_eq!(release, RELEASED, "{MY_WORD:?} at {index}");
        }
    }

    #[test]
    fn replace_range_index_panic_releases_the_buffer() {
        for (start, end) in [
            (5, 6),
            (99, 100),
        ] {
            let release = release_by_panic(move |text| {
                let _ = text.try_replace_range(start..end, "x");
            });

            assert_eq!(release, RELEASED, "{MY_WORD:?} at {start}..{end}");
        }
    }

    #[test]
    fn truncate_index_panic_releases_the_buffer() {
        let release = release_by_panic(|text| {
            let _ = text.try_truncate(5);
        });

        assert_eq!(release, RELEASED, "{MY_WORD:?} at 5");
    }

    #[test]
    fn retain_predicate_panic_drops_partially_mutated_buffer_and_owned_capture()
    {
        let drops = Rc::new(Cell::new(0));
        let probe = DropProbe(Rc::clone(&drops));
        let (text, watch) = tracked_text("safe");
        assert_panics(AssertUnwindSafe(move || {
            let mut visited = 0;
            let _ = text.try_retain(move |_| {
                probe.assert_live();
                visited += 1;
                if visited == 3 {
                    panic!("retain predicate panic");
                }
                return visited != 1;
            });
        }));
        assert_eq!(
            drops.get(),
            1,
            "predicate-owned state must be dropped once"
        );
        watch.assert_released();
    }

    #[test]
    fn map_panic_drops_mutated_buffer_and_owned_capture() {
        let drops = Rc::new(Cell::new(0));
        let probe = DropProbe(Rc::clone(&drops));
        let (text, watch) = tracked_text("safe");
        assert_panics(AssertUnwindSafe(move || {
            let _ = text.map(move |value| {
                probe.assert_live();
                value.clear();
                value.push_str("invalid");
                panic!("map callback panic");
            });
        }));
        assert_eq!(drops.get(), 1, "map-owned state must be dropped once");
        watch.assert_released();
    }

    #[test]
    fn validator_panic_drops_the_mutated_buffer() {
        let (text, watch) = tracked_text("safe");
        assert_panics(AssertUnwindSafe(move || {
            let _ = text.try_replace_range(.., "panic");
        }));
        watch.assert_released();
    }

    #[test]
    fn validator_panic_after_map_drops_buffer_and_owned_capture() {
        let drops = Rc::new(Cell::new(0));
        let probe = DropProbe(Rc::clone(&drops));
        let (text, watch) = tracked_text("safe");
        assert_panics(AssertUnwindSafe(move || {
            let _ = text.map(move |value| {
                probe.assert_live();
                value.clear();
                value.push_str("panic");
            });
        }));
        assert_eq!(drops.get(), 1);
        watch.assert_released();
    }

    #[test]
    fn rejected_map_drops_its_owned_capture_and_buffer() {
        let drops = Rc::new(Cell::new(0));
        let probe = DropProbe(Rc::clone(&drops));
        let (text, watch) = tracked_text("safe");
        let result = text.map(move |value| {
            probe.assert_live();
            value.clear();
        });
        assert!(result.is_err());
        assert_eq!(drops.get(), 1);
        watch.assert_released();
    }

    #[test]
    fn rejected_retain_drops_its_owned_capture_and_buffer() {
        let drops = Rc::new(Cell::new(0));
        let probe = DropProbe(Rc::clone(&drops));
        let (text, watch) = tracked_text("safe");
        let result = text.try_retain(move |_| {
            probe.assert_live();
            return false;
        });
        assert!(result.is_err());
        assert_eq!(drops.get(), 1);
        watch.assert_released();
    }
}

#[cfg(test)]
mod default {
    use super::*;

    #[test]
    fn derived_default_is_the_empty_text() {
        let text = DefaultText::default();

        assert_eq!(text.as_str(), "");
        assert_eq!(text, DefaultText::EMPTY);
    }

    #[test]
    fn empty_text_is_const() {
        let text = DEFAULT_TEXT;

        assert_eq!(text.as_str(), "");
    }

    #[test]
    fn domain_admitting_empty_derives_default() {
        let text = DefaultDraft::default();
        let draft = DefaultDraft::try_from_str("draft");

        assert_eq!(text.as_str(), "");
        assert_eq!(draft.map(|it| it.as_str().len()), Ok(5));
    }

    #[test]
    fn default_by_full_path_is_generated() {
        let text = DefaultByPath::EMPTY;

        assert_eq!(text, DefaultByPath::default());
    }

    #[test]
    fn other_derives_stay() {
        let text = DefaultWithDebug::default();

        assert_eq!(format!("{text:?}"), "DefaultWithDebug(\"\")");
    }

    #[test]
    fn default_holds_no_buffer() {
        let text = DefaultText::default();

        assert_eq!(text.capacity(), 0);
    }

    #[test]
    fn text_without_derive_has_no_default() {
        assert_not_impl!(FullyGeneratedText: Default);
        assert_no_associated_fn!(FullyGeneratedText, EMPTY);
    }

    #[test]
    fn default_or_panic_builds_the_empty_text() {
        let text = DefaultOrPanicShort::default();

        assert_eq!(text.as_str(), "");
        assert_eq!(text.capacity(), 0);
    }

    #[test]
    fn default_or_panic_panics_when_validation_rejects_empty() {
        assert_panics(DefaultOrPanicSlug::default);
    }

    #[test]
    fn default_or_panic_has_no_empty_constant() {
        assert_no_associated_fn!(DefaultOrPanicShort, EMPTY);
    }

    #[test]
    fn callback_text_without_the_flag_has_no_default() {
        assert_not_impl!(CallbackText: Default);
    }
}

#[cfg(test)]
mod large_domain {
    use super::*;

    #[test]
    fn admits_its_last_literal() {
        let value = "v2999";

        let text = LargeDomainText::try_from_str(value);

        assert!(text.is_ok(), "{value}");
    }

    #[test]
    fn rejects_a_text_outside_it() {
        let value = "v3000";

        let text = LargeDomainText::try_from_str(value);

        assert!(text.is_err(), "{value}");
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn nightly_makes_default_const() {
        let text = NIGHTLY_DEFAULT_TEXT;

        assert_eq!(text.as_str(), "");
    }

    #[test]
    fn nightly_makes_default_or_panic_const() {
        let text = CONST_DEFAULT_SHORT;

        assert_eq!(text.as_str(), "");
    }

    #[test]
    fn nightly_makes_owned_operations_const() {
        const MADE: NightlyKonstText =
            match NightlyKonstText::try_make(String::new()) {
                Ok(text) => text,
                Err(()) => panic!("unvalidated text accepts every value"),
            };
        const FROM: NightlyKonstText = NightlyKonstText::from(String::new());
        const INNER: String = MADE.into_inner();
        const BYTES: Vec<u8> = FROM.into_bytes();

        assert_eq!(INNER, "");
        assert!(BYTES.is_empty());
    }
}
