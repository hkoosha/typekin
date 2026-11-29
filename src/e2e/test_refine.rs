use crate::fx_refine::*;
use crate::*;

/// Values `domain` admits but `refine` rejects are not accepted.
#[cfg(test)]
mod the_catch {
    use super::*;

    #[test]
    fn try_make_rejects_a_value_outside_refine() {
        let inside = 63;
        let outside = 64;
        let inside_result = Pct::try_make(inside).map(Pct::raw);
        let outside_result = Pct::try_make(outside).map(Pct::raw);

        assert_eq!(inside_result, Ok(inside), "{inside}");
        assert_eq!(outside_result, Err(outside), "{outside}");
    }

    #[test]
    fn parsing_rejects_a_value_outside_refine() {
        let text = "64";
        let parsed = text.parse::<Pct>().map(Pct::raw);

        assert!(parsed.is_err(), "{text}");
    }

    #[test]
    fn callbacks_still_run_beside_refine() {
        let even = 4;
        let odd = 5;
        let above = 52;
        let even_result = EvenPct::try_make(even).map(EvenPct::raw);
        let odd_result = EvenPct::try_make(odd).map(EvenPct::raw);
        let above_result = EvenPct::try_make(above).map(EvenPct::raw);

        assert_eq!(even_result, Ok(even), "{even}");
        assert_eq!(odd_result, Err(odd), "{odd}");
        assert_eq!(above_result, Err(above), "{above}");
    }
}

/// `Pct(u8)`, `domain = ..=100`: what each `refine` makes of `|` and `&`.
#[cfg(test)]
mod worked_example {
    use super::*;

    #[test]
    fn bit_or_stays_inside_a_closed_refine() {
        let lhs = Pct::try_make(0b10_1010);
        let rhs = Pct::try_make(0b01_0101);
        assert!(lhs.is_ok() && rhs.is_ok());
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();

        assert_eq!((lhs | rhs).raw(), 63, "{lhs:?} | {rhs:?}");
    }

    #[test]
    fn bit_and_keeps_a_valid_result_of_a_refine_without_zero() {
        let lhs = PositivePct::try_make(3);
        let rhs = PositivePct::try_make(6);
        assert!(lhs.is_ok() && rhs.is_ok());
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();

        assert_eq!((lhs & rhs).raw(), 2, "{lhs:?} & {rhs:?}");
    }

    /// The failure message names `refine`, which is what is checked.
    #[test]
    #[should_panic(expected = "PositivePct: value not in 1..=100")]
    fn bit_and_validates_a_result_outside_refine() {
        let lhs = PositivePct::try_make(1);
        let rhs = PositivePct::try_make(2);
        assert!(lhs.is_ok() && rhs.is_ok());
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();

        let _ = lhs & rhs;
    }

    #[test]
    fn checked_bit_and_rejects_a_result_outside_refine() {
        let lhs = PositivePct::try_make(1);
        let rhs = PositivePct::try_make(2);
        assert!(lhs.is_ok() && rhs.is_ok());
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();

        assert_eq!(lhs.checked_bitand(rhs), None, "{lhs:?} & {rhs:?}");
    }
}

/// Storage and the values the type holds follow `refine`.
#[cfg(test)]
mod storage {
    use super::*;

    #[test]
    fn refine_without_zero_gives_a_niche() {
        assert_eq!(size_of::<Option<PositivePct>>(), size_of::<PositivePct>());
    }

    #[test]
    fn first_is_the_least_value_of_refine() {
        assert_eq!(Ticket::FIRST.raw(), 10);
    }

    #[test]
    fn saturating_next_stops_at_the_end_of_refine() {
        let last = Ticket::try_make(50);
        assert!(last.is_ok());
        let last = last.unwrap();

        assert_eq!(last.saturating_next().raw(), 50, "{last:?}");
    }

    #[test]
    fn conversions_follow_the_api_domain() {
        assert_no_method!(Permille, into_u8);
        let value = Permille::try_make(100);
        assert!(value.is_ok());

        assert_eq!(value.unwrap().into_u32(), 100);
    }

    #[test]
    fn bitflag_value_rejects_bits_outside_refine() {
        let known = 0b11;
        let outside = 0b100;
        let known_result = AccessValue::try_make(known).map(AccessValue::raw);
        let outside_result =
            AccessValue::try_make(outside).map(AccessValue::raw);

        assert_eq!(known_result, Ok(known), "{known}");
        assert_eq!(outside_result, Err(outside), "{outside}");
    }
}

/// Dependents compile against the API domain.
#[cfg(test)]
mod dependents {
    use super::*;

    #[test]
    fn within_target_of_the_api_domain_converts_every_value() {
        for raw in 0..=63u8 {
            let pct = Pct::try_make(raw);
            assert!(pct.is_ok(), "{raw}");

            assert_eq!(Percent::of(pct.unwrap()).raw(), raw, "{raw}");
        }
    }
}
