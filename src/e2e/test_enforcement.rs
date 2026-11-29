//! `enforcement`: who checks a failure that panics, and when. Tests build
//! with debug assertions and overflow checks; the assembly cases show what
//! `lax` leaves in release builds.

use crate::fx_enforcement::*;
use crate::*;

#[cfg(test)]
mod strict {
    use core::iter::Step;

    use super::*;

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn overflow_fails_first() {
        let max = StrictInt::make(i32::MAX);

        let _ = max + StrictInt::make(1);
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn division_by_zero_fails_first() {
        let zero = StrictInt::make(0);

        let _ = StrictInt::make(1) / zero;
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn min_divided_by_minus_one_fails_first() {
        let min = StrictInt::make(i32::MIN);

        let _ = min / StrictInt::make(-1);
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn min_remainder_by_minus_one_fails_first() {
        let min = StrictInt::make(i32::MIN);

        let _ = min % StrictInt::make(-1);
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn shift_past_the_width_fails_first() {
        let amount = 32usize;

        let _ = StrictInt::make(1) << amount;
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn negating_min_fails_first() {
        let min = StrictInt::make(i32::MIN);

        let _ = -min;
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn ilog2_of_zero_fails_first() {
        let zero = StrictInt::make(0);

        let _ = zero.ilog2();
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn pow_overflow_fails_first() {
        let two = StrictInt::make(2);

        let _ = two.pow(31);
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn strict_forwards_fail_with_typekin_message() {
        let max = StrictInt::make(i32::MAX);

        let _ = max.strict_add(StrictInt::make(1));
    }

    #[test]
    #[should_panic(expected = "StrictInt: operation has no result")]
    fn step_forward_fails_first() {
        let max = StrictInt::make(i32::MAX);

        let _ = Step::forward(max, 1);
    }

    #[test]
    fn valid_operations_keep_their_results() {
        let lhs = StrictInt::make(-7);
        let rhs = StrictInt::make(2);

        assert_eq!((lhs + rhs).raw(), -5, "{lhs:?} + {rhs:?}");
        assert_eq!((lhs / rhs).raw(), -3, "{lhs:?} / {rhs:?}");
        assert_eq!((lhs % rhs).raw(), -1, "{lhs:?} % {rhs:?}");
        assert_eq!((-lhs).raw(), 7, "-{lhs:?}");
        assert_eq!(rhs.pow(3).raw(), 8, "{rhs:?}.pow(3)");
    }

    #[test]
    #[should_panic(expected = "StrictPhase: operation has no result")]
    fn wrapping_division_by_zero_fails_first() {
        let zero = StrictPhase::make(0);

        let _ = StrictPhase::make(1) / zero;
    }

    #[test]
    fn wrapping_overflow_still_wraps() {
        let max = StrictPhase::make(u8::MAX);

        let sum = max + StrictPhase::make(1);

        assert_eq!(sum.raw(), 0, "{max:?} + 1");
    }

    #[test]
    #[should_panic(expected = "StrictGauge: operation has no result")]
    fn overflow_left_to_panic_fails_first() {
        let max = StrictGauge::make(i8::MAX);

        let _ = max + StrictGauge::make(1);
    }

    #[test]
    fn reported_division_by_zero_stays_reported() {
        let zero = StrictGauge::make(0);

        let quotient = StrictGauge::make(1) / zero;

        assert_eq!(quotient.map(StrictGauge::raw), Err(None));
    }

    #[test]
    fn beside_nothing_every_failure_is_reported() {
        let max = StrictTally::make(u8::MAX);

        let sum = max + StrictTally::make(1);

        assert_eq!(sum.map(StrictTally::raw), Err(None), "{max:?} + 1");
    }
}

#[cfg(test)]
mod obligations {
    use super::*;

    fn score(raw: i32) -> StrictScore {
        return StrictScore::try_make(raw).unwrap();
    }

    fn ticket(raw: u32) -> NonZeroTicket {
        return NonZeroTicket::try_make(raw).unwrap();
    }

    #[test]
    fn proven_operations_keep_their_results() {
        let lhs = score(-7);
        let rhs = score(2);

        assert_eq!((lhs + rhs).raw(), -5, "{lhs:?} + {rhs:?}");
        assert_eq!((lhs - rhs).raw(), -9, "{lhs:?} - {rhs:?}");
        assert_eq!((lhs * rhs).raw(), -14, "{lhs:?} * {rhs:?}");
        assert_eq!((lhs / rhs).raw(), -3, "{lhs:?} / {rhs:?}");
        assert_eq!((lhs % rhs).raw(), -1, "{lhs:?} % {rhs:?}");
        assert_eq!((-lhs).raw(), 7, "-{lhs:?}");
        assert_eq!(lhs.abs().raw(), 7, "{lhs:?}.abs()");
    }

    #[test]
    #[should_panic(expected = "StrictScore: value not in -100..=100")]
    fn result_outside_the_domain_still_panics() {
        let max = score(100);

        let _ = max + score(1);
    }

    #[test]
    #[should_panic(expected = "StrictScore: operation has no result")]
    fn division_by_zero_still_fails_first() {
        let zero = score(0);

        let _ = score(1) / zero;
    }

    #[test]
    fn sequential_division_keeps_its_result() {
        let lhs = ticket(1000);
        let rhs = ticket(7);

        let quotient = lhs / rhs;

        assert_eq!(quotient.raw(), 142, "{lhs:?} / {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "NonZeroTicket: value not in 1..=1000")]
    fn sequential_sum_outside_the_domain_still_panics() {
        let max = ticket(1000);

        let _ = max + ticket(1);
    }
}

#[cfg(test)]
mod invariant {
    use super::*;

    #[test]
    #[should_panic(expected = "attempt to add with overflow")]
    fn overflow_is_left_to_rustc() {
        let max = PlainInt::make(i32::MAX);

        let _ = max + PlainInt::make(1);
    }
}

#[cfg(test)]
mod lax {
    use super::*;

    fn percent(raw: u8) -> LaxPercent {
        return LaxPercent::try_make(raw).unwrap();
    }

    #[test]
    #[should_panic(expected = "LaxPercent: value not in ..=100")]
    fn invalid_result_panics_with_debug_assertions() {
        let lhs = percent(60);

        let _ = lhs + percent(50);
    }

    #[test]
    fn regular_forms_return_the_value_type() {
        let lhs = percent(1);
        let rhs = percent(2);

        let sum: LaxPercent = lhs + rhs;
        let mapped: LaxPercent = sum.map(|it| it * 2);

        assert_eq!(sum.raw(), 3, "{lhs:?} + {rhs:?}");
        assert_eq!(mapped.raw(), 6, "{sum:?}.map");
    }

    #[test]
    #[should_panic(expected = "LaxTicket: arithmetic overflow")]
    fn sequential_overflow_panics_with_debug_assertions() {
        let max = LaxTicket::make(u8::MAX);

        let _ = max + LaxTicket::make(1);
    }

    #[test]
    fn checked_next_reports_the_end_of_the_domain() {
        let last = LaxLap::try_make(100).unwrap();

        let after = last.checked_next();

        assert_eq!(after, None, "{last:?}");
    }

    #[test]
    fn fallible_ingress_validates() {
        let raw = 101;

        let rejected = LaxPercent::try_make(raw);

        assert_eq!(rejected.map(LaxPercent::raw), Err(raw));
    }

    #[test]
    fn nan_free_float_rejects_nan_on_ingress() {
        let nan = f64::NAN;

        let rejected = LaxShare::try_make(nan);

        assert!(rejected.is_err(), "{nan}");
    }

    #[test]
    fn lossless_conversions_follow_the_raw_type() {
        crate::assert_no_method!(LaxByte, into_u8);

        let narrow = NarrowByte::try_make(7).unwrap();

        assert_eq!(narrow.into_u8(), 7, "{narrow:?}");
    }

    #[test]
    fn packed_record_reads_a_lax_field_back() {
        let level = LaxLevel::try_make(9).unwrap();
        let values = LaxRecordValues { level, data: 1 };

        let record = LaxRecord::make(values);

        assert_eq!(record.level().raw(), 9, "{level:?}");
        assert_eq!(record.data(), 1, "{level:?}");
    }
}

#[cfg(test)]
mod text {
    use super::*;

    #[test]
    #[should_panic(
        expected = "StrictWord: index outside the text or inside a character"
    )]
    fn strict_insert_inside_a_character_panics_with_its_message() {
        let word = StrictWord::try_make(String::from("é")).unwrap();
        let index = 1;

        let _ = word.try_insert(index, 'x');
    }

    #[test]
    #[should_panic(
        expected = "StrictWord: index outside the text or inside a character"
    )]
    fn strict_remove_at_the_end_panics_with_its_message() {
        let word = StrictWord::try_make(String::from("ab")).unwrap();
        let index = 2;

        let _ = word.try_remove(index);
    }

    #[test]
    #[should_panic(
        expected = "StrictWord: index outside the text or inside a character"
    )]
    fn strict_replace_range_past_the_end_panics_with_its_message() {
        let word = StrictWord::try_make(String::from("ab")).unwrap();
        let range = 1..3;

        let _ = word.try_replace_range(range, "x");
    }

    #[test]
    #[should_panic(
        expected = "StrictWord: index outside the text or inside a character"
    )]
    fn strict_truncate_inside_a_character_panics_with_its_message() {
        let word = StrictWord::try_make(String::from("aé")).unwrap();
        let length = 2;

        let _ = word.try_truncate(length);
    }

    #[test]
    fn strict_operations_on_valid_indices_edit_the_text() {
        let word = StrictWord::try_make(String::from("aé")).unwrap();

        let word = word.try_insert(1, 'x').unwrap();
        let word = word.try_replace_range(..1, "b").unwrap();
        let word = word.try_truncate(10).unwrap();
        let (word, removed) = word.try_remove(1).unwrap();

        assert_eq!(word.as_str(), "bé");
        assert_eq!(removed, 'x');
    }

    #[test]
    fn invariant_insert_inside_a_character_panics_with_the_string_message() {
        let word = PlainWord::try_make(String::from("é")).unwrap();
        let index = 1;

        let panic = std::panic::catch_unwind(|| word.try_insert(index, 'x'));
        let message = panic.unwrap_err();
        let message = message.downcast_ref::<String>().map(String::as_str);

        assert!(
            !message.unwrap_or("").starts_with("PlainWord:"),
            "{message:?}",
        );
    }

    #[test]
    #[should_panic(expected = "LaxWord: text addition result")]
    fn lax_addition_validates_with_debug_assertions() {
        let word = LaxWord::try_make(String::from("a")).unwrap();

        let _ = word + "c";
    }

    #[test]
    fn lax_addition_of_a_valid_result_adds() {
        let word = LaxWord::try_make(String::from("a")).unwrap();

        let word = word + "b";

        assert_eq!(word.as_str(), "ab");
    }
}
