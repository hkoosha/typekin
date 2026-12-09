use core::time::Duration;

use crate::fx_duration::*;
use crate::fx_messages::panic_message;
use crate::*;

#[cfg(test)]
mod units {
    use super::*;

    #[test]
    fn nanos_hold_every_count() {
        let count = u64::MAX;
        let built = Nanos::try_from_count(count).unwrap();
        assert_eq!(built.raw(), Duration::from_nanos(count), "{count}");
        assert_eq!(built.count(), count);
        assert_eq!(Nanos::try_make(built.raw()), Ok(built));
    }

    #[test]
    fn nanos_reject_a_duration_beyond_u64() {
        let duration = Duration::from_nanos(u64::MAX) + Duration::from_nanos(1);
        assert_eq!(Nanos::try_make(duration), Err(duration));
        assert_eq!(Nanos::try_make(Duration::MAX), Err(Duration::MAX));
    }

    #[test]
    fn nanos_hold_zero() {
        let built = Nanos::try_make(Duration::ZERO).unwrap();
        assert_eq!(built.count(), 0);
        assert_eq!(Nanos::try_from_count(0), Ok(built));
    }

    #[test]
    fn micros_hold_every_count() {
        let count = u64::MAX;
        let built = Micros::try_from_count(count).unwrap();
        assert_eq!(built.raw(), Duration::from_micros(count), "{count}");
        assert_eq!(built.count(), count);
        assert_eq!(Micros::try_make(built.raw()), Ok(built));
    }

    #[test]
    fn micros_reject_a_duration_beyond_u64() {
        let duration =
            Duration::from_micros(u64::MAX) + Duration::from_micros(1);
        assert_eq!(Micros::try_make(duration), Err(duration));
        assert_eq!(Micros::try_make(Duration::MAX), Err(Duration::MAX));
    }

    #[test]
    fn millis_hold_every_count() {
        let count = u64::MAX;
        let built = Millis::try_from_count(count).unwrap();
        assert_eq!(built.raw(), Duration::from_millis(count), "{count}");
        assert_eq!(built.count(), count);
        assert_eq!(Millis::try_make(built.raw()), Ok(built));
    }

    #[test]
    fn millis_reject_a_duration_beyond_u64() {
        let duration =
            Duration::from_millis(u64::MAX) + Duration::from_millis(1);
        assert_eq!(Millis::try_make(duration), Err(duration));
    }

    #[test]
    fn secs_hold_every_count() {
        let count = u64::MAX;
        let built = Secs::try_from_count(count).unwrap();
        assert_eq!(built.raw(), Duration::from_secs(count), "{count}");
        assert_eq!(built.count(), count);
        assert_eq!(Secs::try_make(built.raw()), Ok(built));
    }

    #[test]
    fn secs_hold_zero() {
        let built = Secs::try_from_count(0).unwrap();
        assert_eq!(built.raw(), Duration::ZERO);
    }

    #[test]
    fn mins_hold_the_most_a_duration_holds() {
        let count = u64::MAX / 60;
        let built = Mins::try_from_count(count).unwrap();
        assert_eq!(built.raw(), Duration::from_secs(count * 60), "{count}");
        assert_eq!(built.count(), count);
        assert_eq!(Mins::try_make(built.raw()), Ok(built));
    }

    #[test]
    fn mins_reject_a_count_a_duration_cannot_hold() {
        let count = u64::MAX / 60 + 1;
        assert_eq!(Mins::try_from_count(count), Err(count));
        assert_eq!(Mins::try_from_count(u64::MAX), Err(u64::MAX));
    }

    #[test]
    fn mins_reject_the_longest_duration_as_a_fraction() {
        let duration = Duration::from_secs(u64::MAX);
        assert_eq!(Mins::try_make(duration), Err(duration));
    }

    #[test]
    fn hours_hold_the_most_a_duration_holds() {
        let count = u64::MAX / 3_600;
        let built = Hours::try_from_count(count).unwrap();
        assert_eq!(built.raw(), Duration::from_secs(count * 3_600), "{count}");
        assert_eq!(built.count(), count);
        assert_eq!(Hours::try_make(built.raw()), Ok(built));
    }

    #[test]
    fn hours_reject_a_count_a_duration_cannot_hold() {
        let count = u64::MAX / 3_600 + 1;
        assert_eq!(Hours::try_from_count(count), Err(count));
        assert_eq!(Hours::try_from_count(u64::MAX), Err(u64::MAX));
    }

