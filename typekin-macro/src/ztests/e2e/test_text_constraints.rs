use serde_test::{
    Token as SerdeToken,
    assert_de_tokens_error,
    assert_tokens,
};
use typekin::prelude::*;

use crate::fx_messages::panic_message;
use crate::fx_text_constraints::*;
use crate::*;

/// `len`: the byte length lies in the range.
#[cfg(test)]
mod len {
    use super::*;

    #[test]
    fn accepts_the_lower_bound() {
        let text = "Ada";

        let name = DisplayName::try_from_str(text);

        assert!(name.is_ok(), "{text}");
    }

    #[test]
    fn accepts_the_inclusive_upper_bound() {
        let text = "a".repeat(30);

        let name = DisplayName::try_from_str(&text);

        assert!(name.is_ok(), "{text}");
    }

    #[test]
    fn rejects_below_the_range_with_the_length() {
        let text = "Al";

        let error = DisplayName::try_from_str(text).unwrap_err();

        assert_eq!(error, DisplayNameError::Length { length: 2 }, "{text}");
    }

    #[test]
    fn rejects_above_the_range_with_the_length() {
        let text = "a".repeat(31);

        let error = DisplayName::try_from_str(&text).unwrap_err();

        assert_eq!(error, DisplayNameError::Length { length: 31 }, "{text}");
    }

    #[test]
    fn counts_bytes_not_characters() {
        let (fits, long) = ("é".repeat(8), "é".repeat(9));

        let fits = DeviceText::try_from_str(&fits);
        let long = DeviceText::try_from_str(&long).unwrap_err();

        assert!(fits.is_ok());
        assert_eq!(long, DeviceTextError::Length { length: 18 });
    }

    #[test]
    fn open_upper_bound_admits_long_text() {
        let text = "a".repeat(1000);

        let id = ToolId::try_from_str(&text);

        assert!(id.is_ok(), "{text}");
    }

    #[test]
    fn open_upper_bound_rejects_the_empty_text() {
        let text = "";

        let error = ToolId::try_from_str(text).unwrap_err();

        assert_eq!(error, ToolIdError::Length { length: 0 }, "{text}");
    }

    #[test]
    fn upper_bound_alone_admits_the_empty_text() {
        let text = "";

        let device = DeviceText::try_from_str(text);

        assert!(device.is_ok(), "{text}");
    }

    #[test]
    fn exclusive_upper_bound_rejects_its_end() {
        let (inside, end) = ("abc", "abcd");

        let inside = Pair::try_from_str(inside);
        let end = Pair::try_from_str(end);

        assert!(inside.is_ok());
        assert!(end.is_err());
    }
}

/// `chars`, `forbid`, `allow`, and `case`: each character passes.
#[cfg(test)]
mod characters {
    use super::*;

    #[test]
    fn chars_accepts_its_classes_and_characters() {
        let text = "Ada Love-lace_2";

        let name = DisplayName::try_from_str(text);

        assert!(name.is_ok(), "{text}");
    }

