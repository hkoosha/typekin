use core::time::Duration;

use typekin::rt::{
    Arith,
    Sequential,
    op,
};

use crate::fx_rt_ops::*;

#[cfg(test)]
mod primitive {
    use super::*;

    #[test]
    fn same_type_sum_builds() {
        let (lhs, rhs) =
            (Level::try_make(600).unwrap(), Level::try_make(400).unwrap());
        assert_eq!((lhs + rhs).raw(), 1000, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Level: value not in ..=1000")]
    fn invalid_sum_panics_with_the_value_message() {
        let (lhs, rhs) =
            (Level::try_make(1000).unwrap(), Level::try_make(1).unwrap());
        let _ = lhs + rhs;
    }

    #[test]
    fn friend_operand_converts_through_the_seal() {
        let (lhs, rhs) = (Level::try_make(990).unwrap(), 5_u8);
        assert_eq!((lhs + rhs).raw(), 995, "{lhs:?} + {rhs}");
    }

    #[test]
    fn own_primitive_operand_is_a_friend() {
        let (lhs, rhs) = (Level::try_make(1).unwrap(), 999_u16);
        assert_eq!((lhs + rhs).raw(), 1000, "{lhs:?} + {rhs}");
    }

    #[test]
    fn assignment_forwards_to_the_operator() {
        let mut level = Level::try_make(10).unwrap();
        let rhs = 5_u8;
        level -= rhs;
        assert_eq!(level.raw(), 5, "{level:?}");
    }

    #[test]
    fn checked_form_rejects_an_invalid_result() {
        let (lhs, small, large) = (Level::try_make(1000).unwrap(), 0_u8, 1_u16);
        assert_eq!(lhs.checked_add(small).map(Level::raw), Some(1000));
        assert_eq!(lhs.checked_add(large), None, "{lhs:?} + {large}");
    }

    #[test]
    fn checked_form_rejects_a_missing_result() {
        let (lhs, zero) = (Level::try_make(7).unwrap(), 0_u8);
        assert_eq!(lhs.checked_div(zero), None, "{lhs:?} / {zero}");
    }

    #[test]
    #[should_panic(expected = "attempt to subtract with overflow")]
    fn primitive_overflow_follows_overflow_checks() {
        let (lhs, rhs) =
            (Level::try_make(0).unwrap(), Level::try_make(1).unwrap());
        let _ = lhs - rhs;
    }
}

#[cfg(test)]
mod unary_and_shift {
    use super::*;

    #[test]
    fn negation_builds() {
        let offset = Offset::try_make(-100).unwrap();
        assert_eq!((-offset).raw(), 100, "{offset:?}");
    }

    #[test]
    fn shift_builds() {
        let (offset, amount) = (Offset::try_make(3).unwrap(), 2);
        assert_eq!((offset << amount).raw(), 12, "{offset:?} << {amount}");
    }

    #[test]
    #[should_panic(expected = "Offset: value not in -100..=100")]
    fn invalid_shift_panics_with_the_value_message() {
        let (offset, amount) = (Offset::try_make(50).unwrap(), 2);
        let _ = offset << amount;
    }

    #[test]
    fn checked_shift_rejects_an_invalid_result() {
        let (offset, amount) = (Offset::try_make(50).unwrap(), 2);
        assert_eq!(offset.checked_shl(amount), None, "{offset:?} << {amount}");
    }
}

#[cfg(test)]
mod arithmetic {
    use super::*;

    #[test]
    fn wrapping_sum_wraps() {
        let (lhs, rhs) = (Ring::make(250), Ring::make(10));
        assert_eq!((lhs + rhs).raw(), 4, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Seq: arithmetic overflow")]
    fn sequential_overflow_panics_with_the_overflow_message() {
        let (lhs, rhs) =
            (Seq::try_make(200).unwrap(), Seq::try_make(100).unwrap());
        let _ = lhs + rhs;
    }

    #[test]
    #[should_panic(expected = "Seq: value not in 1..=200")]
    fn sequential_invalid_result_panics_with_the_value_message() {
        let (lhs, rhs) =
            (Seq::try_make(150).unwrap(), Seq::try_make(100).unwrap());
        let _ = lhs + rhs;
    }

    #[test]
    #[should_panic(expected = "Seq: division by zero")]
    fn sequential_division_by_zero_panics_with_its_message() {
        let (lhs, rhs) = (10u8, 0u8);
        let _ = <Sequential as Arith<Seq, op::Div>>::compute(lhs, rhs);
    }

    #[test]
    #[should_panic(expected = "Seq: division by zero")]
    fn sequential_remainder_by_zero_panics_with_its_message() {
        let (lhs, rhs) = (10u8, 0u8);
        let _ = <Sequential as Arith<Seq, op::Rem>>::compute(lhs, rhs);
    }

    #[test]
    #[should_panic(expected = "SignedSeq: arithmetic overflow")]
    fn sequential_min_over_minus_one_panics_with_the_overflow_message() {
        let (lhs, rhs) = (i8::MIN, -1i8);
        let _ = <Sequential as Arith<SignedSeq, op::Div>>::compute(lhs, rhs);
    }

    #[test]
    fn saturating_sum_stops_at_the_domain_ceiling() {
        let (lhs, rhs) =
            (Clamp::try_make(80).unwrap(), Clamp::try_make(50).unwrap());
        assert_eq!((lhs + rhs).raw(), 90, "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn saturating_difference_stops_at_the_domain_floor() {
        let (lhs, rhs) =
            (Clamp::try_make(20).unwrap(), Clamp::try_make(15).unwrap());
        assert_eq!((lhs - rhs).raw(), 10, "{lhs:?} - {rhs:?}");
    }

    #[test]
    fn float_sum_builds() {
        let (lhs, rhs) = (
            Share::try_make(0.5).unwrap(),
            Share::try_make(0.25).unwrap(),
        );
        assert_eq!((lhs + rhs).raw(), 0.75, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Share: value not in")]
    fn float_invalid_sum_panics() {
        let (lhs, rhs) = (
            Share::try_make(0.75).unwrap(),
            Share::try_make(0.5).unwrap(),
        );
        let _ = lhs + rhs;
    }
}

#[cfg(test)]
mod reported {
    use super::*;

    #[test]
    fn valid_result_is_ok() {
        let (lhs, rhs) =
            (Gauge::try_make(60).unwrap(), Gauge::try_make(30).unwrap());
        let sum = lhs + rhs;
        assert_eq!(sum.map(Gauge::raw), Ok(90), "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn invalid_result_reports_its_raw_value() {
        let (lhs, rhs) =
            (Gauge::try_make(60).unwrap(), Gauge::try_make(70).unwrap());
        let sum = lhs + rhs;
        assert_eq!(sum.unwrap_err(), Some(130), "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn overflow_reports_no_value() {
        let (lhs, rhs) =
            (Gauge::try_make(100).unwrap(), Gauge::try_make(100).unwrap());
        let product = lhs * rhs;
        assert_eq!(product.unwrap_err(), None, "{lhs:?} * {rhs:?}");
    }

    #[test]
    fn named_error_holds_the_invalid_value() {
        let (lhs, rhs) =
            (Meter::try_make(60).unwrap(), Meter::try_make(70).unwrap());
        let sum = lhs + rhs;
        assert_eq!(sum.unwrap_err(), MeterError::Invalid(130));
    }

    #[test]
    fn named_error_reports_arithmetic() {
        let (lhs, rhs) =
            (Meter::try_make(100).unwrap(), Meter::try_make(100).unwrap());
        let product = lhs * rhs;
        assert_eq!(product.unwrap_err(), MeterError::Arithmetic);
    }
}

#[cfg(test)]
mod produce {
    use super::*;

    #[test]
    fn raw_result_is_not_validated() {
        let (lhs, rhs) =
            (Mark::try_make(60).unwrap(), Mark::try_make(70).unwrap());
        let sum: u8 = lhs + rhs;
        assert_eq!(sum, 130, "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn callback_receives_the_raw_result() {
        let (lhs, small, large) = (
            Score::try_make(30).unwrap(),
            Score::try_make(10).unwrap(),
            Score::try_make(40).unwrap(),
        );
        let (below, above): (bool, bool) = (lhs + small, lhs + large);
        assert_eq!((below, above), (false, true), "{lhs:?}");
    }
}

#[cfg(test)]
mod friends {
    use super::*;

    #[test]
    fn of_builds_from_a_friend() {
        let friend = 7_u8;
        assert_eq!(Level::of(friend).raw(), 7, "{friend}");
    }

    #[test]
    #[should_panic(expected = "Level: value not in ..=1000")]
    fn of_panics_on_an_invalid_friend() {
        let friend = Big(2000);
        let _ = Level::of(friend);
    }

    #[test]
    fn try_of_reports_the_raw_value() {
        let friend = Big(2000);
        let this = Level::try_of(friend);
        assert_eq!(this.unwrap_err(), 2000);
    }

    #[test]
    fn within_friend_builds() {
        let level = Level::try_make(1000).unwrap();
        assert_eq!(Wide::of(level).raw(), 1000, "{level:?}");
    }

    #[test]
    fn typekin_friend_validates_what_its_source_does_not_imply() {
        let (small, large) =
            (Level::try_make(300).unwrap(), Level::try_make(700).unwrap());
        assert_eq!(Half::try_of(small).map(Half::raw), Ok(300));
        assert_eq!(Half::try_of(large).unwrap_err(), 700, "{large:?}");
    }

    #[test]
    fn text_friend_builds() {
        let source = Source("draft".to_string());
        assert_eq!(Status::of(source).raw(), "draft");
    }

    #[test]
    fn text_friend_rejection_is_reported() {
        let source = Source("deleted".to_string());
        let this = Status::try_of(source);
        assert!(this.is_err(), "{this:?}");
    }

    #[test]
    #[should_panic(expected = "Status: ")]
    fn text_friend_rejection_panics_in_of() {
        let source = Source("deleted".to_string());
        let _ = Status::of(source);
    }

    #[test]
    fn typekin_text_friend_builds() {
        let status = Status::of(Source("published".to_string()));
        assert_eq!(AnyStatus::of(status).raw(), "published");
    }

    #[test]
    fn duration_friend_builds() {
        let friend = Duration::from_millis(5);
        assert_eq!(Timeout::of(friend).raw(), friend);
    }

    #[test]
    fn duration_friend_rejection_is_reported() {
        let friend = Duration::from_secs(120);
        let this = Timeout::try_of(friend);
        assert!(this.is_err(), "{friend:?}");
    }

    #[test]
    fn duration_compares_with_its_rel_friend() {
        let (timeout, friend) = (
            Timeout::of(Duration::from_millis(5)),
            Duration::from_millis(9),
        );
        assert!(timeout < friend, "{timeout:?} < {friend:?}");
    }

    #[test]
    fn bitflag_root_combines_flags() {
        let both = Access::Read | Access::Write;
        assert_eq!(both.raw(), 0b11, "{both:?}");
    }

    #[test]
    fn bitflag_root_combines_with_its_bit_friend() {
        let (flag, bits) = (Access::Read, 0b100_u8);
        assert_eq!((flag | bits).raw(), 0b101, "{flag:?} | {bits}");
    }
}