    #[test]
    fn hours_reject_the_longest_whole_seconds_as_a_fraction() {
        let duration = Duration::from_secs(u64::MAX);
        assert_eq!(Hours::try_make(duration), Err(duration));
    }

    #[test]
    fn hours_count_a_domain() {
        let duration = Duration::from_secs(8 * 3_600);
        let shift = Shift::try_make(duration).unwrap();
        assert_eq!(shift.count(), 8);
        assert_eq!(Shift::try_from_count(25), Err(25));
        assert_eq!(Shift::try_from_count(0), Err(0));
    }
}

#[cfg(test)]
mod whole {
    use super::*;

    #[test]
    fn rejects_a_fraction_of_a_milli() {
        let duration = Duration::from_micros(1_500);
        assert_eq!(Timeout::try_make(duration), Err(duration));
    }

    #[test]
    fn rejects_a_fraction_of_a_second() {
        let duration = Duration::new(1, 1);
        assert_eq!(Secs::try_make(duration), Err(duration));
    }

    #[test]
    fn rejects_a_fraction_of_a_minute() {
        let duration = Duration::from_secs(90);
        assert_eq!(Mins::try_make(duration), Err(duration));
    }

    #[test]
    fn rejects_a_fraction_of_a_micro() {
        let duration = Duration::from_nanos(1_001);
        assert_eq!(Micros::try_make(duration), Err(duration));
    }

    #[test]
    fn nanos_take_every_duration_up_to_u64() {
        let duration = Duration::new(3, 7);
        let built = Nanos::try_make(duration).unwrap();
        assert_eq!(built.count(), 3_000_000_007);
    }

    #[test]
    fn accepts_whole_millis_in_the_domain() {
        let duration = Duration::from_secs(2);
        let built = Timeout::try_make(duration).unwrap();
        assert_eq!(built.count(), 2_000);
        assert_eq!(built.raw(), duration);
    }

    #[test]
    fn rejects_whole_millis_outside_the_domain() {
        let duration = Duration::from_secs(301);
        assert_eq!(Timeout::try_make(duration), Err(duration));
        assert_eq!(Timeout::try_make(Duration::ZERO), Err(Duration::ZERO));
    }

    #[test]
    fn rejects_counts_outside_the_domain() {
        let count = 300_001;
        assert_eq!(Timeout::try_from_count(count), Err(count));
        assert_eq!(Timeout::try_from_count(0), Err(0));
    }

    #[test]
    fn domain_ends_are_valid() {
        let low = Timeout::try_from_count(1).unwrap();
        let high = Timeout::try_from_count(300_000).unwrap();
        assert_eq!(low.raw(), Duration::from_millis(1));
        assert_eq!(high.raw(), Duration::from_secs(300));
    }
}

#[cfg(test)]
mod access {
    use super::*;

    #[test]
    fn converts_into_its_duration() {
        let timeout = Timeout::try_from_count(500).unwrap();
        let duration: Duration = timeout.into();
        assert_eq!(duration, Duration::from_millis(500));
        assert_eq!(timeout.raw(), duration);
    }

    #[test]
    fn has_the_layout_of_a_duration() {
        assert_eq!(size_of::<Timeout>(), size_of::<Duration>());
        assert_eq!(align_of::<Timeout>(), align_of::<Duration>());
    }

    #[test]
    fn derives_the_value_traits() {
        accepts_copy_clone::<Timeout>();
        accepts_ord::<Timeout>();
        accepts_eq::<Timeout>();
        accepts_hash::<Timeout>();
        accepts_debug::<Timeout>();
    }

    #[test]
    fn debug_writes_the_duration() {
        let timeout = Timeout::try_from_count(1_500).unwrap();
        assert_eq!(format!("{timeout:?}"), "Timeout(1.5s)");
    }

    #[test]
    fn orders_by_duration() {
        let short = Timeout::try_from_count(1).unwrap();
        let long = Timeout::try_from_count(2).unwrap();
        assert!(short < long);
        assert_eq!(short.max(long), long);
    }

    #[test]
    fn constants_match_as_patterns() {
        const ONE: Timeout = timeout!(1);
        let value = Timeout::try_from_count(1).unwrap();
        assert!(matches!(value, ONE));
    }

