use typekin::rt::prelude::*;

use crate::fx_rt_int::*;
use crate::*;

#[cfg(test)]
mod forwards {
    use super::*;

    #[test]
    fn valid_result_builds() {
        let (lhs, rhs) =
            (Load::try_make(500).unwrap(), Load::try_make(400).unwrap());
        assert_eq!(lhs.wrapping_add(rhs).raw(), 900, "{lhs:?} + {rhs:?}");
    }

    #[test]
    #[should_panic(expected = "Load: operation result not in 1..=1000")]
    fn invalid_result_panics_with_the_result_message() {
        let (lhs, rhs) =
            (Load::try_make(600).unwrap(), Load::try_make(600).unwrap());
        let _ = lhs.wrapping_add(rhs);
    }

    #[test]
    fn raw_result_passes_through() {
        let load = Load::try_make(7).unwrap();
        assert_eq!(load.count_ones(), 3, "{load:?}");
    }

    #[test]
    fn generated_checked_form_rejects_an_invalid_result() {
        let (lhs, small, large) = (
            Load::try_make(600).unwrap(),
            Load::try_make(300).unwrap(),
            Load::try_make(600).unwrap(),
        );
        assert_eq!(lhs.checked_wrapping_add(small).map(Load::raw), Some(900));
        assert_eq!(lhs.checked_wrapping_add(large), None);
    }

    #[test]
    fn generated_checked_form_rejects_where_the_primitive_panics() {
        let (lhs, zero) =
            (Count::try_make(7).unwrap(), Count::try_make(0).unwrap());
        assert_eq!(lhs.checked_wrapping_rem(zero), None, "{lhs:?} % 0");
    }

    #[test]
    fn option_result_is_none_for_an_invalid_value() {
        let (small, large) =
            (Load::try_make(300).unwrap(), Load::try_make(600).unwrap());
        assert_eq!(small.checked_next_power_of_two().map(Load::raw), Some(512));
        assert_eq!(large.checked_next_power_of_two(), None, "{large:?}");
    }

    #[test]
    fn pair_result_validates_its_value() {
        let (lhs, rhs) =
            (Load::try_make(300).unwrap(), Load::try_make(400).unwrap());
        let (sum, overflowed) = lhs.overflowing_add(rhs);
        assert_eq!((sum.raw(), overflowed), (700, false));
    }

    #[test]
    fn associated_function_builds_the_wrapper() {
        let count = Count::try_make(0x1234_5678).unwrap();
        assert_eq!(Count::from_be(count.to_be()), count);
    }

    #[test]
    fn closed_row_builds_without_failing() {
        let (lhs, rhs) =
            (Load::try_make(1).unwrap(), Load::try_make(1000).unwrap());
        assert_eq!(lhs.midpoint(rhs).raw(), 500, "{lhs:?} {rhs:?}");
    }

    #[test]
    fn signed_rows_are_the_signed_trait() {
        let offset = Offset::try_make(-5).unwrap();
        is_signed_core_int::<Offset>();
        assert!(offset.is_negative(), "{offset:?}");
        assert_eq!(offset.abs().raw(), 5);
        assert_eq!(offset.signum().raw(), -1);
    }

    #[test]
    fn unsigned_rows_are_the_unsigned_traits() {
        let load = Load::try_make(512).unwrap();
        is_unsigned_core_int::<Load>();
        assert!(load.is_power_of_two(), "{load:?}");
    }

    #[test]
    fn every_integer_is_the_integer_trait() {
        is_core_int::<Load>();
        is_core_int::<Offset>();
        is_core_int::<Count>();
    }
}

#[cfg(test)]
mod ascii {
    use super::*;

    #[test]
    fn queries_read_the_byte() {
        let (digit, letter) =
            (Byte::try_make(b'7').unwrap(), Byte::try_make(b'q').unwrap());
        is_core_ascii::<Byte>();
        assert!(digit.is_ascii_digit(), "{digit:?}");
        assert!(!letter.is_ascii_digit(), "{letter:?}");
    }

    #[test]
    fn borrowed_argument_compares() {
        let (lower, upper) =
            (Byte::try_make(b'q').unwrap(), Byte::try_make(b'Q').unwrap());
        assert!(lower.eq_ignore_ascii_case(&upper), "{lower:?} {upper:?}");
    }

    #[test]
    #[should_panic(expected = "Lower: operation result not in 97..=122")]
    fn case_conversion_validates() {
        let letter = Lower::try_make(b'q').unwrap();
        let _ = letter.to_ascii_uppercase();
    }
}

#[cfg(test)]
mod conversions {
    use super::*;

    #[test]
    fn try_into_converts_a_value_that_fits() {
        let load = Load::try_make(200).unwrap();
        assert_eq!(to_u8(load), Ok(200), "{load:?}");
    }

