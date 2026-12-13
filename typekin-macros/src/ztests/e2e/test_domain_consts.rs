//! `MIN`, `MAX`, and `DOMAIN`: the smallest and the largest valid value
//! and the domain as written, published where typekin finds them at
//! expansion, and absent where it cannot or is told not to.

use crate::fx_domain_consts::*;
use crate::*;

#[cfg(test)]
mod integer {
    use super::*;

    #[test]
    fn single_interval_publishes_its_ends() {
        let min = Retries::MIN.raw();
        let max = Retries::MAX.raw();

        assert_eq!(min, 1);
        assert_eq!(max, 10);
        assert_eq!(Retries::DOMAIN, "1..=10");
    }

    #[test]
    fn union_publishes_its_outer_ends() {
        let min = Gear::MIN.raw();
        let max = Gear::MAX.raw();

        assert_eq!(min, 2);
        assert_eq!(max, 9);
        assert_eq!(Gear::DOMAIN, "2..=4 | 8..10");
    }

    #[test]
    fn holes_at_the_hull_ends_move_the_extremes_inward() {
        let min = Holey::MIN.raw();
        let max = Holey::MAX.raw();

        assert_eq!(min, 1);
        assert_eq!(max, 99);
        assert_eq!(Holey::DOMAIN, "0..=100 & !{0} & !{100} & !mul(7)");
    }

    #[test]
    fn signed_domain_publishes_a_negative_min() {
        let min = Celsius::MIN.raw();
        let max = Celsius::MAX.raw();

        assert_eq!(min, -40);
        assert_eq!(max, 125);
        assert_eq!(Celsius::DOMAIN, "-40..=125");
    }

    #[test]
    fn unbounded_end_is_the_raw_extreme() {
        let min = Negative::MIN.raw();
        let max = Negative::MAX.raw();

        assert_eq!(min, i8::MIN);
        assert_eq!(max, -1);
    }

    #[test]
    fn min_and_max_are_members() {
        let retries = (Retries::MIN.raw(), Retries::MAX.raw());
        let gear = (Gear::MIN.raw(), Gear::MAX.raw());
        let holey = (Holey::MIN.raw(), Holey::MAX.raw());
        let celsius = (Celsius::MIN.raw(), Celsius::MAX.raw());

        assert!(Retries::try_make(retries.0).is_ok(), "{retries:?}");
        assert!(Retries::try_make(retries.1).is_ok(), "{retries:?}");
        assert!(Gear::try_make(gear.0).is_ok(), "{gear:?}");
        assert!(Gear::try_make(gear.1).is_ok(), "{gear:?}");
        assert!(Holey::try_make(holey.0).is_ok(), "{holey:?}");
        assert!(Holey::try_make(holey.1).is_ok(), "{holey:?}");
        assert!(Celsius::try_make(celsius.0).is_ok(), "{celsius:?}");
        assert!(Celsius::try_make(celsius.1).is_ok(), "{celsius:?}");
    }

    #[test]
    fn neighbors_outside_the_extremes_are_rejected() {
        let below = Holey::MIN.raw() - 1;
        let above = Holey::MAX.raw() + 1;

        assert_eq!(Holey::try_make(below).map(Holey::raw), Err(below));
        assert_eq!(Holey::try_make(above).map(Holey::raw), Err(above));
    }

    #[test]
    fn constants_are_usable_in_const_items() {
        const LOW: Retries = Retries::MIN;
        const TEXT: &str = Retries::DOMAIN;

        assert_eq!(LOW, Retries::MIN);
        assert_eq!(TEXT.len(), 6);
    }

    #[test]
    fn generic_wrapper_publishes_them() {
        let min = Tagged::<str>::MIN.raw();
        let max = Tagged::<str>::MAX.raw();

        assert_eq!(min, 1);
        assert_eq!(max, 9);
        assert_eq!(Tagged::<str>::DOMAIN, "1..=9");
    }

    #[test]
    fn safe_storage_publishes_them() {
        let min = DeniedDigit::MIN.raw();
        let max = DeniedDigit::MAX.raw();

        assert_eq!(min, 1);
        assert_eq!(max, 9);
    }