    #[test]
    fn hide_in_none_keeps_the_type_in_place() {
        let visible = Visible::try_from_count(3).unwrap();
        assert_eq!(visible.raw(), Duration::from_secs(3));
    }

    #[test]
    fn absent_without_flags() {
        assert_not_impl!(Millis: core::ops::Add<Millis>);
        assert_not_impl!(Millis: core::ops::Mul<u64>);
        assert_not_impl!(Millis: core::str::FromStr);
        assert_not_impl!(Millis: core::fmt::Display);
        assert_not_impl!(Millis: serde::Serialize);
        assert_no_method!(Millis, checked_add);
        assert_no_associated_fn!(Millis, of);
    }

    #[test]
    fn rel_is_absent_without_a_rel_friend() {
        assert_not_impl!(Expiry: PartialEq<Duration>);
        assert_not_impl!(Duration: PartialEq<Expiry>);
    }
}

#[cfg(test)]
mod konst {
    use super::*;

    #[test]
    fn value_functions_are_const() {
        const BUILT: Result<Timeout, u64> = Timeout::try_from_count(5);
        const MADE: Result<Timeout, Duration> =
            Timeout::try_make(Duration::from_millis(5));
        const COUNT: u64 = timeout!(5).count();
        const DURATION: Duration = timeout!(5).raw();
        const SUM: Option<Timeout> = timeout!(5).checked_add(timeout!(6));
        const CLAMPED: Timeout = Timeout::from_count_clamped(0);
        assert_eq!(BUILT, Ok(timeout!(5)));
        assert_eq!(MADE, Ok(timeout!(5)));
        assert_eq!(COUNT, 5);
        assert_eq!(DURATION, Duration::from_millis(5));
        assert_eq!(SUM, Some(timeout!(11)));
        assert_eq!(CLAMPED, timeout!(1));
    }

    #[test]
    fn nightly_makes_traits_const() {
        const SUM: Tick = tick!(1) + tick!(2);
        const DURATION: Duration = <Duration as From<Tick>>::from(tick!(3));
        const FRIEND: Tick = Tick::of(Duration::from_millis(4));
        assert_eq!(SUM, tick!(3));
        assert_eq!(DURATION, Duration::from_millis(3));
        assert_eq!(FRIEND.count(), 4);
    }

    #[test]
    fn none_still_validates() {
        let lazy = Lazy::try_from_count(2).unwrap();
        assert_eq!(lazy.count(), 2);
        assert_eq!(Lazy::try_from_count(0), Err(0));
    }
}

#[cfg(test)]
mod literal {
    use super::*;

    #[test]
    fn builds_a_checked_count() {
        let built = timeout!(500);
        assert_eq!(Ok(built), Timeout::try_from_count(500));
    }

    #[test]
    fn builds_in_an_inline_const() {
        let built = timeout!(const 500);
        assert_eq!(built.count(), 500);
    }

    #[test]
    fn takes_its_lit_name() {
        let built = digit_secs!(9);
        assert_eq!(built.raw(), Duration::from_secs(9));
    }
}

