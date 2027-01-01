use std::net::SocketAddr;

use serde_test::{
    Token,
    assert_de_tokens_error,
};
use typekin::prelude::*;

use crate::fx_messages::panic_message;
use crate::fx_parsed::*;
use crate::*;

/// `parsed()` parses the validated text again.
#[cfg(test)]
mod round_trip {
    use super::*;

    #[test]
    fn parsed_returns_the_value() {
        let text = "127.0.0.1:8080";

        let bind = BindAddress::try_from_str(text).unwrap();
        let address: SocketAddr = bind.parsed();

        assert_eq!(address, text.parse::<SocketAddr>().unwrap());
        assert_eq!(bind.as_str(), text);
    }

    #[test]
    fn parsed_of_a_type_without_debug() {
        let text = "42";

        let even = EvenText::try_from_str(text).unwrap();

        assert_eq!(even.parsed().0, 42);
    }

    #[test]
    fn layout_stays_a_string() {
        assert_eq!(size_of::<BindAddress>(), size_of::<String>());
    }
}

/// Validation: `parsed`, the constraints, and the callbacks.
#[cfg(test)]
mod validation {
    use super::*;

    #[test]
    fn static_text_runs_the_parser_under_konst_false() {
        let port = Port::try_make("8080").unwrap();
        assert_eq!(port.parsed(), 8080);
        assert!(Port::try_make("http").is_err());
    }

    #[test]
    fn rejects_unparsable_text_with_the_parse_error() {
        let text = "localhost";

        let error = BindAddress::try_from_str(text).unwrap_err();

        assert!(matches!(error, BindAddressError::Parse(_)), "{text}");
        assert_eq!(error.message(), "BindAddress: text not a SocketAddr");
        assert_eq!(
            error.to_string(),
            "BindAddress: text not a SocketAddr: invalid socket address \
            syntax",
        );
    }

    #[test]
    fn callback_runs_after_parsing() {
        let text = "127.0.0.1:0";

        let error = BindAddress::try_from_str(text).unwrap_err();

        assert!(matches!(error, BindAddressError::NonzeroPort), "{text}");
        assert_eq!(
            error.to_string(),
            "BindAddress: value rejected by nonzero_port"
        );
    }

    #[test]
    fn constraints_run_before_parsing() {
        let text = "+1";

        let rejected = Octet::try_from_str(text);
        let parsed = text.parse::<u8>();

        assert!(parsed.is_ok(), "{text}");
        assert_eq!(rejected, Err(()), "{text}");
    }

    #[test]
    fn parsing_rejects_what_the_constraints_admit() {
        let text = "256";

        let rejected = Octet::try_from_str(text);

        assert_eq!(rejected, Err(()), "{text}");
    }

    #[test]
    fn vowel_takes_an() {
        let text = "7";

        let error = EvenText::try_from_str(text).unwrap_err();

        assert_eq!(
            error.to_string(),
            "EvenText: text not an Even: odd or no number"
        );
    }

    #[test]
    fn debug_writes_the_parse_error_by_display() {
        let text = "7";

        let error = EvenText::try_from_str(text).unwrap_err();

        assert_eq!(format!("{error:?}"), "Parse(odd or no number)");
    }

    #[test]
    fn mutation_revalidates() {
        let bind = BindAddress::try_from_str("127.0.0.1:8080").unwrap();

        let error = bind.try_push('x').unwrap_err();

        assert!(matches!(error, BindAddressError::Parse(_)));
    }
}

/// Serde appends the parse error.
#[cfg(test)]
mod serde {
    use super::*;

    #[test]
    fn rejection_ends_in_the_parse_error() {
        assert_de_tokens_error::<BindAddress>(
            &[Token::Str("localhost")],
            "BindAddress: text not a SocketAddr: invalid socket address syntax",
        );
    }

    #[test]
    fn unit_error_rejection_ends_in_the_parse_error() {
        assert_de_tokens_error::<Octet>(
            &[Token::Str("300")],
            "Octet: text not a u8: number too large to fit in target type",
        );
    }
}

/// Panics keep the static part.
#[cfg(test)]
mod panics {
    use super::*;

    #[test]
    fn of_panics_without_the_parse_error() {
        let endpoint = Endpoint::try_from_str("localhost").unwrap();

        let panic = panic_message(|| {
            let _ = BindAddress::of(endpoint);
        });

        assert_eq!(
            panic,
            "BindAddress: friend value not a SocketAddr or rejected by \
            nonzero_port",
        );
    }

    #[test]
    fn of_builds_a_valid_value() {
        let endpoint = Endpoint::try_from_str("[::1]:443").unwrap();

        let bind = BindAddress::of(endpoint);

        assert_eq!(bind.as_str(), "[::1]:443");
    }

    #[test]
    fn try_of_reports_the_parse_error() {
        let text = "localhost";
        let endpoint = Endpoint::try_from_str(text).unwrap();

        let bind = BindAddress::try_of(endpoint);

        let error = bind.unwrap_err();
        assert!(matches!(error, BindAddressError::Parse(_)), "{text}");
    }

    #[test]
    fn try_of_reports_the_callback() {
        let text = "[::1]:0";
        let endpoint = Endpoint::try_from_str(text).unwrap();

        let bind = BindAddress::try_of(endpoint);

        let error = bind.unwrap_err();
        assert!(matches!(error, BindAddressError::NonzeroPort), "{text}");
    }

    #[test]
    #[should_panic(expected = "Count: default value not a u8")]
    fn default_or_panic_panics_when_the_empty_text_does_not_parse() {
        let _ = Count::default();
    }
}

#[cfg(all(test, not(feature = "nightly")))]
mod stable {
    use super::*;

    #[test]
    fn default_konst_runs_the_parser() {
        let (valid, invalid) = ("7", "seven");

        let parsed = DefaultKonst::try_from_str(valid);

        assert_eq!(parsed.map(|it| it.parsed()), Ok(7), "{valid}");
        assert!(DefaultKonst::try_from_str(invalid).is_err(), "{invalid}");
    }
}
