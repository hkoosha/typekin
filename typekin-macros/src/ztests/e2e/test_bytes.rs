use std::hash::{
    BuildHasher as _,
    RandomState,
};

use serde_test::{
    Compact,
    Configure,
    Readable,
    Token,
    assert_de_tokens,
    assert_de_tokens_error,
    assert_tokens,
};

use crate::fx_bytes::*;
use crate::*;

#[cfg(test)]
mod construction {
    use super::*;

    #[test]
    fn from_bytes_round_trips_through_bytes_and_raw() {
        let raw = [
            1,
            2,
            3,
        ];
        let value = Bare::from_bytes(raw);
        assert_eq!(value.bytes(), &raw);
        assert_eq!(value.raw(), raw);
    }

    #[test]
    fn from_bytes_and_raw_are_const() {
        assert_eq!(UID_RAW, UID_BYTES);
        const BORROWED: &[u8; 12] = UID.bytes();
        assert_eq!(BORROWED, &UID_BYTES);
    }

    #[test]
    fn arrays_convert_both_ways() {
        let raw = [
            4,
            5,
            6,
        ];
        let value = Bare::from(raw);
        let back: [u8; 3] = value.into();
        let viewed: &[u8] = value.as_ref();
        assert_eq!(back, raw);
        assert_eq!(viewed, &raw[..]);
    }

    #[test]
    fn try_from_bytes_accepts_bytes_the_callbacks_admit() {
        let raw = [
            0,
            0,
            0,
            1,
        ];
        let made = Serial::try_from_bytes(raw);
        assert!(made.is_ok(), "{raw:?}");
        assert_eq!(made.unwrap().bytes(), &raw);
    }

    #[test]
    fn try_from_bytes_rejects_with_the_bytes_by_default() {
        let raw = [0; 4];
        let rejected = PlainSerial::try_from_bytes(raw).unwrap_err();
        assert_eq!(rejected, raw);
    }

    #[test]
    fn try_from_bytes_runs_every_callback() {
        let zero = [0; 4];
        let ones = [0xff; 4];
        let zero_rejected = Serial::try_from_bytes(zero).unwrap_err();
        let ones_rejected = Serial::try_from_bytes(ones).unwrap_err();
        assert_eq!(zero_rejected, SerialError::Invalid(zero));
        assert_eq!(ones_rejected, SerialError::Invalid(ones));
    }

    #[test]
    fn constructor_errors_do_not_grow_the_result() {
        assert_eq!(
            size_of::<Result<Serial, SerialError>>(),
            size_of::<Result<Serial, [u8; 4]>>(),
        );
    }

    #[test]
    fn try_from_validates_like_try_from_bytes() {
        let raw = [0; 4];
        let rejected = Serial::try_from(raw).unwrap_err();
        assert_eq!(rejected, SerialError::Invalid(raw));
        let accepted = Serial::try_from([
            1,
            0,
            0,
            0,
        ]);
        assert!(accepted.is_ok());
    }

    #[test]
    fn try_from_bytes_is_const() {
        const MADE: Result<Serial, SerialError> = Serial::try_from_bytes([
            0,
            1,
            2,
            3,
        ]);
        assert_eq!(
            MADE.unwrap().raw(),
            [
                0,
                1,
                2,
                3
            ]
        );
    }

    #[test]
    fn validated_types_have_no_unchecked_constructor() {
        assert_no_associated_fn!(Serial, from_bytes);
        assert_not_impl!(Serial: From<[u8; 4]>);
        assert_no_associated_fn!(Bare, try_from_bytes);
    }

    #[test]
    fn konst_none_takes_a_runtime_callback() {
        let rejected = RuntimeChecked::try_from_bytes([
            0,
            0,
        ])
        .unwrap_err();
        let accepted = RuntimeChecked::try_from_bytes([
            0,
            1,
        ]);
        assert_eq!(
            rejected,
            [
                0,
                0
            ]
        );
        assert!(accepted.is_ok());
    }

    #[test]
    fn derived_default_is_zero_bytes_of_any_length() {
        let value = Wide::default();
        assert_eq!(value.bytes(), &[0; 40]);
    }
}

#[cfg(test)]
mod traits {
    use super::*;

    #[test]
    fn layout_is_the_array() {
        assert_eq!(size_of::<DeviceUid>(), 12);
        assert_eq!(align_of::<DeviceUid>(), 1);
    }

    #[test]
    fn equal_bytes_are_equal_and_hash_equal() {
        let lhs = Bare::from_bytes([
            1,
            2,
            3,
        ]);
        let rhs = Bare::from_bytes([
            1,
            2,
            3,
        ]);
        let state = RandomState::new();
        assert_eq!(lhs, rhs);
        assert_eq!(state.hash_one(lhs), state.hash_one(rhs));
        assert_ne!(
            lhs,
            Bare::from_bytes([
                1,
                2,
                4
            ])
        );
    }