    #[test]
    fn chars_rejects_the_first_other_character_at_its_offset() {
        let text = "Ada!?";

        let error = DisplayName::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            DisplayNameError::Chars {
                character: '!',
                offset: 3,
            },
            "{text}",
        );
    }

    #[test]
    fn chars_rejects_a_character_above_ascii() {
        let text = "Adaé";

        let error = DisplayName::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            DisplayNameError::Chars {
                character: 'é',
                offset: 3,
            },
            "{text}",
        );
    }

    #[test]
    fn chars_accepts_members_above_ascii() {
        let text = "café€";

        let accented = Accented::try_from_str(text);

        assert!(accented.is_ok(), "{text}");
    }

    #[test]
    fn chars_above_ascii_reports_byte_offsets() {
        let text = "é€ü";

        let error = Accented::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            AccentedError::Chars {
                character: 'ü',
                offset: 5,
            },
            "{text}",
        );
    }

    #[test]
    fn chars_above_ascii_reject_an_ascii_character() {
        let text = "éA";

        let error = Accented::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            AccentedError::Chars {
                character: 'A',
                offset: 2,
            },
            "{text}",
        );
    }

    #[test]
    fn forbid_rejects_its_members() {
        let text = "bin/tool";

        let error = ToolId::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            ToolIdError::Forbid {
                character: '/',
                offset: 3,
            },
            "{text}",
        );
    }

    #[test]
    fn forbid_beside_chars_leaves_chars_its_own_rejections() {
        let text = "a b";

        let error = ToolId::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            ToolIdError::Chars {
                character: ' ',
                offset: 1,
            },
            "{text}",
        );
    }

    #[test]
    fn forbid_alone_admits_every_other_character() {
        let text = "naïve €";

        let device = DeviceText::try_from_str(text);

        assert!(device.is_ok(), "{text}");
    }

    #[test]
    fn forbid_rejects_a_nul() {
        let text = "a\0b";

        let error = DeviceText::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            DeviceTextError::Forbid {
                character: '\0',
                offset: 1,
            },
            "{text:?}",
        );
    }

    #[test]
    fn allow_wins_over_forbid() {
        let text = "a\tb";

        let field = FieldValue::try_from_str(text);

        assert!(field.is_ok(), "{text:?}");
    }

    #[test]
    fn forbid_rejects_what_allow_does_not_list() {
        let text = "a\nb";

        let error = FieldValue::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            FieldValueError::Forbid {
                character: '\n',
                offset: 1,
            },
            "{text:?}",
        );
    }

    #[test]
    fn case_lower_rejects_an_upper_case_letter() {
        let text = "my-Token";

        let error = Token::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            TokenError::Case {
                character: 'T',
                offset: 3,
            },
            "{text}",
        );
    }

    #[test]
    fn chars_is_attributed_before_case() {
        let text = "my!Token";

        let error = Token::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            TokenError::Chars {
                character: '!',
                offset: 2,
            },
            "{text}",
        );
    }

    #[test]
    fn case_upper_rejects_a_lower_case_letter() {
        let text = "LOUd";

        let error = Shout::try_from_str(text).unwrap_err();

        assert_eq!(
            error,
            ShoutError::Case {
                character: 'd',
                offset: 3,
            },
            "{text}",
        );
    }

    #[test]
    fn case_is_ascii_only() {
        let text = "LOUD É é!";

        let shout = Shout::try_from_str(text);

        assert!(shout.is_ok(), "{text}");
    }

    #[test]
    fn length_is_checked_before_characters() {
        let text = "a!";

        let error = DisplayName::try_from_str(text).unwrap_err();

        assert_eq!(error, DisplayNameError::Length { length: 2 }, "{text}");
    }
}