    #[test]
    fn try_into_rejects_a_value_that_does_not_fit() {
        let load = Load::try_make(300).unwrap();
        assert_eq!(to_u8(load), Err(()), "{load:?}");
    }

    #[test]
    fn narrow_domain_converts_every_value() {
        let small = Small::try_make(200).unwrap();
        assert_eq!(small.try_into_u8(), Ok(200), "{small:?}");
    }

    #[test]
    fn try_into_trait_uses_the_runtime() {
        let (fits, too_large) =
            (Load::try_make(200).unwrap(), Load::try_make(300).unwrap());
        let fits: Result<u8, ()> = fits.try_into();
        let too_large: Result<u8, ()> = too_large.try_into();
        assert_eq!(fits, Ok(200));
        assert_eq!(too_large, Err(()));
    }
}

#[cfg(test)]
mod counter {
    use super::*;

    #[test]
    fn next_builds_the_successor() {
        let ticket = Ticket::try_make(1).unwrap();
        is_counter::<Ticket>();
        assert_eq!(ticket.next().raw(), 2, "{ticket:?}");
    }

    #[test]
    #[should_panic(expected = "Ticket: operation result not in 1..=3")]
    fn next_panics_past_the_domain() {
        let ticket = Ticket::try_make(3).unwrap();
        let _ = ticket.next();
    }

    #[test]
    fn saturating_next_stays_at_the_domain_end() {
        let ticket = Ticket::try_make(3).unwrap();
        assert_eq!(ticket.saturating_next(), ticket);
    }

    #[test]
    fn checked_next_is_none_at_the_domain_end() {
        let (first, last) =
            (Ticket::try_make(1).unwrap(), Ticket::try_make(3).unwrap());
        assert_eq!(first.checked_next().map(Ticket::raw), Some(2));
        assert_eq!(last.checked_next(), None, "{last:?}");
    }

    #[test]
    #[should_panic(expected = "Serial: arithmetic overflow")]
    fn next_panics_on_overflow() {
        let serial = Serial::try_make(u8::MAX).unwrap();
        let _ = serial.next();
    }

    #[test]
    fn proven_counter_steps_and_saturates() {
        let (before, last) = (
            Serial::try_make(254).unwrap(),
            Serial::try_make(u8::MAX).unwrap(),
        );
        assert_eq!(before.next(), last);
        assert_eq!(last.saturating_next(), last);
        assert_eq!(last.checked_next(), None, "{last:?}");
    }
}

/// Where the runtime's default bodies are not the wrapper's: the forwards
/// stay inherent.
#[cfg(test)]
mod inline {
    use super::*;

    #[test]
    fn strict_forwards_stay_inline() {
        let load = StrictLoad::try_make(7).unwrap();
        assert_not_impl!(StrictLoad: CoreInt);
        assert_eq!(StrictLoad::count_ones(load), 3, "{load:?}");
    }

    #[test]
    fn panic_at_below_anything_forwards_stay_inline() {
        let load = CheckedLoad::try_make(7).unwrap();
        assert_not_impl!(CheckedLoad: CoreInt);
        assert_eq!(CheckedLoad::count_ones(load), 3, "{load:?}");
    }

    #[test]
    fn lax_forwards_stay_inline_and_removable() {
        let load = LaxLoad::try_make(7).unwrap();
        assert_not_impl!(LaxLoad: CoreInt);
        assert_eq!(LaxLoad::count_zeros(load), 13, "{load:?}");
    }
}

#[cfg(test)]
mod bounded {
    use super::*;

    #[test]
    fn publishes_the_domain_through_the_runtime() {
        let (min, max) = span::<Load>();
        assert_eq!((min, max), (1, 1000));
        assert_eq!(<Load as Bounded>::DOMAIN, "1..=1000");
    }

    #[test]
    fn holds_the_inherent_constants() {
        assert_eq!(<Offset as Bounded>::MIN, Offset::MIN);
        assert_eq!(<Offset as Bounded>::MAX, Offset::MAX);
        assert_eq!(<Offset as Bounded>::DOMAIN, Offset::DOMAIN);
    }

    #[test]
    fn no_domain_is_not_bounded() {
        assert_not_impl!(Count: Bounded);
    }
}

/// Without the runtime's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_int::*;
    use crate::*;

    #[test]
    fn forwards_are_no_inherent_methods_under_rt() {
        assert_no_method!(Load, count_ones);
        assert_no_method!(Load, checked_wrapping_add);
        assert_no_method!(Byte, is_ascii_digit);
    }

    #[test]
    fn conversions_are_no_inherent_methods_under_rt() {
        assert_no_method!(Load, try_into_u8);
    }

    #[test]
    fn counter_is_no_inherent_methods_under_rt() {
        assert_no_method!(Ticket, next);
        assert_no_method!(Ticket, checked_next);
    }

    #[test]
    fn lax_removal_removes_the_forward() {
        assert_no_method!(LaxLoad, count_ones);
    }
}