    #[test]
    fn order_is_byte_by_byte() {
        let low = Bare::from_bytes([
            0,
            0xff,
            0xff,
        ]);
        let high = Bare::from_bytes([
            1,
            0,
            0,
        ]);
        assert!(low < high);
        assert_eq!(low.max(high), high);
    }

    #[test]
    fn constants_match_as_patterns() {
        let value = DeviceUid::from_bytes(UID_BYTES);
        let matched = match value {
            UID => true,
            _ => false,
        };
        assert!(matched);
    }

    #[test]
    fn konst_nightly_compares_in_constants() {
        const SAME: bool = ConstEq::from_bytes([
            1,
            2,
        ]) == ConstEq::from_bytes([
            1,
            2,
        ]);
        const LESS: bool = ConstEq::from_bytes([
            1,
            2,
        ]) < ConstEq::from_bytes([
            2,
            0,
        ]);
        assert!(SAME);
        assert!(LESS);
    }

    #[test]
    fn without_removes_debug_hash_and_ord() {
        assert_not_impl!(Minimal: core::fmt::Debug);
        assert_not_impl!(Minimal: core::hash::Hash);
        assert_not_impl!(Minimal: PartialOrd);
        let value = Minimal::from_bytes([
            1,
            2,
            3,
        ]);
        assert!(
            value
                == Minimal::from_bytes([
                    1,
                    2,
                    3
                ])
        );
    }

    #[test]
    fn text_formats_are_opt_in() {
        assert_not_impl!(Bare: core::fmt::Display);
        assert_not_impl!(Bare: core::str::FromStr);
        assert_not_impl!(Bare: ::serde::Serialize);
        assert_not_impl!(Bare: ::serde::Deserialize<'static>);
    }

    #[test]
    fn errors_have_no_hash() {
        assert_not_impl!(TagError: core::hash::Hash);
        assert_not_impl!(TagParseError: core::hash::Hash);
    }
}

#[cfg(test)]
mod formatting {
    use super::*;

    #[test]
    fn display_writes_zero_padded_lower_hex() {
        let text = UID.to_string();
        assert_eq!(text, UID_TEXT);
        assert_eq!(text.len(), 24);
    }

    #[test]
    fn display_writes_upper_hex_with_hex_upper() {
        let mac = UpperMac::from_bytes([
            0x00,
            0x1b,
            0x44,
            0x11,
            0x3a,
            0xb7,
        ]);
        assert_eq!(mac.to_string(), "001B44113AB7");
    }

    #[test]
    fn display_honors_width_and_alignment() {
        let mac = UpperMac::from_bytes([0xab; 6]);
        assert_eq!(format!("{mac:>14}|"), "  ABABABABABAB|");
        assert_eq!(format!("{mac:-<13}|"), "ABABABABABAB-|");
    }

    #[test]
    fn debug_writes_the_type_and_its_hex() {
        assert_eq!(format!("{UID:?}"), "DeviceUid(00a102030405060708090aff)");
        let mac = UpperMac::from_bytes([0x0f; 6]);
        assert_eq!(format!("{mac:?}"), "UpperMac(0F0F0F0F0F0F)");
    }

    #[test]
    fn display_does_not_allocate() {
        let (text, allocations) = allocations_during(|| render(UID));
        assert_eq!(text.as_str(), UID_TEXT);
        assert_eq!(allocations, 0);
    }

    #[test]
    fn allocation_count_sees_an_allocation() {
        let (text, allocations) = allocations_during(|| UID.to_string());
        assert_eq!(text, UID_TEXT);
        assert!(allocations > 0, "{allocations}");
    }
}

#[cfg(test)]
mod parsing {
    use super::*;

    #[test]
    fn from_str_round_trips_display() {
        let parsed = UID_TEXT.parse::<DeviceUid>();
        assert_eq!(parsed, Ok(UID));
        assert_eq!(parsed.unwrap().to_string(), UID_TEXT);
    }

    #[test]
    fn from_str_accepts_upper_case() {
        let text = "00A102030405060708090AFF";
        let parsed = text.parse::<DeviceUid>();
        assert_eq!(parsed, Ok(UID), "{text}");
    }

    #[test]
    fn from_str_accepts_mixed_case() {
        let text = "00a102030405060708090Aff";
        let parsed = text.parse::<DeviceUid>();
        assert_eq!(parsed, Ok(UID), "{text}");
    }

    #[test]
    fn from_str_rejects_short_text_with_its_length() {
        let text = "0ab";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected, TagParseError::Length(3));
        assert_eq!(rejected.message(), "Tag: text not 4 hex digits");
        assert_eq!(rejected.to_string(), "Tag: text not 4 hex digits: 3");
    }