/// Messages, the error type, and the default `error = ()`.
#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn length_error_appends_the_length() {
        let text = "Al";

        let error = DisplayName::try_from_str(text).unwrap_err();

        assert_eq!(error.message(), "DisplayName: length not in 3..=30");
        assert_eq!(error.to_string(), "DisplayName: length not in 3..=30: 2");
    }

    #[test]
    fn chars_error_appends_the_character() {
        let text = "Ada!";

        let error = DisplayName::try_from_str(text).unwrap_err();

        assert_eq!(
            error.message(),
            "DisplayName: character not allowed by chars",
        );
        assert_eq!(
            error.to_string(),
            "DisplayName: character not allowed by chars: !",
        );
    }

    #[test]
    fn forbid_error_names_forbid() {
        let text = "bin/tool";

        let error = ToolId::try_from_str(text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "ToolId: character not allowed by forbid: /",
        );
    }

    #[test]
    fn case_error_names_case() {
        let text = "Token";

        let error = Token::try_from_str(text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "Token: character not allowed by case: T"
        );
    }

    #[test]
    fn a_control_character_is_escaped() {
        let text = "a\0b";

        let error = DeviceText::try_from_str(text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "DeviceText: character not allowed by forbid: \\0",
        );
    }

    #[test]
    fn callback_rejection_keeps_the_callbacks_message() {
        let text = "admin";

        let error = User::try_from_str(text).unwrap_err();

        assert_eq!(error, UserError::NotAdmin, "{text}");
        assert_eq!(error.to_string(), "User: value rejected by not_admin");
    }

    #[test]
    fn constraints_are_checked_before_callbacks() {
        let text = "ad";

        let error = User::try_from_str(text).unwrap_err();

        assert_eq!(error, UserError::Length { length: 2 }, "{text}");
    }

    #[test]
    fn noun_replaces_the_type_name() {
        let text = "12345";

        let panic = panic_message(|| {
            let _ = Pin::try_from_str("1").unwrap() + "2345";
        });
        let rejected = Pin::try_from_str(text);

        assert!(rejected.is_err(), "{text}");
        assert_eq!(
            panic,
            "pin code: text addition result rejected by len, chars",
        );
    }

    #[test]
    fn message_replaces_every_ingress_message() {
        let (long, letter) = ("12345", "1a");

        let long = PinCode::try_from_str(long).unwrap_err();
        let letter = PinCode::try_from_str(letter).unwrap_err();

        assert_eq!(long.to_string(), "not a pin: 5");
        assert_eq!(letter.to_string(), "not a pin: a");
    }

    #[test]
    fn panics_name_every_rejecting_key_and_callback() {
        let user = User::try_from_str("ada").unwrap();

        let panic = panic_message(|| {
            let _ = user + "!";
        });

        assert_eq!(
            panic,
            "User: text addition result rejected by len, chars, not_admin",
        );
    }

    #[test]
    fn unit_error_rejects_with_unit() {
        let text = "12a";

        let rejected = Digits::try_from_str(text);

        assert_eq!(rejected, Err(()), "{text}");
    }

    #[test]
    fn error_without_foreign_payload_is_copy_and_eq_without_hash() {
        accepts_copy::<DisplayNameError>();
        accepts_eq::<DisplayNameError>();
        assert_not_impl!(DisplayNameError: core::hash::Hash);
    }

    #[test]
    fn result_keeps_the_size_of_string() {
        let result = size_of::<Result<DisplayName, DisplayNameError>>();

        assert_eq!(result, size_of::<String>());
    }

    #[test]
    fn string_text_message_is_const() {
        const MESSAGE: &str = DisplayNameError::Length { length: 0 }.message();

        assert_eq!(MESSAGE, "DisplayName: length not in 3..=30");
    }
}

/// Serde rejects as `Display` does.
#[cfg(test)]
mod serde {
    use super::*;

    #[test]
    fn round_trip() {
        let name = DisplayName::try_from_str("Ada").unwrap();

        assert_tokens(&name, &[SerdeToken::Str("Ada")]);
    }

    #[test]
    fn length_rejection_appends_the_length() {
        assert_de_tokens_error::<DisplayName>(
            &[SerdeToken::Str("Al")],
            "DisplayName: length not in 3..=30: 2",
        );
    }

    #[test]
    fn character_rejection_appends_the_character() {
        assert_de_tokens_error::<DisplayName>(
            &[SerdeToken::Str("Ada!")],
            "DisplayName: character not allowed by chars: !",
        );
    }

    #[test]
    fn callback_rejection_appends_the_value() {
        assert_de_tokens_error::<User>(
            &[SerdeToken::Str("admin")],
            "User: value rejected by not_admin: admin",
        );
    }

    #[test]
    fn unit_error_still_reports_the_part() {
        assert_de_tokens_error::<Digits>(
            &[SerdeToken::Str("12a")],
            "Digits: character not allowed by chars: a",
        );
    }
}

/// Mutation revalidates every constraint.
#[cfg(test)]
mod mutation {
    use super::*;

    #[test]
    fn push_of_a_rejected_character_fails() {
        let name = DisplayName::try_from_str("Ada").unwrap();

        let error = name.try_push('!').unwrap_err();

        assert_eq!(
            error,
            DisplayNameError::Chars {
                character: '!',
                offset: 3,
            },
        );
    }