#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn invalid_count_appends_the_count() {
        let count = 500_000;
        let error = Deadline::try_from_count(count).unwrap_err();
        assert_eq!(error, DeadlineCountError::Invalid(count));
        assert_eq!(error.message(), "Deadline: millis not in 1..=300_000");
        assert_eq!(
            error.to_string(),
            "Deadline: millis not in 1..=300_000: 500000",
            "{count}",
        );
    }

    #[test]
    fn invalid_duration_appends_its_count() {
        let duration = Duration::from_secs(500);
        let error = Deadline::try_make(duration).unwrap_err();
        assert_eq!(error, DeadlineError::Invalid(500_000));
        assert_eq!(
            error.to_string(),
            "Deadline: millis not in 1..=300_000: 500000",
        );
    }

    #[test]
    fn fraction_appends_the_duration() {
        let duration = Duration::from_micros(1_500);
        let error = Deadline::try_make(duration).unwrap_err();
        assert_eq!(error, DeadlineError::NotWhole(duration));
        assert_eq!(
            error.message(),
            "Deadline: duration not a whole number of millis",
        );
        assert_eq!(
            error.to_string(),
            "Deadline: duration not a whole number of millis: 1.5ms",
        );
    }

    #[test]
    fn beyond_u64_appends_the_duration() {
        let duration = Duration::from_secs(u64::MAX);
        let error = Deadline::try_make(duration).unwrap_err();
        assert_eq!(error, DeadlineError::TooLong(duration));
        assert_eq!(
            error.to_string(),
            format!(
                "Deadline: duration longer than u64::MAX millis: {duration:?}"
            ),
        );
    }

    #[test]
    fn variants_follow_the_configuration() {
        let fraction = Duration::new(1, 1);
        let error = WholeSecs::try_make(fraction).unwrap_err();
        assert_eq!(error, WholeSecsError::NotWhole(fraction));
        assert_eq!(size_of::<WholeSecsError>(), size_of::<Duration>());
        let error = Exact::try_make(Duration::MAX).unwrap_err();
        assert_eq!(error, ExactError::TooLong(Duration::MAX));
        assert_eq!(size_of::<ExactError>(), size_of::<Duration>());
    }

    #[test]
    fn results_keep_their_size_with_a_domain() {
        assert_eq!(
            size_of::<Result<Deadline, DeadlineError>>(),
            size_of::<Result<Deadline, Duration>>(),
        );
        assert_eq!(
            size_of::<Result<Deadline, DeadlineCountError>>(),
            size_of::<Result<Deadline, u64>>(),
        );
    }

    #[test]
    fn results_keep_their_size_with_fractions_only() {
        assert_eq!(
            size_of::<Result<WholeSecs, WholeSecsError>>(),
            size_of::<Result<WholeSecs, Duration>>(),
        );
        assert_eq!(
            size_of::<Result<WholeSecs, WholeSecsCountError>>(),
            size_of::<Result<WholeSecs, u64>>(),
        );
    }

    #[test]
    fn results_keep_their_size_with_overflow_only() {
        assert_eq!(
            size_of::<Result<Exact, ExactError>>(),
            size_of::<Result<Exact, Duration>>(),
        );
        assert_eq!(
            size_of::<Result<Exact, ExactCountError>>(),
            size_of::<Result<Exact, u64>>(),
        );
    }

    #[test]
    fn count_error_without_validation_is_uninhabited() {
        assert_eq!(size_of::<WholeSecsCountError>(), 0);
        let count = u64::MAX;
        let built: Result<WholeSecs, WholeSecsCountError> =
            WholeSecs::try_from_count(count);
        assert!(built.is_ok(), "{count}");
    }

    #[test]
    fn count_error_is_an_error() {
        let error = Deadline::try_from_count(0).unwrap_err();
        assert_eq!(error.message(), "Deadline: millis not in 1..=300_000");
        let error: &dyn core::error::Error = &error;
        assert_eq!(error.to_string(), "Deadline: millis not in 1..=300_000: 0");
    }

    #[test]
    fn error_is_an_error() {
        let error = Deadline::try_make(Duration::ZERO).unwrap_err();
        let error: &dyn core::error::Error = &error;
        assert_eq!(error.to_string(), "Deadline: millis not in 1..=300_000: 0");
    }

    #[test]
    fn parse_error_names_the_syntax_and_the_domain() {
        let parsed = "0".parse::<Deadline>();
        let error = parsed.unwrap_err();
        assert_eq!(
            error.message(),
            "Deadline: text not a u64 or millis not in 1..=300_000",
        );
        assert_eq!(size_of::<DeadlineParseError>(), 0);
    }

    #[test]
    fn noun_words_the_ingress_message() {
        let count = 0;
        let error = Expiry::try_from_count(count).unwrap_err();
        assert_eq!(error.to_string(), "expiry not in 1..=86_400: 0", "{count}");
    }

    #[test]
    fn noun_replaces_the_type_in_other_messages() {
        let duration = Duration::from_millis(1_500);
        let error = Expiry::try_make(duration).unwrap_err();
        assert_eq!(
            error.to_string(),
            "expiry: duration not a whole number of secs: 1.5s",
        );
    }

    #[test]
    fn message_replaces_the_ingress_static_part() {
        let count = 61;
        let error = Pause::try_from_count(count).unwrap_err();
        assert_eq!(error.message(), "a pause must be 1 to 60 seconds");
        assert_eq!(
            error.to_string(),
            "a pause must be 1 to 60 seconds: 61",
            "{count}",
        );
    }

    #[test]
    fn message_replaces_the_fraction_rejection() {
        let duration = Duration::from_millis(1_500);
        let error = Pause::try_make(duration).unwrap_err();
        assert_eq!(
            error.to_string(),
            "a pause must be 1 to 60 seconds: 1.5s",
            "{duration:?}",
        );
    }

    #[test]
    fn friend_panics_on_a_fraction() {
        let duration = Duration::from_micros(1_500);
        let message = panic_message(|| {
            let _ = Timeout::of(duration);
        });
        assert_eq!(message, "Timeout: duration not a whole number of millis");
    }

    #[test]
    fn friend_panics_outside_the_domain() {
        let duration = Duration::from_secs(301);
        let message = panic_message(|| {
            let _ = Timeout::of(duration);
        });
        assert_eq!(message, "Timeout: millis not in 1..=300_000");
    }

    #[test]
    fn friend_panic_takes_the_noun() {
        let duration = Duration::ZERO;
        let message = panic_message(|| {
            let _ = Expiry::of(duration);
        });
        assert_eq!(message, "expiry not in 1..=86_400");
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    fn parses_a_count() {
        let parsed = "500".parse::<Timeout>();
        assert_eq!(parsed, Ok(timeout!(500)));
    }

    #[test]
    fn rejects_a_suffix() {
        let parsed = "500ms".parse::<Timeout>();
        assert_eq!(parsed, Err(()));
    }

    #[test]
    fn rejects_a_count_outside_the_domain() {
        let parsed = "0".parse::<Timeout>();
        assert_eq!(parsed, Err(()));
    }

    #[test]
    fn displays_the_count() {
        let timeout = timeout!(1_500);
        assert_eq!(timeout.to_string(), "1500");
        assert_eq!(timeout.to_string().parse::<Timeout>(), Ok(timeout));
    }
}