    #[test]
    fn visible_field_publishes_them() {
        let min = Visible::MIN.0;
        let max = Visible::MAX.0;

        assert_eq!(min, 0);
        assert_eq!(max, 7);
    }

    #[test]
    fn counter_min_is_first() {
        let min = Ticket::MIN;
        let max = Ticket::MAX.raw();

        assert_eq!(min, Ticket::FIRST);
        assert_eq!(max, u64::MAX);
    }

    #[test]
    fn nominal_publishes_them_on_request() {
        let min = Port::MIN;
        let max = Port::MAX;

        assert_eq!(min, Port::try_make(1).unwrap());
        assert_eq!(max, Port::try_make(1023).unwrap());
        assert_eq!(Port::DOMAIN, "1..=1023");
    }

    #[test]
    fn bitflag_value_type_publishes_them_on_request() {
        let min = ModeValue::MIN.raw();
        let max = ModeValue::MAX.raw();

        assert_eq!(min, 0);
        assert_eq!(max, 3);
        assert_eq!(ModeValue::DOMAIN, "0..=3");
    }
}

#[cfg(test)]
#[cfg(target_pointer_width = "64")]
mod pointer_width_64 {
    use super::*;

    #[test]
    fn usize_max_follows_the_pointer_width() {
        let min = Capacity::MIN.raw();
        let max = Capacity::MAX.raw();

        assert_eq!(min, 1);
        assert_eq!(max, 4_294_967_296);
        assert!(Capacity::try_make(max).is_ok(), "{max}");
    }
}

#[cfg(test)]
mod unvalidated {
    use super::*;

    #[test]
    fn unsigned_publishes_the_raw_extremes() {
        let min = Plain::MIN.raw();
        let max = Plain::MAX.raw();

        assert_eq!(min, u8::MIN);
        assert_eq!(max, u8::MAX);
    }

    #[test]
    fn signed_publishes_the_raw_extremes() {
        let min = PlainSigned::MIN.raw();
        let max = PlainSigned::MAX.raw();

        assert_eq!(min, i16::MIN);
        assert_eq!(max, i16::MAX);
    }

    #[test]
    fn usize_publishes_the_host_extremes() {
        let min = PlainSize::MIN.raw();
        let max = PlainSize::MAX.raw();

        assert_eq!(min, usize::MIN);
        assert_eq!(max, usize::MAX);
    }

    #[test]
    fn float_publishes_the_infinities() {
        let min = PlainFloat::MIN.raw();
        let max = PlainFloat::MAX.raw();

        assert_eq!(min, f64::NEG_INFINITY);
        assert_eq!(max, f64::INFINITY);
    }
}

#[cfg(test)]
// The absence checks name constants (`MIN`) where a function would go.
#[allow(non_snake_case)]
mod absence {
    use super::*;
    use crate::assert_no_associated_fn;

    #[test]
    fn without_domain_consts_publishes_none() {
        assert_no_associated_fn!(Quiet, MIN);
        assert_no_associated_fn!(Quiet, MAX);
        assert_no_associated_fn!(Quiet, DOMAIN);
    }

    #[test]
    fn no_domain_publishes_no_domain() {
        assert_no_associated_fn!(Plain, DOMAIN);
        assert_no_associated_fn!(PlainSigned, DOMAIN);
        assert_no_associated_fn!(PlainSize, DOMAIN);
        assert_no_associated_fn!(PlainFloat, DOMAIN);
    }

    #[test]
    fn without_domain_consts_publishes_none_without_a_domain() {
        assert_no_associated_fn!(PlainQuiet, MIN);
        assert_no_associated_fn!(PlainQuiet, MAX);
        assert_no_associated_fn!(PlainQuiet, DOMAIN);
    }

    #[test]
    fn callback_without_a_domain_publishes_none() {
        assert_no_associated_fn!(PlainOdd, MIN);
        assert_no_associated_fn!(PlainOdd, MAX);
        assert_no_associated_fn!(PlainOdd, DOMAIN);
    }