    #[test]
    fn truncate_below_the_length_fails() {
        let name = DisplayName::try_from_str("Ada").unwrap();

        let error = name.try_truncate(2).unwrap_err();

        assert_eq!(error, DisplayNameError::Length { length: 2 });
    }

    #[test]
    fn map_into_the_other_case_fails() {
        let token = Token::try_from_str("token").unwrap();

        let error = token.map(|it| it.make_ascii_uppercase()).unwrap_err();

        assert_eq!(
            error,
            TokenError::Case {
                character: 'T',
                offset: 0,
            },
        );
    }

    #[test]
    #[should_panic(
        expected = "DisplayName: text addition result rejected by len, chars"
    )]
    fn add_of_a_rejected_character_panics() {
        let name = DisplayName::try_from_str("Ada").unwrap();

        let _ = name + "!";
    }

    #[test]
    fn valid_edit_succeeds() {
        let name = DisplayName::try_from_str("Ada").unwrap();

        let name = name.try_push_str(" Lovelace").unwrap();

        assert_eq!(name.as_str(), "Ada Lovelace");
    }
}

/// Appending edits check only the new length and what they append, and
/// report what `try_make` reports on the result.
#[cfg(test)]
mod appending {
    use super::*;

    #[test]
    fn push_str_past_len_reports_the_length() {
        let (base, appended) = ("Ada", " Lovelace and Charles Babbage");

        let pushed = DisplayName::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = DisplayName::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed, Err(DisplayNameError::Length { length: 32 }));
    }

    #[test]
    fn push_str_reports_the_first_rejected_character_at_its_offset() {
        let (base, appended) = ("Ada", " L!v?");

        let pushed = DisplayName::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = DisplayName::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(DisplayNameError::Chars {
                character: '!',
                offset: 5,
            }),
        );
    }

    #[test]
    fn push_reports_forbid() {
        let (base, appended) = ("bin", '/');

        let pushed = ToolId::try_from_str(base).unwrap().try_push(appended);

        let made = ToolId::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(ToolIdError::Forbid {
                character: '/',
                offset: 3,
            }),
        );
    }

    #[test]
    fn push_str_keeps_the_allow_exceptions() {
        let (base, appended) = ("a", "\tb\u{1}");

        let pushed = FieldValue::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = FieldValue::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FieldValueError::Forbid {
                character: '\u{1}',
                offset: 3,
            }),
        );
    }

    #[test]
    fn push_reports_case() {
        let (base, appended) = ("tok", 'T');

        let pushed = Token::try_from_str(base).unwrap().try_push(appended);

        let made = Token::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(TokenError::Case {
                character: 'T',
                offset: 3,
            }),
        );
    }

    #[test]
    fn push_str_decodes_characters_above_ascii() {
        let (base, appended) = ("é", "€aß");

        let pushed =
            Accented::try_from_str(base).unwrap().try_push_str(appended);

        let made = Accented::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(AccentedError::Chars {
                character: 'ß',
                offset: 6,
            }),
        );
    }

    #[test]
    fn push_str_accepts_characters_above_ascii() {
        let (base, appended) = ("é", "€a");

        let pushed =
            Accented::try_from_str(base).unwrap().try_push_str(appended);

        let made = Accented::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed.unwrap().as_str(), "é€a");
    }

    #[test]
    fn push_past_len_under_the_unit_error_rejects_with_unit() {
        let (base, appended) = ("12345678", '9');

        let pushed = Digits::try_from_str(base).unwrap().try_push(appended);

        let made = Digits::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed, Err(()));
    }

    #[test]
    fn push_of_a_rejected_character_under_the_unit_error_rejects_with_unit() {
        let (base, appended) = ("12", 'a');

        let pushed = Digits::try_from_str(base).unwrap().try_push(appended);

        let made = Digits::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed, Err(()));
    }

    #[test]
    fn add_builds_what_try_make_builds() {
        let (base, appended) = ("tok", "-en");

        let added = Token::try_from_str(base).unwrap() + appended;

        let made = Token::try_from_str(&format!("{base}{appended}"));
        assert_eq!(Ok(added), made);
    }

    #[test]
    #[should_panic(
        expected = "Token: text addition result rejected by len, chars, case"
    )]
    fn add_of_the_other_case_panics() {
        let token = Token::try_from_str("tok").unwrap();

        let _ = token + "-En";
    }
}

