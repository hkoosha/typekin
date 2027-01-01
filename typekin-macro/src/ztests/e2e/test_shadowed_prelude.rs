//! Generated code where caller items shadow the prelude: the fixture
//! compiling is the main assertion; these tests call generated functions
//! whose signatures name `Option`, `Result`, and `Iterator`.

use typekin::prelude::*;

use crate::fx_shadowed_prelude::shadowed::*;
use crate::fx_shadowed_prelude::shadowed_text::*;
use crate::*;

#[cfg(test)]
mod bitflag {
    use super::*;

    #[test]
    fn from_bits_rejects_unknown_bits() {
        let known = 0b01;
        let unknown = 0b100;

        assert_eq!(ModeValue::from_bits(known), Some(Mode::Fast.into_value()));
        assert_eq!(ModeValue::from_bits(unknown), None);
    }

    #[test]
    fn into_flag_finds_single_flags_only() {
        let single = Mode::Safe.into_value();
        let both = Mode::Fast.inserted(Mode::Safe);

        assert_eq!(single.into_flag(), Ok(Mode::Safe));
        assert_eq!(both.into_flag(), Err(both));
    }

    #[test]
    fn from_name_parses_flag_names() {
        let name = "Safe";

        assert_eq!(ModeValue::from_name(name), Some(Mode::Safe.into_value()));
        assert_eq!(ModeValue::from_name("Unknown"), None);
    }

    #[test]
    fn iter_known_flags_yields_set_flags() {
        let value = Mode::Fast.inserted(Mode::Safe);

        let flags = value.iter_known_flags().collect::<Vec<_>>();

        assert_eq!(
            flags,
            [
                Mode::Fast,
                Mode::Safe
            ]
        );
    }
}

#[cfg(test)]
mod integral {
    use super::*;

    #[test]
    fn try_make_reports_named_error() {
        let raw = 1001;

        let score = Score::try_make(raw);

        assert_eq!(score.err(), Some(ScoreError::Invalid(raw)));
    }

    #[test]
    fn literal_macro_constant_holds_its_value() {
        assert_eq!(FIVE.raw(), 5);
    }

    #[test]
    fn fallible_operator_returns_result() {
        let full = Gauge::try_make(1000).unwrap();
        let one = Gauge::try_make(1).unwrap();

        let sum = full + one;

        assert_eq!(sum.err(), Some(GaugeError::Invalid(1001)));
    }

    #[test]
    fn counter_next_fails_past_domain() {
        let last = Attempt::try_make(3).unwrap();

        let next = last.next();

        assert_eq!(next, Err(Some(4)));
    }
}

#[cfg(test)]
mod packed {
    use super::*;

    #[test]
    fn try_make_rejects_invalid_field() {
        let zero_small = 0;

        let header = Header::try_make(zero_small);

        assert!(header.is_err(), "{zero_small}");
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    fn try_make_reports_named_error() {
        let invalid = "Not A Slug".to_string();

        let slug = Slug::try_make(invalid);

        assert_eq!(slug.err(), Some(SlugError));
    }

    #[test]
    fn friend_converts_through_callback() {
        let headline = Headline("draft".to_string());

        let tag = Tag::of(headline);

        assert_eq!(tag.as_str(), "draft");
    }
}