    #[test]
    fn from_str_rejects_long_text_with_its_length() {
        let text = "0ab01";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected.to_string(), "Tag: text not 4 hex digits: 5");
    }

    #[test]
    fn from_str_rejects_empty_text() {
        let text = "";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected, TagParseError::Length(0));
    }

    #[test]
    fn from_str_rejects_a_character_that_is_not_a_hex_digit() {
        let text = "0agb";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected, TagParseError::Digit('g'));
        assert_eq!(rejected.message(), "Tag: character not a hex digit");
        assert_eq!(rejected.to_string(), "Tag: character not a hex digit: g");
    }

    #[test]
    fn from_str_reports_the_character_before_the_length() {
        let text = "0x1";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected, TagParseError::Digit('x'));
    }

    #[test]
    fn from_str_reports_a_non_ascii_character_whole() {
        let text = "0é0";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected, TagParseError::Digit('é'));
    }

    #[test]
    fn from_str_escapes_a_nul_in_its_message() {
        let text = "0\u{0}00";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(rejected, TagParseError::Digit('\0'), "{text:?}");
        assert_eq!(
            rejected.to_string(),
            "Tag: character not a hex digit: \\0",
            "{text:?}"
        );
    }

    #[test]
    fn from_str_escapes_a_newline_in_its_message() {
        let text = "0\n00";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(
            rejected.to_string(),
            "Tag: character not a hex digit: \\n",
            "{text:?}"
        );
    }

    #[test]
    fn without_callbacks_name_is_the_parse_error() {
        let short = "00a102030405060708090af";
        let digit = "00a102030405060708090afg";
        let short_rejected: DeviceUidError =
            short.parse::<DeviceUid>().unwrap_err();
        let digit_rejected: DeviceUidError =
            digit.parse::<DeviceUid>().unwrap_err();
        assert_eq!(short_rejected, DeviceUidError::Length(23));
        assert_eq!(
            short_rejected.to_string(),
            "DeviceUid: text not 24 hex digits: 23"
        );
        assert_eq!(
            digit_rejected.to_string(),
            "DeviceUid: character not a hex digit: g"
        );
    }

    #[test]
    fn from_str_runs_the_callbacks() {
        let text = "FFFFFFFF";
        let rejected = text.parse::<Serial>().unwrap_err();
        assert_eq!(rejected, SerialParseError::Invalid([0xff; 4]));
        assert_eq!(
            rejected.to_string(),
            "Serial: value rejected by not_all_zero, not_all_ones: ffffffff",
        );
    }

    #[test]
    fn from_str_error_is_unit_by_default() {
        let zero = "00000000".parse::<PlainSerial>();
        let short = "0".parse::<PlainSerial>();
        assert_eq!(zero.unwrap_err(), ());
        assert_eq!(short.unwrap_err(), ());
    }

    #[test]
    fn from_str_does_not_allocate() {
        let (parsed, allocations) =
            allocations_during(|| UID_TEXT.parse::<DeviceUid>());
        assert_eq!(parsed, Ok(UID));
        assert_eq!(allocations, 0);
    }
}

#[cfg(test)]
mod serialization {
    use super::*;

    #[test]
    fn readable_formats_write_the_hex_text() {
        assert_tokens(&UID.readable(), &[Token::Str(UID_TEXT)]);
    }

    #[test]
    fn readable_formats_write_the_configured_case() {
        let mac = UpperMac::from_bytes([
            0xab,
            0xcd,
            0xef,
            0x01,
            0x23,
            0x45,
        ]);
        assert_tokens(&mac.readable(), &[Token::Str("ABCDEF012345")]);
    }

    #[test]
    fn readable_formats_read_either_case() {
        let text = "00A102030405060708090AFF";
        assert_de_tokens(&UID.readable(), &[Token::Str(text)]);
    }

    #[test]
    fn compact_formats_write_a_tuple_of_bytes() {
        let value = Serial::try_from_bytes([
            1,
            2,
            3,
            4,
        ])
        .unwrap();
        assert_tokens(
            &value.compact(),
            &[
                Token::Tuple { len: 4 },
                Token::U8(1),
                Token::U8(2),
                Token::U8(3),
                Token::U8(4),
                Token::TupleEnd,
            ],
        );
    }

    #[test]
    fn compact_formats_read_a_byte_string() {
        let value = Serial::try_from_bytes([
            1,
            2,
            3,
            4,
        ])
        .unwrap();
        assert_de_tokens(
            &value.compact(),
            &[
                Token::Bytes(&[
                    1,
                    2,
                    3,
                    4,
                ]),
            ],
        );
    }

    #[test]
    fn readable_formats_reject_the_length() {
        assert_de_tokens_error::<Readable<DeviceUid>>(
            &[Token::Str("00a1")],
            "DeviceUid: text not 24 hex digits: 4",
        );
    }