/// The default facet's appending edits (`TextEdit`) report what
/// `try_make` reports on the result, as the inline ones do.
#[cfg(test)]
mod appending_facet {
    use super::*;

    #[test]
    fn push_str_past_len_reports_the_length() {
        let (base, appended) = ("Ada", " Lovelace and Charles Babbage");

        let pushed = FacetDisplayName::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = FacetDisplayName::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed, Err(FacetDisplayNameError::Length { length: 32 }));
    }

    #[test]
    fn push_str_reports_the_first_rejected_character_at_its_offset() {
        let (base, appended) = ("Ada", " L!v?");

        let pushed = FacetDisplayName::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = FacetDisplayName::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FacetDisplayNameError::Chars {
                character: '!',
                offset: 5,
            }),
        );
    }

    #[test]
    fn generic_push_str_reports_what_try_make_reports() {
        let (base, appended) = ("Ada", " L!v?");

        let pushed = crate::fx_facet_text::appended(
            FacetDisplayName::try_from_str(base).unwrap(),
            appended,
        );

        let made = FacetDisplayName::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
    }

    #[test]
    fn push_reports_forbid() {
        let (base, appended) = ("bin", '/');

        let pushed =
            FacetToolId::try_from_str(base).unwrap().try_push(appended);

        let made = FacetToolId::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FacetToolIdError::Forbid {
                character: '/',
                offset: 3,
            }),
        );
    }

    #[test]
    fn push_str_keeps_the_allow_exceptions() {
        let (base, appended) = ("a", "\tb\u{1}");

        let pushed = FacetFieldValue::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = FacetFieldValue::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FacetFieldValueError::Forbid {
                character: '\u{1}',
                offset: 3,
            }),
        );
    }

    #[test]
    fn push_reports_case() {
        let (base, appended) = ("tok", 'T');

        let pushed = FacetToken::try_from_str(base).unwrap().try_push(appended);

        let made = FacetToken::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FacetTokenError::Case {
                character: 'T',
                offset: 3,
            }),
        );
    }

    #[test]
    fn push_str_decodes_characters_above_ascii() {
        let (base, appended) = ("é", "€aß");

        let pushed = FacetAccented::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = FacetAccented::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FacetAccentedError::Chars {
                character: 'ß',
                offset: 6,
            }),
        );
    }

    #[test]
    fn push_str_accepts_characters_above_ascii() {
        let (base, appended) = ("é", "€a");

        let pushed = FacetAccented::try_from_str(base)
            .unwrap()
            .try_push_str(appended);

        let made = FacetAccented::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed.unwrap().as_str(), "é€a");
    }

    #[test]
    fn push_past_len_under_the_unit_error_rejects_with_unit() {
        let (base, appended) = ("12345678", '9');

        let pushed =
            FacetDigits::try_from_str(base).unwrap().try_push(appended);

        let made = FacetDigits::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed, Err(()));
    }

    #[test]
    fn push_of_a_rejected_character_under_the_unit_error_rejects_with_unit() {
        let (base, appended) = ("12", 'a');

        let pushed =
            FacetDigits::try_from_str(base).unwrap().try_push(appended);

        let made = FacetDigits::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(pushed, Err(()));
    }

    #[test]
    fn add_builds_what_try_make_builds() {
        let (base, appended) = ("tok", "-en");

        let added = FacetToken::try_from_str(base).unwrap() + appended;

        let made = FacetToken::try_from_str(&format!("{base}{appended}"));
        assert_eq!(Ok(added), made);
    }

    #[test]
    #[should_panic(
        expected = "FacetToken: text addition result rejected by len, chars, case"
    )]
    fn add_of_the_other_case_panics() {
        let token = FacetToken::try_from_str("tok").unwrap();

        let _ = token + "-En";
    }

    #[test]
    fn try_construct_rejects_an_invalid_prefix() {
        let raw = String::from("A!da Lovelace");

        let constructed =
            <FacetDisplayName as typekin::facet::Typekin>::try_construct(
                raw.clone(),
            );

        let made = FacetDisplayName::try_from_str(&raw);
        assert_eq!(constructed, made);
        assert_eq!(
            constructed,
            Err(FacetDisplayNameError::Chars {
                character: '!',
                offset: 1,
            }),
        );
    }

    #[test]
    fn qualified_trait_push_reports_the_offset_in_the_whole_text() {
        let (base, appended) = ("Ada", '!');
        let name = FacetDisplayName::try_from_str(base).unwrap();

        let pushed = <FacetDisplayName as TextEdit>::try_push(name, appended);

        let made = FacetDisplayName::try_from_str(&format!("{base}{appended}"));
        assert_eq!(pushed, made);
        assert_eq!(
            pushed,
            Err(FacetDisplayNameError::Chars {
                character: '!',
                offset: 3,
            }),
        );
    }

    #[test]
    fn facet_edits_take_no_raw_string_with_a_checked_prefix() {
        assert_no_associated_fn!(FacetDisplayName, try_construct_appended);
    }
}

