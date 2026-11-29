//! Checked forms (`checked_add`, `checked_bitor`, `checked_wrapping_div`):
//! the operation checked first and validated into an `Option`, at every
//! setting, never panicking.

use crate::fx_checked::*;
use crate::*;

fn share(raw: u8) -> Share {
    return Share::try_make(raw).unwrap();
}

#[cfg(test)]
mod operators {
    use super::*;

    #[test]
    fn overflow_is_none() {
        let max = Plain::make(i32::MAX);

        let sum = max.checked_add(Plain::make(1));

        assert_eq!(sum, None, "{max:?} + 1");
    }

    #[test]
    fn division_by_zero_is_none() {
        let one = Plain::make(1);

        let quotient = one.checked_div(Plain::make(0));

        assert_eq!(quotient, None, "{one:?} / 0");
    }

    #[test]
    fn min_divided_by_minus_one_is_none() {
        let min = Plain::make(i32::MIN);

        let quotient = min.checked_div(Plain::make(-1));
        let remainder = min.checked_rem(Plain::make(-1));

        assert_eq!(quotient, None, "{min:?} / -1");
        assert_eq!(remainder, None, "{min:?} % -1");
    }

    #[test]
    fn negating_min_is_none() {
        let min = Plain::make(i32::MIN);

        let negated = min.checked_neg();

        assert_eq!(negated, None, "-{min:?}");
    }

    #[test]
    fn shift_past_the_width_is_none() {
        let one = Plain::make(1);

        let shifted = one.checked_shl(32);
        let in_range = one.checked_shl(31);

        assert_eq!(shifted, None, "{one:?} << 32");
        assert_eq!(in_range.map(Plain::raw), Some(i32::MIN), "{one:?} << 31");
    }

    #[test]
    fn invalid_result_is_none() {
        let lhs = share(60);

        let sum = lhs.checked_add(share(50));
        let valid = lhs.checked_add(share(40));

        assert_eq!(sum, None, "{lhs:?} + 50");
        assert_eq!(valid.map(Share::raw), Some(100), "{lhs:?} + 40");
    }

    #[test]
    fn friend_right_hand_side_is_consumed() {
        let lhs = share(60);
        let friend = Amount(50);

        let sum = lhs.checked_add(friend);
        let valid = lhs.checked_add(Amount(1));

        assert_eq!(sum, None, "{lhs:?} + 50");
        assert_eq!(valid.map(Share::raw), Some(61), "{lhs:?} + 1");
    }

    #[test]
    fn validated_bit_operator_has_one() {
        let lhs = share(64);

        let joined = lhs.checked_bitor(share(63));

        assert_eq!(joined, None, "{lhs:?} | 63");
    }

    #[test]
    fn unvalidated_bit_operator_has_none() {
        crate::assert_no_method!(Plain, checked_bitor);
        crate::assert_no_method!(Plain, checked_not);
    }

    #[test]
    fn exists_without_core_int() {
        let max = Bare::make(i32::MAX);

        let sum = max.checked_add(Bare::make(1));

        assert_eq!(sum, None, "{max:?} + 1");
        crate::assert_no_method!(Bare, checked_pow);
    }

    #[test]
    fn operation_that_cannot_fail_has_none() {
        crate::assert_no_method!(Cycle, checked_add);
        crate::assert_no_method!(Cycle, checked_neg);
    }

    #[test]
    fn wrapping_division_by_zero_is_none() {
        let one = Cycle::make(1);

        let quotient = one.checked_div(Cycle::make(0));

        assert_eq!(quotient, None, "{one:?} / 0");
    }

    #[test]
    fn checked_all_adds_one_that_never_fails() {
        let max = AllCycle::make(u8::MAX);

        let sum = max.checked_add(AllCycle::make(1));
        let joined = max.checked_bitor(AllCycle::make(1));

        assert_eq!(sum.map(AllCycle::raw), Some(0), "{max:?} + 1");
        assert_eq!(joined.map(AllCycle::raw), Some(u8::MAX), "{max:?} | 1");
    }

    #[test]
    fn removal_leaves_the_others() {
        let lhs = Trimmed::try_make(60).unwrap();

        let difference = lhs.checked_sub(Trimmed::try_make(70).unwrap());

        assert_eq!(difference, None, "{lhs:?} - 70");
        crate::assert_no_method!(Trimmed, checked_add);
    }

    #[test]
    fn below_anything_regular_form_reports_and_checked_form_is_an_option() {
        let lhs = Reported::try_make(60).unwrap();
        let rhs = Reported::try_make(50).unwrap();

        let sum: Result<Reported, Option<u8>> = lhs + rhs;
        let checked: Option<Reported> = lhs.checked_add(rhs);

        assert_eq!(sum.map(Reported::raw), Err(Some(110)), "{lhs:?} + {rhs:?}");
        assert_eq!(checked, None, "{lhs:?} + {rhs:?}");
    }

    #[test]
    fn option_produced_by_the_operator_comes_back_nested() {
        let lhs = Maybe::make(5);

        let small = lhs.checked_add(Maybe::make(3));
        let large = lhs.checked_add(Maybe::make(6));
        let overflow = Maybe::make(u8::MAX).checked_add(Maybe::make(1));

        assert_eq!(small, Some(Some(8)), "{lhs:?} + 3");
        assert_eq!(large, Some(None), "{lhs:?} + 6");
        assert_eq!(overflow, None, "{lhs:?}: u8::MAX + 1");
    }

    #[test]
    fn const_with_its_operator() {
        assert_eq!(CONST_SUM.map(ConstSum::raw), Some(3));
        assert_eq!(CONST_OVERFLOW, None);
    }
}

#[cfg(test)]
mod forwards {
    use super::*;

    #[test]
    fn core_checked_form_keeps_its_name() {
        let two = Plain::make(2);

        let power = two.checked_pow(31);

        assert_eq!(power, None, "{two:?}.pow(31)");
    }

    #[test]
    fn generated_form_of_a_panicking_function() {
        let one = Cycle::make(1);

        let quotient = one.checked_wrapping_div(Cycle::make(0));
        let valid = one.checked_wrapping_div(Cycle::make(1));

        assert_eq!(quotient, None, "{one:?}.wrapping_div(0)");
        assert_eq!(valid.map(Cycle::raw), Some(1), "{one:?}.wrapping_div(1)");
    }

    #[test]
    fn generated_form_of_a_validated_result() {
        let hundred = share(100);

        let rotated = hundred.checked_rotate_left(1);

        assert_eq!(rotated, None, "{hundred:?}.rotate_left(1)");
    }

    #[test]
    fn function_that_cannot_fail_has_none() {
        crate::assert_no_method!(Cycle, checked_wrapping_add);
        crate::assert_no_method!(Plain, checked_rotate_left);
    }

    #[test]
    fn checked_all_adds_one_that_never_fails() {
        let max = AllCycle::make(u8::MAX);

        let sum = max.checked_wrapping_add(AllCycle::make(1));

        assert_eq!(sum.map(AllCycle::raw), Some(0), "{max:?}");
    }

    #[test]
    fn removal_leaves_the_others() {
        let one = Trimmed::try_make(1).unwrap();

        let rotated = one.checked_rotate_right(1);

        assert_eq!(rotated, None, "{one:?}.rotate_right(1)");
        crate::assert_no_method!(Trimmed, checked_rotate_left);
    }
}