#[cfg(test)]
mod serialization {
    use serde_test::{
        Token,
        assert_de_tokens_error,
        assert_ser_tokens_error,
        assert_tokens,
    };

    use super::*;

    #[test]
    fn round_trips_the_count() {
        assert_tokens(&timeout!(500), &[Token::U64(500)]);
    }

    #[test]
    fn rejects_a_count_outside_the_domain() {
        assert_de_tokens_error::<Timeout>(
            &[Token::U64(500_000)],
            "Timeout: millis not in 1..=300_000: 500000",
        );
    }

    #[test]
    fn module_round_trips_a_plain_duration() {
        let plain = PlainTimeout(Duration::from_millis(500));
        assert_tokens(&plain, &[Token::U64(500)]);
    }

    #[test]
    fn module_rejects_serializing_a_fraction() {
        let plain = PlainTimeout(Duration::from_micros(1_500));
        assert_ser_tokens_error(
            &plain,
            &[],
            "Timeout: duration not a whole number of millis: 1.5ms",
        );
    }

    #[test]
    fn module_rejects_serializing_outside_the_domain() {
        let plain = PlainTimeout(Duration::from_secs(500));
        assert_ser_tokens_error(
            &plain,
            &[],
            "Timeout: millis not in 1..=300_000: 500000",
        );
    }

    #[test]
    fn module_rejects_deserializing_outside_the_domain() {
        assert_de_tokens_error::<PlainTimeout>(
            &[Token::U64(0)],
            "Timeout: millis not in 1..=300_000: 0",
        );
    }

    #[test]
    fn option_module_round_trips_some() {
        let maybe = MaybeTimeout(Some(Duration::from_millis(500)));
        assert_tokens(
            &maybe,
            &[
                Token::Some,
                Token::U64(500),
            ],
        );
    }

    #[test]
    fn option_module_round_trips_none() {
        let maybe = MaybeTimeout(None);
        assert_tokens(&maybe, &[Token::None]);
    }

    #[test]
    fn option_module_rejects_serializing_a_fraction() {
        let maybe = MaybeTimeout(Some(Duration::from_micros(1_500)));
        assert_ser_tokens_error(
            &maybe,
            &[],
            "Timeout: duration not a whole number of millis: 1.5ms",
        );
    }

    #[test]
    fn option_module_rejects_deserializing_outside_the_domain() {
        assert_de_tokens_error::<MaybeTimeout>(
            &[
                Token::Some,
                Token::U64(300_001),
            ],
            "Timeout: millis not in 1..=300_000: 300001",
        );
    }