/// Generated traits and constants.
#[cfg(test)]
mod surface {
    use super::*;

    #[test]
    fn constrained_text_has_no_infallible_from() {
        assert_not_impl!(DisplayName: From<String>);
        assert_not_impl!(DisplayName: From<&'static str>);
    }

    #[test]
    fn default_builds_the_empty_text_where_len_admits_it() {
        let device = DeviceText::default();

        assert_eq!(device, DeviceText::EMPTY);
        assert_eq!(device.as_str(), "");
    }
}

#[cfg(test)]
mod domains {
    use super::*;

    #[test]
    fn literal_domain_publishes_the_accepted_values() {
        let values = Hue::DOMAIN.values();

        assert_eq!(
            values,
            Some(
                [
                    "red",
                    "green"
                ]
                .as_slice()
            )
        );
    }

    #[test]
    fn literal_domain_is_published_as_written() {
        assert_eq!(
            Hue::DOMAIN.domain_dsl(),
            Some("domain = {\"red\", \"green\"}")
        );
    }

    #[test]
    fn constraints_are_published_beside_the_functions() {
        assert_eq!(
            User::DOMAIN.domain_dsl(),
            Some(
                "len = 3..=10, chars = ascii_lowercase, \
                domain = self::not_admin(_)"
            )
        );
    }

    #[test]
    fn a_visible_field_still_publishes_what_validation_accepts() {
        assert_eq!(
            OpenWord::DOMAIN.domain_dsl(),
            Some("len = 1..=8, chars = ascii_lowercase")
        );
    }

    #[test]
    fn length_domain_normalizes_exclusive_ends() {
        let length = Pair::DOMAIN.length();

        assert_eq!(length, (2..=3).into());
    }

    #[test]
    fn character_domain_combines_classes_and_case() {
        let chars = Token::DOMAIN.chars();

        assert_eq!(
            chars,
            &[
                45..=45,
                48..=57,
                97..=122
            ]
        );
    }

    #[test]
    fn character_domain_includes_non_ascii_scalars() {
        let chars = FacetAccented::DOMAIN.chars();

        assert_eq!(
            chars,
            &[
                97..=122,
                0xe9..=0xe9,
                0x20ac..=0x20ac
            ]
        );
    }

