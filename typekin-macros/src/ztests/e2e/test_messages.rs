use typekin::prelude::*;

use crate::fx_messages::*;
use crate::*;

#[cfg(test)]
mod failure_kinds {
    use super::*;

    #[test]
    #[should_panic(expected = "IntervalMs: value not in 200..=60000")]
    fn operator_result_names_the_value() {
        let lhs = IntervalMs::try_make(60000).unwrap();
        let rhs = IntervalMs::try_make(1000).unwrap();
        let _ = lhs + rhs;
    }

    #[test]
    #[should_panic(
        expected = "IntervalMs: operation result not in 200..=60000"
    )]
    fn forward_result_names_the_operation_result() {
        let lhs = IntervalMs::try_make(60000).unwrap();
        let rhs = IntervalMs::try_make(1000).unwrap();
        let _ = lhs.saturating_add(rhs);
    }

    #[test]
    #[should_panic(expected = "IntervalMs: map result not in 200..=60000")]
    fn map_names_the_map_result() {
        let value = IntervalMs::try_make(500).unwrap();
        let _ = value.map(|raw| raw + 100_000);
    }

    #[test]
    #[should_panic(expected = "Odd: default value rejected by is_odd")]
    fn default_or_panic_names_the_default_value() {
        let _ = Odd::default();
    }

    #[test]
    #[should_panic(expected = "Ticket: arithmetic overflow")]
    fn sequential_overflow_names_the_overflow() {
        let maximum = Ticket::make(u8::MAX);
        let _ = maximum + Ticket::make(1);
    }

    #[test]
    #[should_panic(expected = "Name: text addition result rejected by is_name")]
    fn text_addition_names_the_addition_result() {
        let name = Name::try_from_str("ada").unwrap();
        let _ = name + "1";
    }

    #[test]
    #[should_panic(expected = "Name: friend value rejected by is_name")]
    fn untrusted_text_friend_names_the_friend_value() {
        let source = NameSource("Ada".to_string());
        let _ = Name::of(source);
    }

    #[test]
    #[should_panic(expected = "Word: default value rejected by is_name")]
    fn text_default_or_panic_names_the_default_value() {
        let _ = Word::default();
    }

    #[test]
    #[should_panic(expected = "PermValue: value not in ..=3")]
    fn bitflag_from_bits_retain_names_the_value_type() {
        let bits = 4;
        let _ = PermValue::from_bits_retain(bits);
    }
}

#[cfg(test)]
mod verdicts {
    use super::*;

    #[test]
    #[should_panic(expected = "EvenSmall: value rejected by is_even, is_small")]
    fn callbacks_are_named_by_their_last_segment() {
        let value = EvenSmall::try_make(4).unwrap();
        let _ = value + 1u8;
    }

    #[test]
    #[should_panic(
        expected = "EvenUpTo50: value not in ..=50 or rejected by is_even"
    )]
    fn domain_and_callbacks_are_both_named() {
        let value = EvenUpTo50::try_make(50).unwrap();
        let _ = value + 2u8;
    }

    #[test]
    #[should_panic(
        expected = "Proto: text addition result not in {\"tcp\", \"udp\"}"
    )]
    fn text_literal_set_is_named() {
        let proto = Proto::try_from_str("tcp").unwrap();
        let _ = proto + "x";
    }
}

#[cfg(test)]
mod format {
    use super::*;

    #[test]
    fn integral_display_is_the_message_then_the_value() {
        let raw = 50;
        let error = RetryLimit::try_make(raw).unwrap_err();
        assert_eq!(error.to_string(), format!("{}: {raw}", error.message()));
    }

    #[test]
    fn float_display_is_the_message_then_the_value() {
        let raw = 1.5;
        let error = Share::try_make(raw).unwrap_err();
        assert_eq!(error.to_string(), format!("{}: {raw}", error.message()));
    }

    #[test]
    fn panic_is_the_static_part_without_the_value() {
        let raw = 50u8;
        let message = panic_message(|| {
            let _ = RetryLimit::of(raw);
        });
        assert_eq!(message, "retry limit not in 1..=10", "{raw}");
    }