    #[test]
    fn module_beside_an_unhidden_type() {
        let plain = PlainVisible(Duration::from_secs(7));
        serde_test::assert_ser_tokens(&plain, &[Token::U64(7)]);
    }
}

#[cfg(test)]
mod arithmetic {
    use super::*;

    #[test]
    fn adds_counts() {
        let mut sum = timeout!(200) + timeout!(300);
        assert_eq!(sum, timeout!(500));
        sum += timeout!(1);
        assert_eq!(sum, timeout!(501));
    }

    #[test]
    fn subtracts_counts() {
        let mut difference = timeout!(500) - timeout!(200);
        assert_eq!(difference, timeout!(300));
        difference -= timeout!(100);
        assert_eq!(difference, timeout!(200));
    }

    #[test]
    fn multiplies_by_a_factor() {
        let factor = 3;
        let mut product = timeout!(200) * factor;
        assert_eq!(product, timeout!(600), "{factor}");
        product *= 2;
        assert_eq!(product, timeout!(1_200));
    }

    #[test]
    fn divides_by_a_factor() {
        let factor = 4;
        let mut quotient = timeout!(1_000) / factor;
        assert_eq!(quotient, timeout!(250), "{factor}");
        quotient /= 5;
        assert_eq!(quotient, timeout!(50));
    }

    #[test]
    fn panics_outside_the_domain() {
        let message = panic_message(|| {
            let _ = timeout!(300_000) + timeout!(1);
        });
        assert_eq!(message, "Timeout: millis not in 1..=300_000");
    }

    #[test]
    fn panics_on_overflow() {
        let max = Elapsed::try_from_count(u64::MAX).unwrap();
        let one = Elapsed::try_from_count(1).unwrap();
        let message = panic_message(|| {
            let _ = max + one;
        });
        assert_eq!(message, "Elapsed: arithmetic overflow");
    }

    #[test]
    fn panics_on_underflow() {
        let zero = Elapsed::try_from_count(0).unwrap();
        let one = Elapsed::try_from_count(1).unwrap();
        let message = panic_message(|| {
            let _ = zero - one;
        });
        assert_eq!(message, "Elapsed: arithmetic overflow");
    }

    #[test]
    fn panics_on_division_by_zero() {
        let one = Elapsed::try_from_count(1).unwrap();
        let message = panic_message(|| {
            let _ = one / 0;
        });
        assert_eq!(
            message,
            "Elapsed: operation has no result (overflow or division by zero)",
        );
    }

    #[test]
    fn checked_forms_return_none_outside_the_domain() {
        assert_eq!(timeout!(300_000).checked_add(timeout!(1)), None);
        assert_eq!(timeout!(1).checked_sub(timeout!(1)), None);
        assert_eq!(timeout!(200_000).checked_mul(2), None);
        assert_eq!(timeout!(1).checked_div(2), None);
    }

    #[test]
    fn checked_forms_return_none_without_a_result() {
        let max = Elapsed::try_from_count(u64::MAX).unwrap();
        let zero = Elapsed::try_from_count(0).unwrap();
        let one = Elapsed::try_from_count(1).unwrap();
        assert_eq!(max.checked_add(one), None);
        assert_eq!(zero.checked_sub(one), None);
        assert_eq!(max.checked_mul(2), None);
        assert_eq!(one.checked_div(0), None);
    }

    #[test]
    fn checked_forms_return_the_result() {
        assert_eq!(timeout!(1).checked_add(timeout!(2)), Some(timeout!(3)));
        assert_eq!(timeout!(3).checked_sub(timeout!(2)), Some(timeout!(1)));
        assert_eq!(timeout!(3).checked_mul(2), Some(timeout!(6)));
        assert_eq!(timeout!(6).checked_div(2), Some(timeout!(3)));
    }
}

#[cfg(test)]
mod friends {
    use super::*;

    #[test]
    fn builds_from_a_duration() {
        let duration = Duration::from_millis(750);
        let built = Timeout::of(duration);
        assert_eq!(built.raw(), duration);
    }

    #[test]
    fn builds_from_another_duration_type() {
        let secs = Secs::try_from_count(2).unwrap();
        let built = Timeout::of(secs);
        assert_eq!(built.count(), 2_000);
    }

    #[test]
    fn try_of_builds_from_a_duration() {
        let duration = Duration::from_millis(750);
        let built = Timeout::try_of(duration);
        assert_eq!(built.map(Timeout::raw), Ok(duration));
    }

