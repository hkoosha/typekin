use core::time::Duration;

use typekin::rt::prelude::*;

use crate::fx_rt_duration::*;
use crate::*;

#[cfg(test)]
mod base {
    use super::*;

    #[test]
    fn try_construct_validates_as_try_make_does() {
        let (whole, fraction) =
            (Duration::from_millis(250), Duration::from_micros(250_500));
        assert_eq!(
            Timeout::try_construct(whole).unwrap().count(),
            250,
            "{whole:?}"
        );
        assert_eq!(Timeout::try_construct(fraction).unwrap_err(), fraction);
    }

    #[test]
    fn try_construct_rejects_with_the_named_error() {
        let long = Duration::from_secs(25 * 3600);
        let this = Shift::try_construct(long);
        assert_eq!(this.unwrap_err(), ShiftError::Invalid(25));
    }

    #[test]
    fn raw_is_the_duration() {
        let timeout = Timeout::try_from_count(40).unwrap();
        assert_eq!(Typekin::raw(timeout), Duration::from_millis(40));
    }
}

#[cfg(test)]
mod counts {
    use super::*;

    #[test]
    fn count_reads_the_units() {
        let window = Window::try_from_count(42).unwrap();
        assert_eq!(UnitDuration::count(window), 42);
    }

    #[test]
    fn try_from_count_validates() {
        let (inside, outside) = (60, 61);
        assert!(
            <Window as UnitDuration>::try_from_count(inside).is_ok(),
            "{inside}"
        );
        assert_eq!(
            <Window as UnitDuration>::try_from_count(outside).unwrap_err(),
            outside
        );
    }

    #[test]
    fn try_from_count_rejects_with_the_count_error() {
        let count = 0;
        let this = <Shift as UnitDuration>::try_from_count(count);
        assert_eq!(this.unwrap_err(), ShiftCountError::Invalid(count));
    }
}

#[cfg(test)]
mod checked {
    use super::*;

    #[test]
    fn checked_add_validates_the_sum() {
        let (small, large) = (
            Timeout::try_from_count(100).unwrap(),
            Timeout::try_from_count(299_950).unwrap(),
        );
        assert_eq!(small.checked_add(small).unwrap().count(), 200);
        assert!(small.checked_add(large).is_none(), "past the domain");
    }

    #[test]
    fn checked_sub_rejects_an_empty_result() {
        let timeout = Timeout::try_from_count(100).unwrap();
        assert!(timeout.checked_sub(timeout).is_none(), "zero");
    }

    #[test]
    fn checked_mul_and_div_take_a_factor() {
        let timeout = Timeout::try_from_count(100).unwrap();
        let (factor, zero) = (3, 0);
        assert_eq!(timeout.checked_mul(factor).unwrap().count(), 300);
        assert_eq!(timeout.checked_div(factor).unwrap().count(), 33);
        assert!(timeout.checked_div(zero).is_none(), "division by zero");
    }

    #[test]
    fn checked_forms_exist_without_math_flags() {
        let window = Window::try_from_count(40).unwrap();
        assert_eq!(sum(window, window), None);
        assert_eq!(window.checked_div(2).unwrap().count(), 20);
    }

    #[test]
    fn operators_stay_generated() {
        let timeout = Timeout::try_from_count(100).unwrap();
        assert_eq!((timeout + timeout).count(), 200);
        assert_eq!((timeout * 2).count(), 200);
    }

    #[test]
    #[should_panic(expected = "Timeout: millis not in 1..=300_000")]
    fn operators_still_panic_on_an_invalid_result() {
        let timeout = Timeout::try_from_count(100).unwrap();
        let _ = timeout - timeout;
    }
}

#[cfg(test)]
mod messages {
    use super::*;

    #[test]
    fn value_message_names_the_unit() {
        assert_eq!(
            failure_value::<Timeout>(),
            "Timeout: millis not in 1..=300_000"
        );
    }
}

#[cfg(test)]
mod bounded {
    use super::*;
    use crate::fx_rt_int::span;

    #[test]
    fn publishes_the_domain_through_the_runtime() {
        let (min, max) = span::<Timeout>();
        assert_eq!(min, Duration::from_millis(1));
        assert_eq!(max, Duration::from_millis(300_000));
        assert_eq!(<Timeout as Bounded>::DOMAIN, "1..=300_000");
    }
}

/// Without the runtime's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_duration::*;
    use crate::*;

    #[test]
    fn checked_forms_are_no_inherent_methods_under_rt() {
        assert_no_method!(Timeout, checked_add);
        assert_no_method!(Timeout, checked_div);
    }

    #[test]
    fn constructors_stay_inherent() {
        let count = 7;
        let window = Window::try_from_count(count).unwrap();
        assert_eq!(window.count(), count);
    }
}
