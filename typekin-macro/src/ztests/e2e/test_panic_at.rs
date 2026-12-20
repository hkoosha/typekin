use typekin::prelude::*;

use crate::fx_panic_at::*;
use crate::*;

fn score(raw: u8) -> Score {
    return Score::try_make(raw).unwrap();
}

#[cfg(test)]
mod operators {
    use super::*;

    #[test]
    fn invalid_results_report_their_raw_value() {
        let sum = score(60) + score(50);
        let valid = score(1) + score(2);

        assert_eq!(sum.map(Score::raw), Err(Some(110)));
        assert_eq!(valid.map(Score::raw), Ok(3));
    }

    #[test]
    fn invalid_friend_results_report_their_raw_value() {
        let near_limit = score(99);
        let operand = RawOperand(5);

        let sum = near_limit + operand;

        assert_eq!(sum.map(Score::raw), Err(Some(104)));
    }

    #[test]
    fn division_by_zero_reports_no_value() {
        let quotient = score(10) / RawOperand(0);

        assert_eq!(quotient.map(Score::raw), Err(None));
    }

    #[test]
    fn checked_reports_overflow() {
        let sum = Tally::make(u8::MAX) + Tally::make(1);
        let shifted = Tally::make(1) << 9u32;
        let in_range = Tally::make(1) << 1u32;

        assert_eq!(sum.map(Tally::raw), Err(None));
        assert_eq!(shifted.map(Tally::raw), Err(None));
        assert_eq!(in_range.map(Tally::raw), Ok(2));
    }

    #[test]
    fn checked_reports_sequential_overflow() {
        let sum = Ticket::make(u8::MAX) + Ticket::make(1);

        assert_eq!(sum.map(Ticket::raw), Err(None));
    }

    #[test]
    fn wrapping_arithmetic_wraps_and_reports_division_by_zero() {
        let sum = Phase::make(u8::MAX) + Phase::make(1);
        let quotient = Phase::make(1) / Phase::make(0);

        assert_eq!(sum.map(Phase::raw), Ok(0));
        assert_eq!(quotient.map(Phase::raw), Err(None));
    }

    #[test]
    fn checked_combines_with_an_overlay_in_either_order() {
        let checked_last = Phase::make(u8::MAX) + Phase::make(1);
        let checked_first = Cycle::make(u8::MAX) + Cycle::make(1);
        let by_zero = Cycle::make(1) / Cycle::make(0);

        assert_eq!(checked_last.map(Phase::raw), Ok(0));
        assert_eq!(checked_first.map(Cycle::raw), Ok(0));
        assert_eq!(by_zero.map(Cycle::raw), Err(None));
        assert_not_impl!(Phase: core::ops::AddAssign<Phase>);
        assert_not_impl!(Cycle: core::ops::AddAssign<Cycle>);
    }

    #[test]
    fn checked_reports_negating_the_minimum() {
        let minimum = -Lean::make(i8::MIN);
        let five = -Lean::make(5);

        assert_eq!(minimum.map(Lean::raw), Err(None));
        assert_eq!(five.map(Lean::raw), Ok(-5));
    }

    #[test]
    fn no_assignment_operator_is_generated() {
        assert_not_impl!(Score: core::ops::AddAssign<Score>);
        assert_not_impl!(Score: core::ops::AddAssign<RawOperand>);
        assert_not_impl!(Tally: core::ops::BitXorAssign<Tally>);
        assert_not_impl!(Tally: core::ops::ShlAssign<u32>);
    }
}

#[cfg(test)]
mod construction {
    use super::*;

    #[test]
    fn try_of_reports_the_rejected_raw_value() {
        let rejected = Score::try_of(RawOperand(0));
        let accepted = Score::try_of(RawOperand(5));

        assert_eq!(rejected.map(Score::raw), Err(0));
        assert_eq!(accepted.map(Score::raw), Ok(5));
    }

    #[test]
    fn panicking_constructors_are_omitted() {
        assert_no_associated_fn!(Score, of);
        assert_no_method!(Score, map);
    }

    #[test]
    fn try_map_reports_the_mapped_value() {
        let mapped = score(5).try_map(|it| it * 30);

        assert_eq!(mapped.map(Score::raw), Err(150));
    }

    #[test]
    fn within_sources_construct_through_try_of() {
        let half = Half::try_make(10).unwrap();
        let whole = Whole::try_of(half);

        assert_eq!(whole.map(Whole::raw), Ok(10));
    }

    #[test]
    fn within_friends_keep_of() {
        let half = Half::try_make(10).unwrap();
        let max = MaxFailures::try_make(32).unwrap();
        let byte = 200u8;

        assert_eq!(Whole::of(half).raw(), 10);
        assert_eq!(FailureCount::of(max).raw(), 32);
        assert_eq!(Widened::of(byte).raw(), 200);
    }