    #[test]
    fn try_of_reports_a_duration_outside_the_domain() {
        let duration = Duration::from_secs(301);
        let built = Timeout::try_of(duration);
        assert_eq!(built.unwrap_err(), duration);
    }

    #[test]
    fn compares_with_a_duration() {
        let timeout = timeout!(500);
        let same = Duration::from_millis(500);
        let longer = Duration::from_millis(501);
        assert!(timeout == same);
        assert!(timeout != longer);
        assert!(timeout < longer);
        assert!(timeout >= same);
    }

    #[test]
    fn a_duration_compares_on_the_left() {
        let timeout = timeout!(500);
        let same = Duration::from_millis(500);
        let shorter = Duration::from_millis(499);
        assert!(same == timeout);
        assert!(shorter != timeout);
        assert!(shorter < timeout);
        assert!(same <= timeout);
    }
}

#[cfg(test)]
mod bounds {
    use super::*;

    #[test]
    fn constants_publish_the_domain() {
        let (min, max) = (Timeout::MIN, Timeout::MAX);
        assert_eq!(min.raw(), Duration::from_millis(1));
        assert_eq!(max.raw(), Duration::from_millis(300_000));
        assert_eq!(Timeout::DOMAIN, "1..=300_000");
    }

    #[test]
    fn constants_are_durations_of_the_unit() {
        let (min, max) = (Shift::MIN, Shift::MAX);
        assert_eq!(min.raw(), Duration::from_secs(3_600));
        assert_eq!(max.raw(), Duration::from_secs(24 * 3_600));
        assert_eq!(Shift::DOMAIN, "1..=24");
    }

    #[test]
    fn constants_are_the_outer_ends_of_a_holed_domain() {
        let (min, max) = (Gapped::MIN, Gapped::MAX);
        assert_eq!(min.count(), 1);
        assert_eq!(max.count(), 30);
    }

    #[test]
    fn clamping_raises_a_count_below_the_domain() {
        let below = 0;
        let clamped = Timeout::from_count_clamped(below);
        assert_eq!(clamped, Timeout::MIN, "{below}");
    }

    #[test]
    fn clamping_keeps_a_count_inside_the_domain() {
        let inside = 250;
        let clamped = Timeout::from_count_clamped(inside);
        assert_eq!(clamped.count(), inside);
    }

    #[test]
    fn clamping_lowers_a_count_above_the_domain() {
        let above = 400_000;
        let clamped = Timeout::from_count_clamped(above);
        assert_eq!(clamped, Timeout::MAX, "{above}");
    }

    #[test]
    fn clamping_without_a_domain_keeps_every_count() {
        let count = u64::MAX;
        let clamped = Nanos::from_count_clamped(count);
        assert_eq!(clamped.count(), count);
    }

    #[test]
    fn clamping_without_a_domain_caps_what_a_duration_holds() {
        let count = u64::MAX;
        let clamped = Mins::from_count_clamped(count);
        assert_eq!(clamped.count(), u64::MAX / 60, "{count}");
    }

    #[test]
    fn clamping_works_without_konst() {
        let below = 0;
        let clamped = Lazy::from_count_clamped(below);
        assert_eq!(clamped, Lazy::MIN, "{below}");
    }
}

#[cfg(test)]
// The absence checks name constants (`MIN`) where a function would go.
#[allow(non_snake_case)]
mod bounds_absence {
    use super::*;
    use crate::assert_no_associated_fn;

    #[test]
    fn no_domain_publishes_no_constants() {
        assert_no_associated_fn!(Secs, MIN);
        assert_no_associated_fn!(Secs, MAX);
        assert_no_associated_fn!(Secs, DOMAIN);
    }

    #[test]
    fn the_implicit_bound_publishes_no_constants() {
        assert_no_associated_fn!(Mins, MIN);
        assert_no_associated_fn!(Mins, MAX);
        assert_no_associated_fn!(Mins, DOMAIN);
    }

    #[test]
    fn without_domain_consts_publishes_none() {
        assert_no_associated_fn!(DigitSecs, MIN);
        assert_no_associated_fn!(DigitSecs, MAX);
        assert_no_associated_fn!(DigitSecs, DOMAIN);
    }

    #[test]
    fn a_holed_domain_has_no_clamping() {
        assert_no_associated_fn!(Gapped, from_count_clamped);
    }
}