    #[test]
    fn callbacks_preserve_the_declared_shape() {
        let domain = User::DOMAIN;

        assert_eq!(domain.length(), (3..=10).into());
        assert_eq!(domain.chars(), &[97..=122]);
        assert_eq!(domain.values(), None);
    }
}

/// Friends between declarative types.
#[cfg(test)]
mod typekin_friends {
    use super::*;

    #[test]
    fn implied_source_constructs_its_value() {
        let word = Word::try_from_str("hello").unwrap();

        let phrase = Phrase::of(word);

        assert_eq!(phrase.as_str(), "hello");
    }

    #[test]
    fn narrower_characters_still_validate_a_valid_value() {
        let letters = Letters::try_from_str("AB").unwrap();

        let initials = Initials::of(letters);

        assert_eq!(initials.as_str(), "AB");
    }

    #[test]
    #[should_panic(expected = "Initials: friend value rejected by len, chars")]
    fn narrower_characters_reject_an_invalid_value() {
        let letters = Letters::try_from_str("ab").unwrap();

        let _ = Initials::of(letters);
    }

    #[test]
    #[should_panic(
        expected = "Command: friend value rejected by len, chars, not_stop"
    )]
    fn implied_constraints_still_run_the_callback() {
        let word = Word::try_from_str("stop").unwrap();

        let _ = Command::of(word);
    }

    #[test]
    fn visible_target_checks_its_declared_literal_set() {
        let text = "red";
        let hue = Hue::try_from_str(text).unwrap();

        let paint = OpenPaint::try_of(hue);

        assert!(paint.is_err(), "{text}");
    }

    #[test]
    fn literal_subset_checks_the_entire_unicode_scalar() {
        let text = "𐀀";
        let symbol = Symbols::try_make(text).unwrap();

        let converted = OtherSymbols::try_of(symbol);

        assert!(converted.is_err(), "{text}");
    }

    #[test]
    fn try_of_still_runs_the_callback() {
        let word = Word::try_from_str("stop").unwrap();

        let command = Command::try_of(word);

        assert!(command.is_err());
    }

    #[test]
    fn try_of_validates_what_is_not_float_within() {
        let letters = Letters::try_from_str("ab").unwrap();

        let initials = Initials::try_of(letters);

        assert!(initials.is_err());
    }
}

/// A hand-written friend does not vouch for its published domain, whatever
/// the features.
#[cfg(test)]
mod unvouched_sources {
    use super::*;

    #[test]
    #[should_panic(expected = "Caption: friend value rejected by len, chars")]
    fn of_validates_a_lookalike_value() {
        let lookalike = WordLookalike(String::from("NOT A WORD!"));

        let _ = Caption::of(lookalike);
    }

    #[test]
    fn try_of_rejects_a_lookalike_value() {
        let lookalike = WordLookalike(String::from("NOT A WORD!"));

        let caption = Caption::try_of(lookalike);

        assert!(caption.is_err());
    }

    #[test]
    fn of_builds_an_honest_lookalike_value() {
        let lookalike = WordLookalike(String::from("hello"));

        let caption = Caption::of(lookalike);

        assert_eq!(caption.as_str(), "hello");
    }
}

/// Friends whose field code outside it can write.
#[cfg(test)]
mod visible_field_sources {
    use super::*;

    #[test]
    fn publish_every_length_and_character() {
        let length = OpenWord::DOMAIN.length();
        let chars = OpenWord::DOMAIN.chars();

        assert_eq!(length, (0..=usize::MAX as u64).into());
        assert_eq!(chars, &[0..=0x10_FFFF]);
    }

    #[test]
    fn publish_no_literal_domain() {
        let values = OpenHue::DOMAIN.values();

        assert_eq!(values, None);
    }

    #[test]
    #[should_panic(expected = "Sentence: friend value rejected by len, chars")]
    fn of_validates_a_written_value() {
        let word = written_word("THIS IS NOT VALID!");

        let _ = Sentence::of(word);
    }

    #[test]
    fn try_of_rejects_a_written_value() {
        let word = written_word("THIS IS NOT VALID!");

        let sentence = Sentence::try_of(word);

        assert!(sentence.is_err());
    }