    #[test]
    fn readable_formats_reject_a_character_that_is_not_a_hex_digit() {
        assert_de_tokens_error::<Readable<DeviceUid>>(
            &[Token::Str("00a102030405060708090afg")],
            "DeviceUid: character not a hex digit: g",
        );
    }

    #[test]
    fn readable_formats_escape_a_nul() {
        assert_de_tokens_error::<Readable<DeviceUid>>(
            &[Token::Str("00a102030405060708090a\u{0}0")],
            "DeviceUid: character not a hex digit: \\0",
        );
    }

    #[test]
    fn readable_formats_escape_a_newline() {
        assert_de_tokens_error::<Readable<DeviceUid>>(
            &[Token::Str("00a102030405060708090a\n0")],
            "DeviceUid: character not a hex digit: \\n",
        );
    }

    #[test]
    fn readable_formats_run_the_callbacks() {
        assert_de_tokens_error::<Readable<PlainSerial>>(
            &[Token::Str("00000000")],
            "PlainSerial: value rejected by not_all_zero: 00000000",
        );
    }

    #[test]
    fn compact_formats_run_the_callbacks() {
        assert_de_tokens_error::<Compact<Serial>>(
            &[
                Token::Tuple { len: 4 },
                Token::U8(0xff),
                Token::U8(0xff),
                Token::U8(0xff),
                Token::U8(0xff),
                Token::TupleEnd,
            ],
            "Serial: value rejected by not_all_zero, not_all_ones: ffffffff",
        );
    }

    #[test]
    fn compact_byte_strings_run_the_callbacks() {
        assert_de_tokens_error::<Compact<PlainSerial>>(
            &[
                Token::Bytes(&[
                    0,
                    0,
                    0,
                    0,
                ]),
            ],
            "PlainSerial: value rejected by not_all_zero: 00000000",
        );
    }

    #[test]
    fn compact_formats_reject_a_short_tuple() {
        assert_de_tokens_error::<Compact<Serial>>(
            &[
                Token::Tuple { len: 2 },
                Token::U8(1),
                Token::U8(2),
                Token::TupleEnd,
            ],
            "invalid length 2, expected 4 bytes",
        );
    }

    #[test]
    fn compact_formats_reject_a_byte_string_of_another_length() {
        assert_de_tokens_error::<Compact<Serial>>(
            &[
                Token::Bytes(&[
                    1,
                    2,
                    3,
                ]),
            ],
            "invalid length 3, expected 4 bytes",
        );
    }
}

#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn noun_replaces_the_type_in_every_message() {
        let short = "123".parse::<DeviceId>().unwrap_err();
        let digit = "1234567z".parse::<DeviceId>().unwrap_err();
        let zero = DeviceId::try_from_bytes([0; 4]).unwrap_err();
        assert_eq!(short.to_string(), "device id: text not 8 hex digits: 3");
        assert_eq!(
            digit.to_string(),
            "device id: character not a hex digit: z"
        );
        assert_eq!(
            zero.to_string(),
            "device id rejected by not_all_zero: 00000000"
        );
    }

    #[test]
    fn noun_words_the_serde_rejection() {
        assert_de_tokens_error::<Readable<DeviceId>>(
            &[Token::Str("12")],
            "device id: text not 8 hex digits: 2",
        );
    }

    #[test]
    fn message_replaces_the_ingress_message_only() {
        let zero = BlankSerial::try_from_bytes([0; 4]).unwrap_err();
        let short = "1".parse::<BlankSerial>().unwrap_err();
        assert_eq!(zero.message(), "the serial number is blank");
        assert_eq!(zero.to_string(), "the serial number is blank: 00000000");
        assert_eq!(short.to_string(), "BlankSerial: text not 8 hex digits: 1");
    }

    #[test]
    fn error_message_is_const() {
        const MESSAGE: &str = SerialError::Invalid([0; 4]).message();
        assert_eq!(
            MESSAGE,
            "Serial: value rejected by not_all_zero, not_all_ones"
        );
    }

    #[test]
    fn parse_error_message_is_const() {
        const MESSAGE: &str = TagParseError::Length(1).message();
        assert_eq!(MESSAGE, "Tag: text not 4 hex digits");
    }

    #[test]
    fn parse_error_carries_the_rejection_of_the_callbacks() {
        let text = "0000";
        let rejected = text.parse::<Tag>().unwrap_err();
        assert_eq!(
            rejected,
            TagParseError::Invalid([
                0,
                0
            ])
        );
        assert_eq!(
            rejected.to_string(),
            "Tag: value rejected by tag_not_zero: 0000"
        );
    }

    #[test]
    fn error_is_a_core_error() {
        let error = TagParseError::Digit('q');
        let source: &dyn core::error::Error = &error;
        assert_eq!(source.to_string(), "Tag: character not a hex digit: q");
    }
}