    #[test]
    fn callback_publishes_none_by_default() {
        assert_no_associated_fn!(Odd, MIN);
        assert_no_associated_fn!(Odd, MAX);
        assert_no_associated_fn!(Odd, DOMAIN);
    }

    #[test]
    fn domain_without_a_form_publishes_none_by_default() {
        assert_no_associated_fn!(Sparse, MIN);
        assert_no_associated_fn!(Sparse, MAX);
        assert_no_associated_fn!(Sparse, DOMAIN);
    }

    #[test]
    fn float_lens_publishes_none_by_default() {
        assert_no_associated_fn!(Magnitude, MIN);
        assert_no_associated_fn!(Magnitude, MAX);
        assert_no_associated_fn!(Magnitude, DOMAIN);
    }

    #[test]
    fn bitflag_value_type_publishes_none_by_default() {
        assert_no_associated_fn!(AccessValue, MIN);
        assert_no_associated_fn!(AccessValue, MAX);
        assert_no_associated_fn!(AccessValue, DOMAIN);
    }

    #[test]
    fn nominal_publishes_none_by_default() {
        assert_no_associated_fn!(Socket, MIN);
        assert_no_associated_fn!(Socket, MAX);
        assert_no_associated_fn!(Socket, DOMAIN);
    }
}

#[cfg(test)]
mod float {
    use super::*;

    #[test]
    fn closed_interval_publishes_its_ends() {
        let min = Ratio::MIN.raw();
        let max = Ratio::MAX.raw();

        assert_eq!(min, 0.0);
        assert!(min.is_sign_positive(), "{min}");
        assert_eq!(max, 1.0);
        assert_eq!(Ratio::DOMAIN, "0.0..=1.0");
    }

    #[test]
    fn half_open_interval_publishes_the_value_below_its_end() {
        let max = Fraction::MAX.raw();

        assert_eq!(Fraction::MIN.raw(), 0.0);
        assert_eq!(max, 1.0_f64.next_down());
        assert!(Fraction::try_make(max).is_ok(), "{max}");
        assert_eq!(Fraction::DOMAIN, "0.0..1.0");
    }

    #[test]
    fn half_open_f32_interval_steps_in_f32() {
        let min = Signal::MIN.raw();
        let max = Signal::MAX.raw();

        assert_eq!(min, -1.0);
        assert_eq!(max, 1.0_f32.next_down());
        assert!(Signal::try_make(max).is_ok(), "{max}");
    }

    #[test]
    fn excluded_zero_publishes_the_least_subnormal() {
        let min = Positive::MIN.raw();

        assert_eq!(min, f64::from_bits(1));
        assert!(Positive::try_make(min).is_ok(), "{min}");
        assert_eq!(Positive::MAX.raw(), 1.0);
    }

    #[test]
    fn unbounded_end_publishes_infinity() {
        let max = Distance::MAX.raw();

        assert_eq!(max, f64::INFINITY);
        assert!(Distance::try_make(max).is_ok(), "{max}");
    }

    #[test]
    fn domain_admitting_nan_publishes_the_infinities() {
        let min = NotHalf::MIN.raw();
        let max = NotHalf::MAX.raw();

        assert_eq!(min, f64::NEG_INFINITY);
        assert_eq!(max, f64::INFINITY);
    }

    #[test]
    fn f32_normal_min_is_min_positive() {
        let min = NormalPositive::MIN.raw();
        let max = NormalPositive::MAX.raw();

        assert_eq!(min, f32::MIN_POSITIVE);
        assert!(NormalPositive::try_make(min).is_ok(), "{min}");
        assert_eq!(max, f32::MAX);
    }

    #[test]
    fn negative_zero_alone_is_the_max() {
        let min = NegativeZeroToMinusOne::MIN.raw();
        let max = NegativeZeroToMinusOne::MAX.raw();

        assert_eq!(min, -1.0);
        assert_eq!(max, 0.0);
        assert!(max.is_sign_negative(), "{max}");
        assert!(NegativeZeroToMinusOne::try_make(max).is_ok(), "{max}");
    }
}