    #[test]
    fn try_of_rejects_a_written_literal_against_constraints() {
        let hue = written_hue("THIS IS NOT VALID!");

        let sentence = Sentence::try_of(hue);

        assert!(sentence.is_err());
    }

    #[test]
    #[should_panic(expected = "Paint: friend value not in")]
    fn of_validates_a_written_literal() {
        let hue = written_hue("purple");

        let _ = Paint::of(hue);
    }

    #[test]
    fn try_of_rejects_a_written_literal() {
        let hue = written_hue("purple");

        let paint = Paint::try_of(hue);

        assert!(paint.is_err());
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn nightly_makes_the_checks_const() {
        const LENGTH: ConstPinError = match ConstPin::try_make(String::new()) {
            Ok(_) => panic!("len rejects the empty text"),
            Err(error) => error,
        };

        assert_eq!(LENGTH, ConstPinError::Length { length: 0 });
    }
}

/// With the feature `unsafe`, generated texts vouch for their domain, so what
/// it implies is not checked again.
#[cfg(all(test, feature = "unsafe"))]
mod vouched {
    use super::*;

    #[test]
    fn implied_source_skips_validation() {
        let outside = word_outside("NOT A WORD!");

        let phrase = Phrase::of(outside);

        assert_eq!(phrase.as_str(), "NOT A WORD!");
    }

    #[test]
    fn implied_constraints_skip_only_the_declarative_part() {
        let outside = word_outside("NOT A WORD!");

        let command = Command::of(outside);

        assert_eq!(command.as_str(), "NOT A WORD!");
    }

    #[test]
    fn literal_source_whose_values_pass_is_implied() {
        let outside = hue_outside("NOT A HUE!");

        let tint = Tint::of(outside);

        assert_eq!(tint.as_str(), "NOT A HUE!");
    }

    #[test]
    fn literal_subset_skips_the_membership_check() {
        let text = "purple";
        let outside = hue_outside(text);

        let paint = Paint::of(outside);

        assert_eq!(paint.as_str(), text);
    }

    #[test]
    fn try_of_skips_only_the_declarative_part() {
        let outside = word_outside("NOT A WORD!");

        let command = Command::try_of(outside);

        assert!(command.is_ok());
        assert_eq!(command.unwrap().as_str(), "NOT A WORD!");
    }

    #[test]
    fn a_text_vouches() {
        let domain = Word::DOMAIN;

        assert!(domain.is_vouched());
        assert_eq!(domain.length(), (1..=8).into());
        assert_eq!(domain.chars(), &[97..=122]);
    }
}

/// Without the feature `unsafe` nothing vouches: a source is checked even where
/// its published domain implies the target's.
#[cfg(all(test, not(feature = "unsafe")))]
mod unvouched_by_default {
    use super::*;

    #[test]
    fn a_text_does_not_vouch() {
        let domain = Word::DOMAIN;

        assert!(!domain.is_vouched());
        assert_eq!(domain.length(), (1..=8).into());
        assert_eq!(domain.chars(), &[97..=122]);
    }

    #[test]
    #[should_panic(expected = "Phrase: friend value rejected by len, chars")]
    fn implied_source_is_validated() {
        let outside = word_outside("NOT A WORD!");

        let _ = Phrase::of(outside);
    }

    #[test]
    fn try_of_validates_what_the_source_implies() {
        let outside = word_outside("NOT A WORD!");

        let phrase = Phrase::try_of(outside);

        assert!(phrase.is_err());
    }

    #[test]
    fn literal_source_is_validated() {
        let outside = hue_outside("NOT A HUE!");

        let tint = Tint::try_of(outside);

        assert!(tint.is_err());
    }

    #[test]
    fn literal_subset_checks_the_membership() {
        let text = "purple";
        let outside = hue_outside(text);

        let paint = Paint::try_of(outside);

        assert!(paint.is_err(), "{text}");
    }
}
