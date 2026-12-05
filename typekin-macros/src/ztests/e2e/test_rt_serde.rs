use serde_test::{
    Compact,
    Configure,
    Readable,
    Token,
    assert_de_tokens_error,
    assert_tokens,
};

use crate::fx_rt_serde::*;

#[cfg(test)]
mod raw {
    use super::*;

    #[test]
    fn integer_round_trips_as_its_raw_value() {
        let port = Port::try_make(80).unwrap();
        assert_tokens(&port, &[Token::U16(80)]);
    }

    #[test]
    fn integer_rejects_with_the_value_message() {
        assert_de_tokens_error::<Port>(
            &[Token::U16(0)],
            "Port: value not in 1..=1023: 0",
        );
    }

    #[test]
    fn float_rejects_with_the_value_message() {
        assert_de_tokens_error::<Ratio>(
            &[Token::F64(1.5)],
            "Ratio: value not in 0.0..=1.0: 1.5",
        );
    }

    #[test]
    fn record_rejects_unclaimed_bits() {
        assert_de_tokens_error::<Pair>(
            &[Token::U8(0b100)],
            "Pair: value has unclaimed bits set or an invalid field: 4",
        );
    }
}

#[cfg(test)]
mod count {
    use super::*;

    #[test]
    fn duration_round_trips_as_its_count() {
        let window = Window::try_from_count(30).unwrap();
        assert_tokens(&window, &[Token::U64(30)]);
    }

    #[test]
    fn duration_rejects_with_the_count() {
        assert_de_tokens_error::<Window>(
            &[Token::U64(61)],
            "Window: secs not in 1..=60: 61",
        );
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    fn text_round_trips_as_str() {
        let code = Code::try_from_str("ab").unwrap();
        assert_tokens(&code, &[Token::Str("ab")]);
    }
}

#[cfg(test)]
mod hex {
    use super::*;

    #[test]
    fn bytes_round_trip_as_a_tuple_in_compact_formats() {
        let tag = Tag::try_from_bytes([
            1,
            2,
        ])
        .unwrap();
        assert_tokens(
            &tag.compact(),
            &[
                Token::Tuple { len: 2 },
                Token::U8(1),
                Token::U8(2),
                Token::TupleEnd,
            ],
        );
    }

    #[test]
    fn bytes_reject_the_length_of_the_text() {
        assert_de_tokens_error::<Readable<Tag>>(
            &[Token::Str("0a0")],
            "Tag: text not 4 hex digits: 3",
        );
    }

    #[test]
    fn bytes_read_without_text_run_the_callbacks() {
        assert_de_tokens_error::<Compact<Tag>>(
            &[
                Token::Tuple { len: 2 },
                Token::U8(0),
                Token::U8(0),
                Token::TupleEnd,
            ],
            "Tag: value rejected by not_zero: 0000",
        );
    }
}

#[cfg(test)]
mod flags {
    use super::*;

    #[test]
    fn enum_writes_its_value_in_every_format() {
        assert_tokens(&Mode::Write.readable(), &[Token::U8(2)]);
    }

    #[test]
    fn enum_rejects_an_undeclared_value() {
        assert_de_tokens_error::<Compact<Mode>>(
            &[Token::U8(3)],
            "raw value is not a declared flag: 3",
        );
    }

    #[test]
    fn value_revalidates_its_bits() {
        assert_de_tokens_error::<Compact<ModeValue>>(
            &[Token::U8(4)],
            "ModeValue: value not in 0..=3: 4",
        );
    }
}
