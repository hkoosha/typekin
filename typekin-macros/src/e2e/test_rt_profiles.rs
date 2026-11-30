use typekin::rt::{
    Map,
    TryMap,
};

use crate::fx_rt_profiles::*;
use crate::*;

#[cfg(test)]
mod markers {
    use super::*;

    #[test]
    fn nominal_wrapper_is_nominal() {
        is_nominal::<EchoId>();
    }

    #[test]
    fn version_is_nominal() {
        is_nominal::<FormatVersion>();
    }

    #[test]
    fn limit_wrapper_is_limit() {
        is_limit::<Retries>();
    }

    #[test]
    fn limit_wrapper_without_rt_is_no_runtime_type() {
        assert_not_impl!(InlineRetries: typekin::rt::Typekin);
    }
}

#[cfg(test)]
mod map {
    use super::*;

    #[test]
    fn try_map_validates_the_result() {
        let retries = Retries::try_make(9).unwrap();
        assert_eq!(retries.try_map(|it| it + 1).map(|it| it.raw()), Ok(10));
        assert_eq!(retries.try_map(|it| it + 2).map(|it| it.raw()), Err(11));
    }

    #[test]
    fn try_map_rejects_with_the_named_error() {
        let attempts = Attempts::try_make(10).unwrap();
        let this = attempts.try_map(|it| it + 1);
        assert_eq!(this.unwrap_err(), AttemptsError::Invalid(11));
    }

    #[test]
    fn map_builds_a_valid_result() {
        let retries = Retries::try_make(2).unwrap();
        assert_eq!(retries.map(|it| it * 5).raw(), 10);
    }

    #[test]
    #[should_panic(expected = "Retries: map result not in 1..=10")]
    fn map_panics_with_the_map_message() {
        let retries = Retries::try_make(10).unwrap();
        let _ = retries.map(|it| it + 1);
    }

    #[test]
    fn nominal_has_no_map() {
        assert_not_impl!(EchoId: TryMap);
    }

    #[test]
    fn lax_map_stays_inline() {
        assert_not_impl!(LaxRetries: Map);
        let retries = LaxRetries::try_make(3).unwrap();
        assert_eq!(retries.map(|it| it + 1).raw(), 4);
        assert_eq!(retries.try_map(|it| it + 9).map(|it| it.raw()), Err(12));
    }

    #[test]
    fn panic_at_below_anything_has_no_panicking_map() {
        assert_not_impl!(CheckedRetries: Map);
        let retries = CheckedRetries::try_make(3).unwrap();
        assert_eq!(retries.try_map(|it| it + 1).map(|it| it.raw()), Ok(4));
    }
}

/// Without the runtime's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_profiles::*;
    use crate::*;

    #[test]
    fn map_is_no_inherent_method_under_rt() {
        assert_no_method!(Retries, map);
        assert_no_method!(Retries, try_map);
    }
}

#[cfg(test)]
mod from_str {
    use super::*;

    #[test]
    fn parse_accepts_a_valid_value() {
        let text = "7";
        let this = text.parse::<Retries>();
        assert!(this.is_ok(), "{text}");
        assert_eq!(this.unwrap().raw(), 7);
    }

    #[test]
    fn parse_rejects_a_value_outside_the_domain() {
        let text = "11";
        assert_eq!(text.parse::<Retries>(), Err(()), "{text}");
    }

    #[test]
    fn parse_rejects_text_that_is_no_number() {
        let text = "seven";
        assert_eq!(text.parse::<Retries>(), Err(()), "{text}");
    }

    #[test]
    fn parse_rejects_with_the_parse_error() {
        let text = "0";
        let this = text.parse::<Attempts>();
        assert_eq!(this.unwrap_err(), AttemptsParseError, "{text}");
    }
}
