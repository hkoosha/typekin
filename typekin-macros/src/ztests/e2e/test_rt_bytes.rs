use serde_test::{
    Configure,
    Readable,
    Token,
    assert_de_tokens_error,
    assert_tokens,
};
use typekin::rt::hex::{
    HexText,
    Rejection,
};
use typekin::rt::prelude::*;

use crate::fx_rt_bytes::*;
use crate::*;

#[cfg(test)]
mod base {
    use super::*;

    #[test]
    fn unvalidated_bytes_construct() {
        let bytes = [
            1,
            2,
            3,
            4,
        ];
        assert_eq!(Uid::construct(bytes).raw(), bytes);
    }

    #[test]
    fn try_construct_runs_the_callbacks() {
        let (zero, one) = (
            [
                0,
                0,
            ],
            [
                0,
                1,
            ],
        );
        assert_eq!(
            Serial::try_construct(zero).unwrap_err(),
            SerialError::Invalid(zero)
        );
        assert_eq!(Typekin::raw(Serial::try_construct(one).unwrap()), one);
    }
}

#[cfg(test)]
mod codec {
    use super::*;

    #[test]
    fn encode_writes_the_type_case() {
        let bytes = [
            0xab,
            0x01,
            0xef,
        ];
        assert_eq!(&digits::<3, Mac>(&bytes), b"AB01EF");
        assert_eq!(
            &Uid::encode(&[
                0xab,
                0x01,
                0xef,
                0x00
            ]),
            b"ab01ef00"
        );
    }

    #[test]
    fn decode_reads_either_case() {
        let text = "aB01eF00";
        assert_eq!(
            Uid::decode(text),
            Ok([
                0xab,
                0x01,
                0xef,
                0x00
            ])
        );
    }

    #[test]
    fn decode_reports_a_digit_before_the_length() {
        let (short, wrong) = ("ab", "zz");
        assert_eq!(Uid::decode(short), Err(Rejection::Length(2)));
        assert_eq!(Uid::decode(wrong), Err(Rejection::Digit('z')));
    }

    #[test]
    fn hex_text_pads_as_asked() {
        let text = HexText(*b"ab01");
        assert_eq!(format!("[{text:>6}]"), "[  ab01]");
        assert_eq!(format!("{text:?}"), "ab01");
    }
}

#[cfg(test)]
mod formatting {
    use super::*;

    #[test]
    fn display_writes_the_digits() {
        let mac = Mac::construct([
            0xab,
            0x01,
            0xef,
        ]);
        assert_eq!(format!("{mac}"), "AB01EF");
        assert_eq!(format!("{mac:<8}|"), "AB01EF  |");
    }

    #[test]
    fn debug_names_the_type() {
        let uid = Uid::construct([
            0,
            1,
            2,
            3,
        ]);
        assert_eq!(format!("{uid:?}"), "Uid(00010203)");
    }

    #[test]
    fn from_str_parses_and_validates() {
        let (valid, zero, short) = ("0a0B", "0000", "0a");
        assert_eq!(
            valid.parse::<Serial>().unwrap().raw(),
            [
                0x0a,
                0x0b
            ]
        );
        assert_eq!(
            zero.parse::<Serial>().unwrap_err(),
            SerialParseError::Invalid([
                0,
                0
            ])
        );
        assert_eq!(
            short.parse::<Serial>().unwrap_err(),
            SerialParseError::Length(2)
        );
    }
}

#[cfg(test)]
mod serialization {
    use super::*;

    #[test]
    fn readable_formats_write_the_hex_text() {
        let uid = Uid::construct([
            0,
            1,
            2,
            0xff,
        ]);
        assert_tokens(&uid.readable(), &[Token::Str("000102ff")]);
    }

    #[test]
    fn readable_formats_reject_a_digit() {
        assert_de_tokens_error::<Readable<Serial>>(
            &[Token::Str("0g00")],
            "Serial: character not a hex digit: g",
        );
    }

    #[test]
    fn readable_formats_escape_a_nul() {
        assert_de_tokens_error::<Readable<Serial>>(
            &[Token::Str("0\u{0}00")],
            "Serial: character not a hex digit: \\0",
        );
    }

    #[test]
    fn readable_formats_escape_a_newline() {
        assert_de_tokens_error::<Readable<Serial>>(
            &[Token::Str("0\n00")],
            "Serial: character not a hex digit: \\n",
        );
    }

    #[test]
    fn readable_formats_run_the_callbacks() {
        assert_de_tokens_error::<Readable<Serial>>(
            &[Token::Str("0000")],
            "Serial: value rejected by not_all_zero: 0000",
        );
    }
}

/// Without the runtime's traits in scope: the private codec is gone, the
/// inherent API stays.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_bytes::*;
    use crate::*;

    #[test]
    fn codec_is_no_inherent_function_under_rt() {
        assert_no_associated_fn!(Uid, encode);
        assert_no_associated_fn!(Uid, decode);
    }

    #[test]
    fn constructors_stay_inherent() {
        let bytes = [
            1,
            2,
            3,
            4,
        ];
        assert_eq!(Uid::from_bytes(bytes).bytes(), &bytes);
    }
}
