use typekin::prelude::*;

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

/// `refine = [domain = SET, valid = CALLBACKS]`: callbacks only the
/// accepted domain runs, and a set they may carry outside `domain`.
#[cfg(test)]
mod callbacks {
    use super::*;

    #[test]
    fn callback_narrows_the_accepted_domain() {
        let prime = 7;
        let composite = 4;
        let prime_result = Prime::try_make(prime).map(Prime::raw);
        let composite_result = Prime::try_make(composite).map(Prime::raw);

        assert_eq!(prime_result, Ok(prime), "{prime}");
        assert_eq!(composite_result, Err(composite), "{composite}");
    }

    #[test]
    fn domain_still_rejects_beside_a_callback() {
        let above = 101;
        let result = Prime::try_make(above).map(Prime::raw);

        assert_eq!(result, Err(above), "{above}");
    }

    #[test]
    #[should_panic(
        expected = "Prime: value not in 2..=100 or rejected by is_prime"
    )]
    fn failure_message_names_the_callback() {
        let two = Prime::try_make(2);
        assert!(two.is_ok());
        let two = two.unwrap();

        let _ = two + two;
    }

    #[test]
    fn set_and_callback_narrow_together() {
        let prime = 47;
        let large_prime = 53;
        let composite = 49;
        let prime_result = SmallPrime::try_make(prime).map(SmallPrime::raw);
        let large_result =
            SmallPrime::try_make(large_prime).map(SmallPrime::raw);
        let composite_result =
            SmallPrime::try_make(composite).map(SmallPrime::raw);

        assert_eq!(prime_result, Ok(prime), "{prime}");
        assert_eq!(large_result, Err(large_prime), "{large_prime}");
        assert_eq!(composite_result, Err(composite), "{composite}");
    }

    #[test]
    fn set_outside_domain_accepts_nothing_outside_domain() {
        let zero = 0;
        let one = 1;
        let zero_result = SmallPrime::try_make(zero).map(SmallPrime::raw);
        let one_result = SmallPrime::try_make(one).map(SmallPrime::raw);

        assert_eq!(zero_result, Err(zero), "{zero}");
        assert_eq!(one_result, Err(one), "{one}");
    }

    #[test]
    fn negative_values_outside_domain_are_rejected() {
        let negative = -5;
        let inside = 30;
        let outside_set = 60;
        let negative_result = Natural::try_make(negative).map(Natural::raw);
        let inside_result = Natural::try_make(inside).map(Natural::raw);
        let outside_result = Natural::try_make(outside_set).map(Natural::raw);

        assert_eq!(negative_result, Err(negative), "{negative}");
        assert_eq!(inside_result, Ok(inside), "{inside}");
        assert_eq!(outside_result, Err(outside_set), "{outside_set}");
    }

    /// 65536 values outside `domain`, the most a proof walks, compile.
    #[test]
    fn set_at_the_limit_validates() {
        let last = 100;
        let first_outside = 101;
        let last_result = Bounded::try_make(last).map(Bounded::raw);
        let outside_result = Bounded::try_make(first_outside).map(Bounded::raw);

        assert_eq!(last_result, Ok(last), "{last}");
        assert_eq!(outside_result, Err(first_outside), "{first_outside}");
    }

    #[test]
    fn generic_type_validates_through_its_callback() {
        let prime = 7;
        let composite = 4;
        let prime_result =
            TaggedPrime::<()>::try_make(prime).map(TaggedPrime::raw);
        let composite_result =
            TaggedPrime::<()>::try_make(composite).map(TaggedPrime::raw);

        assert_eq!(prime_result, Ok(prime), "{prime}");
        assert_eq!(composite_result, Err(composite), "{composite}");
    }

    /// No value lies outside `domain`, so nothing calls the callback in a
    /// constant.
    #[test]
    fn callback_without_values_outside_domain_needs_no_const() {
        let even = 4;
        let odd = 5;
        let even_result = RuntimeEven::try_make(even).map(RuntimeEven::raw);
        let odd_result = RuntimeEven::try_make(odd).map(RuntimeEven::raw);

        assert_eq!(even_result, Ok(even), "{even}");
        assert_eq!(odd_result, Err(odd), "{odd}");
    }

    #[test]
    fn bitflag_value_rejects_bits_its_callback_rejects() {
        let single = 0b10;
        let both = 0b11;
        let single_result = ModeValue::try_make(single).map(ModeValue::raw);
        let both_result = ModeValue::try_make(both).map(ModeValue::raw);

        assert_eq!(single_result, Ok(single), "{single}");
        assert_eq!(both_result, Err(both), "{both}");
    }

    /// The callback blocks the proof that `|` stays inside `..=63`.
    #[test]
    fn checked_bit_or_validates_against_the_callback() {
        let lhs = Digit::try_make(8);
        let rhs = Digit::try_make(3);
        assert!(lhs.is_ok() && rhs.is_ok());
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();

        assert_eq!(lhs.checked_bitor(rhs), None, "{lhs:?} | {rhs:?}");
    }

    #[test]
    #[should_panic(
        expected = "Digit: value not in ..=63 or rejected by below_ten"
    )]
    fn bit_or_panics_on_a_result_the_callback_rejects() {
        let lhs = Digit::try_make(8);
        let rhs = Digit::try_make(3);
        assert!(lhs.is_ok() && rhs.is_ok());
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();

        let _ = lhs | rhs;
    }

    /// Storage follows the `refine` set; callbacks are opaque to it.
    #[test]
    fn set_without_zero_gives_a_niche() {
        assert_eq!(
            size_of::<Option<NonZeroPrime>>(),
            size_of::<NonZeroPrime>()
        );
    }

    /// `Factor` proves both sources from the forms they publish, which
    /// their `refine` callbacks leave out.
    #[test]
    fn within_target_of_the_api_domain_takes_both_sources() {
        let prime = Prime::try_make(97);
        let small = SmallPrime::try_make(2);
        assert!(prime.is_ok() && small.is_ok());
        let prime = prime.unwrap();
        let small = small.unwrap();

        assert_eq!(Factor::of(prime).raw(), 97, "{prime:?}");
        assert_eq!(Factor::of(small).raw(), 2, "{small:?}");
    }
}

/// The proof that nothing outside `domain` is accepted runs the accepted
/// validation's callbacks in its order: the root's, then `refine`'s.
#[cfg(test)]
mod escape_proof {
    use super::*;

    #[test]
    fn root_callback_rejecting_the_escapes_compiles() {
        let raw = 40;

        let even = EvenFifty::try_make(raw).map(EvenFifty::raw);

        assert_eq!(even, Ok(raw), "{raw}");
    }

    #[test]
    fn escape_the_root_callback_rejects_is_not_accepted() {
        let raw = 102;

        let even = EvenFifty::try_make(raw);

        assert_eq!(even.unwrap_err(), raw, "{raw}");
    }
}