    #[test]
    fn via_friends_keep_of() {
        let reading = HalfReading(30);

        let whole: ViaWhole = ViaWhole::of(reading);

        assert_eq!(whole.raw(), 30, "{reading:?}");
    }

    #[test]
    fn via_friends_construct_through_try_of_too() {
        let reading = HalfReading(80);

        let whole = ViaWhole::try_of(reading);

        assert_eq!(whole.map(ViaWhole::raw), Ok(50), "{reading:?}");
    }

    #[test]
    fn friends_without_via_lose_of() {
        let reading = HalfReading(30);

        let whole = CheckedWhole::try_of(reading);

        assert_eq!(whole.map(CheckedWhole::raw), Ok(30), "{reading:?}");
        assert_no_associated_fn!(CheckedWhole, of);
    }
}

#[cfg(test)]
mod outputs {
    use super::*;

    #[test]
    fn produced_outputs_skip_the_source_validation() {
        let three = Produced::try_make(3).unwrap();
        let ninety = Produced::try_make(90).unwrap();

        assert_eq!(three + three, Ok(12));
        assert_eq!(ninety + ninety, Ok(360));
    }

    #[test]
    fn produced_outputs_report_a_missing_result() {
        let three = Produced::try_make(3).unwrap();
        let ninety = Produced::try_make(90).unwrap();

        assert_eq!(three - ninety, Err(None));
    }

    #[test]
    fn raw_outputs_skip_the_source_validation() {
        let ninety = ProducedRaw::try_make(90).unwrap();

        let sum: Result<u8, Option<u8>> = ninety + ninety;

        assert_eq!(sum, Ok(180));
    }

    #[test]
    fn raw_outputs_report_a_missing_result() {
        let three = ProducedRaw::try_make(3).unwrap();
        let ninety = ProducedRaw::try_make(90).unwrap();
        let hundred = ProducedRaw::try_make(100).unwrap();

        assert_eq!(three - ninety, Err(None));
        assert_eq!(hundred * hundred, Err(None));
    }

    #[test]
    fn const_operators_report_failure() {
        assert_eq!(CONST_SCORE_SUM.map(ConstScore::raw), Ok(80));
    }
}

#[cfg(test)]
mod forwards {
    use super::*;

    #[test]
    fn checked_forwards_stay() {
        assert_eq!(score(50).checked_add(score(60)), None);
        assert_eq!(score(10).checked_add(score(5)).map(Score::raw), Some(15));
    }

    #[test]
    fn forwards_returning_validated_values_are_omitted() {
        assert_no_method!(Score, rotate_left);
        assert_no_method!(Score, wrapping_add);
        assert_no_associated_fn!(Score, from_be);
        assert_no_method!(Share, recip);
        assert_no_associated_fn!(Share, from_bits);
    }

    #[test]
    fn forwards_panicking_in_core_follow_the_level() {
        let eight = Half::try_make(8).unwrap();

        assert_no_method!(Score, ilog2);
        assert_eq!(eight.ilog2(), 3, "{eight:?}");
    }

    #[test]
    fn unvalidated_integer_keeps_forwards_returning_values() {
        let value = Tally::make(0x81);
        let max = Tally::make(u8::MAX);
        let one = Tally::make(1);
        let bytes = [0x81];

        assert_eq!(value.wrapping_add(max).raw(), 0x80, "{value:?}");
        assert_eq!(value.rotate_left(1).raw(), 0x03, "{value:?}");
        assert_eq!(value.swap_bytes().raw(), 0x81, "{value:?}");
        assert_eq!(max.saturating_add(one).raw(), u8::MAX, "{max:?}");
        assert_eq!(Tally::from_be_bytes(bytes).raw(), 0x81, "{bytes:?}");
    }

    #[test]
    fn unvalidated_float_keeps_forwards_returning_values() {
        let value = Drift::make(-2.5);
        let sign = Drift::make(1.0);
        let bits = 2.5f64.to_bits();

        assert_eq!(value.abs().raw(), 2.5, "{value:?}");
        assert_eq!(value.copysign(sign).raw(), 2.5, "{value:?}");
        assert_eq!(Drift::from_bits(bits).raw(), 2.5, "{bits}");
    }

    #[test]
    fn non_failing_forwards_stay() {
        let half = Share::try_make(0.5).unwrap();

        assert!(half.is_finite());
        assert_eq!(score(6).count_ones(), 2);
    }

    #[test]
    fn signum_stays_where_every_sign_is_valid() {
        let signs = [
            -1,
            0,
            1,
        ]
        .map(|it| Sign::try_make(it).unwrap());
        let tilt = Tilt::try_make(-0.5).unwrap();

        assert_eq!(
            signs.map(|it| it.signum().raw()),
            [
                -1,
                0,
                1
            ]
        );
        assert_eq!(tilt.signum().raw(), -1.0, "{tilt:?}");
    }