    #[test]
    fn serde_rejection_has_no_quote() {
        let expected =
            "Volume: value not in 1..=100 or rejected by is_quiet: 70";
        assert!(
            !expected.contains([
                '\'',
                '"',
                '`'
            ]),
            "{expected}"
        );
        serde_test::assert_de_tokens_error::<Volume>(
            &[serde_test::Token::U8(70)],
            expected,
        );
    }

    #[test]
    fn parse_error_has_no_quote() {
        let message = RetryLimitParseError.to_string();
        assert_eq!(
            message,
            "retry limit: text not a u8 or value not in 1..=10"
        );
        assert!(
            !message.contains([
                '\'',
                '"',
                '`'
            ]),
            "{message}"
        );
    }

    #[test]
    fn bitflag_parse_error_has_no_quote() {
        let message = AccessValueParseError.to_string();
        assert_eq!(
            message,
            "access: text not Access names and hex bits or value not in ..=3",
        );
        assert!(
            !message.contains([
                '\'',
                '"',
                '`'
            ]),
            "{message}"
        );
    }

    #[test]
    fn text_set_members_are_written_in_debug_form() {
        let error = PhraseError;
        assert_eq!(
            error.message(),
            r#"Phrase: value not in {"say \"hi\", {x}", "a\\b"}"#,
        );
    }
}

#[cfg(test)]
mod wording {
    use serde_test::{
        Token,
        assert_de_tokens_error,
    };

    use super::*;

    #[test]
    fn noun_words_the_try_make_error() {
        let raw = 50;
        let error = RetryLimit::try_make(raw).unwrap_err();
        assert_eq!(error.to_string(), "retry limit not in 1..=10: 50", "{raw}");
    }

    #[test]
    fn noun_words_the_make_panic() {
        let raw = 0u8;
        let message = panic_message(|| {
            let _ = RetryLimit::of(raw);
        });
        assert_eq!(message, "retry limit not in 1..=10", "{raw}");
    }

    #[test]
    fn noun_words_the_serde_rejection() {
        assert_de_tokens_error::<RetryLimit>(
            &[Token::U8(50)],
            "retry limit not in 1..=10: 50",
        );
    }

    #[test]
    fn noun_replaces_the_type_in_other_messages() {
        let lhs = RetryLimit::of(10u8);
        let rhs = RetryLimit::of(10u8);
        let message = panic_message(|| {
            let _ = lhs.saturating_add(rhs);
        });
        assert_eq!(message, "retry limit: operation result not in 1..=10");
    }

    #[test]
    fn message_replaces_the_ingress_static_part() {
        let raw = 50;
        let error = Retries::try_make(raw).unwrap_err();
        assert_eq!(error.message(), "retries must be 1 to 10");
        assert_eq!(error.to_string(), "retries must be 1 to 10: 50", "{raw}");
    }

    #[test]
    fn message_words_the_make_panic() {
        let raw = 50u8;
        let message = panic_message(|| {
            let _ = Retries::of(raw);
        });
        assert_eq!(message, "retries must be 1 to 10", "{raw}");
    }

    #[test]
    fn message_words_the_serde_rejection() {
        assert_de_tokens_error::<Retries>(
            &[Token::U8(0)],
            "retries must be 1 to 10: 0",
        );
    }

    #[test]
    fn noun_beside_message_words_the_other_messages() {
        let lhs = Retries::of(10u8);
        let rhs = Retries::of(10u8);
        let message = panic_message(|| {
            let _ = lhs.saturating_add(rhs);
        });
        assert_eq!(message, "retry limit: operation result not in 1..=10");
    }

    #[test]
    fn message_alone_keeps_the_type_in_other_messages() {
        let lhs = Attempts::of(10u8);
        let rhs = Attempts::of(10u8);
        let message = panic_message(|| {
            let _ = lhs.saturating_add(rhs);
        });
        assert_eq!(message, "Attempts: operation result not in 1..=10");
    }

    #[test]
    fn bitflag_root_noun_words_the_value_type() {
        let bits = 4;
        let error = AccessValue::try_make(bits).unwrap_err();
        assert_eq!(error.to_string(), "access not in ..=3: 4", "{bits}");
    }

    #[test]
    fn packed_noun_words_the_record() {
        let raw = 0x10;
        let error = Tag::try_make(raw).unwrap_err();
        assert_eq!(
            error.to_string(),
            "header has unclaimed bits set or an invalid field: 16",
            "{raw}",
        );
    }

    #[test]
    fn fixed_overlay_noun_words_the_error() {
        let raw = 11;
        let error = BatchSize::try_make(raw).unwrap_err();
        assert_eq!(error.to_string(), "batch size not in 1..=10: 11", "{raw}");
    }
}

#[cfg(test)]
mod reasons {
    use serde_test::{
        Token,
        assert_de_tokens_error,
    };

    use super::*;

    #[test]
    fn try_make_error_carries_the_reason() {
        let value = "ada§".to_string();
        let error = Username::try_make(value).unwrap_err();
        assert!(
            matches!(error, UsernameError::Rejected(NameReason('§'))),
            "{error:?}",
        );
    }

    #[test]
    fn display_appends_the_reason() {
        let value = "ada§";
        let error = Username::try_from_str(value).unwrap_err();
        assert_eq!(error.message(), "Username: value rejected by user_name");
        assert_eq!(
            error.to_string(),
            "Username: value rejected by user_name: contains §, which is not \
            allowed",
            "{value}",
        );
    }

    #[test]
    fn serde_rejection_appends_the_value_then_the_reason() {
        assert_de_tokens_error::<Username>(
            &[Token::Str("ada§")],
            "Username: value rejected by user_name: ada§: contains §, which \
            is not allowed",
        );
    }

    #[test]
    fn serde_rejection_appends_the_reason_without_a_generated_error() {
        assert_de_tokens_error::<Login>(
            &[Token::Str("ada§")],
            "Login: value rejected by user_name: ada§: contains §, which is \
            not allowed",
        );
    }

    #[test]
    fn of_panic_is_the_static_part_without_the_reason() {
        let source = UserSource("ada§".to_string());
        let message = panic_message(|| {
            let _ = Username::of(source);
        });
        assert_eq!(message, "Username: friend value rejected by user_name");
    }

    #[test]
    fn mutation_carries_the_reason() {
        let name = Username::try_from_str("ada").unwrap();
        let pushed = name.try_push('§');
        let error = pushed.unwrap_err();
        assert!(
            matches!(error, UsernameError::Rejected(NameReason('§'))),
            "{error:?}",
        );
    }

    #[test]
    fn bool_callback_rejects_without_a_reason() {
        let value = "adalovelace";
        let error = ShortName::try_from_str(value).unwrap_err();
        assert!(matches!(error, ShortNameError::Invalid), "{error:?}");
        assert_eq!(
            error.to_string(),
            "ShortName: value rejected by is_short, user_name",
            "{value}",
        );
    }

    #[test]
    fn callbacks_run_in_declaration_order() {
        let value = "adalovelace§";
        let error = ShortName::try_from_str(value).unwrap_err();
        assert!(matches!(error, ShortNameError::Invalid), "{error:?}");
    }

    #[test]
    fn reason_callback_beside_a_bool_one_carries_its_reason() {
        let value = "ada§";
        let error = ShortName::try_from_str(value).unwrap_err();
        assert!(
            matches!(error, ShortNameError::Rejected(NameReason('§'))),
            "{error:?}",
        );
    }

    #[test]
    fn unit_error_drops_the_reason() {
        let value = "ada§";
        let made = Login::try_from_str(value);
        assert_eq!(made.err(), Some(()), "{value}");
    }

    #[test]
    fn noun_words_the_reason_error() {
        let value = "ada§";
        let error = Handle::try_from_str(value).unwrap_err();
        assert_eq!(
            error.to_string(),
            "user name rejected by user_name: contains §, which is not \
            allowed",
            "{value}",
        );
    }

    #[test]
    fn debug_writes_the_reason() {
        let error = UsernameError::Rejected(NameReason('§'));
        assert_eq!(
            format!("{error:?}"),
            "Rejected(contains §, which is not allowed)",
        );
    }
}