    #[test]
    fn signum_is_omitted_where_a_sign_is_invalid() {
        assert_no_method!(AwayFromZero, signum);
        // `-0.0` passes `0.0..=1.0`, and its `signum` is `-1.0`.
        assert_no_method!(Share, signum);
    }

    #[test]
    fn float_min_and_max_stay_where_they_return_a_valid_operand() {
        let (low, high) = (0.25, 0.75);
        let low_share = UnorderedShare::try_make(low).unwrap();
        let high_share = UnorderedShare::try_make(high).unwrap();
        let nan = NotHalf::try_make(f64::NAN).unwrap();
        let one = NotHalf::try_make(1.0).unwrap();

        crate::assert_not_impl!(UnorderedShare: core::cmp::Ord);
        assert_eq!(low_share.min(high_share).raw(), low, "{low} {high}");
        assert_eq!(low_share.max(high_share).raw(), high, "{low} {high}");
        assert_eq!(nan.min(one).raw(), 1.0, "{nan:?}");
        assert!(nan.max(nan).raw().is_nan(), "{nan:?}");
    }

    #[test]
    fn float_min_and_max_are_omitted_where_a_nan_may_change_sign() {
        assert_no_method!(PositiveSign, min);
        assert_no_method!(PositiveSign, max);
    }

    #[test]
    fn float_clamp_is_omitted_for_its_bounds_panic() {
        assert_no_method!(UnorderedShare, clamp);
    }
}

#[cfg(test)]
mod folds {
    use super::*;

    fn shares(raw: &[f64]) -> Vec<Share> {
        return raw.iter().map(|it| Share::try_make(*it).unwrap()).collect();
    }

    #[test]
    fn sums_collect_into_a_result() {
        let total: Result<Share, Option<f64>> = shares(&[
            0.25,
            0.5,
        ])
        .iter()
        .sum();
        let over: Result<Share, Option<f64>> = shares(&[
            0.75,
            0.5,
        ])
        .into_iter()
        .sum();

        assert_eq!(total.map(Share::raw), Ok(0.75));
        assert_eq!(over.map(Share::raw), Err(Some(1.25)));
    }

    #[test]
    fn folds_validate_every_step() {
        let product: Result<Share, Option<f64>> = shares(&[
            0.5,
            0.5,
        ])
        .into_iter()
        .product();
        let empty: Result<Share, Option<f64>> = shares(&[]).into_iter().sum();

        assert_eq!(product.map(Share::raw), Ok(0.25));
        assert_eq!(empty.map(Share::raw), Ok(0.0));
    }

    #[test]
    fn empty_sum_is_positive_zero() {
        let empty: [PositiveShare; 0] = [];

        let sum: Result<PositiveShare, Option<f64>> = empty.into_iter().sum();

        assert!(sum.is_ok(), "{sum:?}");
        let sum = sum.unwrap().raw();
        assert!(sum.is_sign_positive(), "{sum}");
        assert_eq!(sum, 0.0);
    }

    #[test]
    fn float_operators_report_invalid_values() {
        let half = Share::try_make(0.5).unwrap();
        let zero = Share::try_make(0.0).unwrap();

        assert_eq!((half + half).map(Share::raw), Ok(1.0));
        assert_eq!((half / zero).map(Share::raw), Err(Some(f64::INFINITY)));
    }
}

#[cfg(test)]
mod counters {
    use super::*;

    #[test]
    fn next_reports_overflow_as_no_value() {
        let last = Turn::make(u8::MAX);
        let first = Turn::FIRST;

        assert_eq!(last.next(), Err(None));
        assert_eq!(first.next().map(Turn::raw), Ok(1));
    }

    #[test]
    fn next_reports_an_invalid_successor() {
        let last = Lap::try_make(100).unwrap();

        assert_eq!(last.next(), Err(Some(101)));
    }

    #[test]
    fn next_reports_failure_in_const() {
        assert_eq!(LAP_SECOND.map(Lap::raw), Ok(2));
    }

    #[test]
    fn saturating_next_stays_at_the_end() {
        let last = Lap::try_make(100).unwrap();
        let turn = Turn::make(u8::MAX);

        assert_eq!(last.saturating_next(), last);
        assert_eq!(turn.saturating_next(), turn);
    }

    #[test]
    fn checked_next_is_none_past_the_maximum() {
        let last = Turn::make(u8::MAX);
        let first = Turn::FIRST;

        assert_eq!(last.checked_next(), None, "{last:?}");
        assert_eq!(first.checked_next().map(Turn::raw), Some(1), "{first:?}");
    }

    #[test]
    fn checked_next_is_none_past_the_domain() {
        let last = Lap::try_make(100).unwrap();

        let after = last.checked_next();

        assert_eq!(after, None, "{last:?}");
    }
}
