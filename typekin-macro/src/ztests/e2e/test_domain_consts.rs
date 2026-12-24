//! Accepted extremes and text belong to the published domain.

use typekin::proof::{
    FloatKin,
    IntKin,
};

use crate::fx_domain_consts::*;
use crate::*;

#[cfg(test)]
mod integer {
    use super::*;

    #[test]
    fn single_interval_publishes_its_ends() {
        let min = Retries::DOMAIN.min().unwrap().raw();
        let max = Retries::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 1);
        assert_eq!(max, 10);
        assert_eq!(Retries::DOMAIN.domain_dsl().unwrap(), "1..=10");
    }

    #[test]
    fn union_publishes_its_outer_ends() {
        let min = Gear::DOMAIN.min().unwrap().raw();
        let max = Gear::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 2);
        assert_eq!(max, 9);
        assert_eq!(Gear::DOMAIN.domain_dsl().unwrap(), "2..=4 | 8..10");
    }

    #[test]
    fn holes_at_the_hull_ends_move_the_extremes_inward() {
        let min = Holey::DOMAIN.min().unwrap().raw();
        let max = Holey::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 1);
        assert_eq!(max, 99);
        assert_eq!(
            Holey::DOMAIN.domain_dsl().unwrap(),
            "0..=100 & !{0} & !{100} & !mul(7)"
        );
    }

    #[test]
    fn signed_domain_publishes_a_negative_min() {
        let min = Celsius::DOMAIN.min().unwrap().raw();
        let max = Celsius::DOMAIN.max().unwrap().raw();

        assert_eq!(min, -40);
        assert_eq!(max, 125);
        assert_eq!(Celsius::DOMAIN.domain_dsl().unwrap(), "-40..=125");
    }

    #[test]
    fn unbounded_end_is_the_raw_extreme() {
        let min = Negative::DOMAIN.min().unwrap().raw();
        let max = Negative::DOMAIN.max().unwrap().raw();

        assert_eq!(min, i8::MIN);
        assert_eq!(max, -1);
    }

    #[test]
    fn min_and_max_are_members() {
        let retries = (
            Retries::DOMAIN.min().unwrap().raw(),
            Retries::DOMAIN.max().unwrap().raw(),
        );
        let gear = (
            Gear::DOMAIN.min().unwrap().raw(),
            Gear::DOMAIN.max().unwrap().raw(),
        );
        let holey = (
            Holey::DOMAIN.min().unwrap().raw(),
            Holey::DOMAIN.max().unwrap().raw(),
        );
        let celsius = (
            Celsius::DOMAIN.min().unwrap().raw(),
            Celsius::DOMAIN.max().unwrap().raw(),
        );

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
        let below = Holey::DOMAIN.min().unwrap().raw() - 1;
        let above = Holey::DOMAIN.max().unwrap().raw() + 1;

        assert_eq!(Holey::try_make(below).map(Holey::raw), Err(below));
        assert_eq!(Holey::try_make(above).map(Holey::raw), Err(above));
    }

    #[test]
    fn constants_are_usable_in_const_items() {
        const LOW: Retries = Retries::DOMAIN.min().unwrap();
        const TEXT: &str = Retries::DOMAIN.domain_dsl().unwrap();

        assert_eq!(LOW, Retries::DOMAIN.min().unwrap());
        assert_eq!(TEXT.len(), 6);
    }

    #[test]
    fn generic_type_publishes_them() {
        let min = Tagged::<str>::DOMAIN.min().unwrap().raw();
        let max = Tagged::<str>::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 1);
        assert_eq!(max, 9);
        assert_eq!(Tagged::<str>::DOMAIN.domain_dsl().unwrap(), "1..=9");
    }

    #[test]
    fn safe_storage_publishes_them() {
        let min = DeniedDigit::DOMAIN.min().unwrap().raw();
        let max = DeniedDigit::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 1);
        assert_eq!(max, 9);
    }

    #[test]
    fn visible_field_publishes_them() {
        let min = Visible::DOMAIN.min().unwrap().0;
        let max = Visible::DOMAIN.max().unwrap().0;

        assert_eq!(min, 0);
        assert_eq!(max, 7);
    }

    #[test]
    fn counter_min_is_first() {
        let min = Ticket::DOMAIN.min().unwrap();
        let max = Ticket::DOMAIN.max().unwrap().raw();

        assert_eq!(min, Ticket::FIRST);
        assert_eq!(max, u64::MAX);
    }

    #[test]
    fn nominal_publishes_them() {
        let min = Port::DOMAIN.min().unwrap();
        let max = Port::DOMAIN.max().unwrap();

        assert_eq!(min, Port::try_make(1).unwrap());
        assert_eq!(max, Port::try_make(1023).unwrap());
        assert_eq!(Port::DOMAIN.domain_dsl().unwrap(), "1..=1023");
    }

    #[test]
    fn bitflag_value_type_publishes_them() {
        let min = <ModeValue as IntKin>::DOMAIN.min().unwrap().raw();
        let max = <ModeValue as IntKin>::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 0);
        assert_eq!(max, 7);
        assert_eq!(<ModeValue as IntKin>::DOMAIN.domain_dsl(), Some("0..=7"));
        assert_eq!(ModeValue::MIN.raw(), 1);
        assert_eq!(ModeValue::MAX.raw(), 2);
        assert_eq!(ModeValue::DOMAIN.raw(), 4);
    }
}

#[cfg(test)]
#[cfg(target_pointer_width = "64")]
mod pointer_width_64 {
    use super::*;

    #[test]
    fn usize_max_follows_the_pointer_width() {
        let min = Capacity::DOMAIN.min().unwrap().raw();
        let max = Capacity::DOMAIN.max().unwrap().raw();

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
        let min = Plain::DOMAIN.min().unwrap().raw();
        let max = Plain::DOMAIN.max().unwrap().raw();

        assert_eq!(min, u8::MIN);
        assert_eq!(max, u8::MAX);
    }

    #[test]
    fn signed_publishes_the_raw_extremes() {
        let min = PlainSigned::DOMAIN.min().unwrap().raw();
        let max = PlainSigned::DOMAIN.max().unwrap().raw();

        assert_eq!(min, i16::MIN);
        assert_eq!(max, i16::MAX);
    }

    #[test]
    fn usize_publishes_the_host_extremes() {
        let min = PlainSize::DOMAIN.min().unwrap().raw();
        let max = PlainSize::DOMAIN.max().unwrap().raw();

        assert_eq!(min, usize::MIN);
        assert_eq!(max, usize::MAX);
    }

    #[test]
    fn float_publishes_the_infinities() {
        let min = PlainFloat::DOMAIN.min().unwrap().raw();
        let max = PlainFloat::DOMAIN.max().unwrap().raw();

        assert_eq!(min, f64::NEG_INFINITY);
        assert_eq!(max, f64::INFINITY);
    }
}

#[cfg(test)]
mod absence {
    use super::*;
    use crate::fx_refine::{
        EvenPct,
        Pct,
        PositivePct,
    };

    #[test]
    fn unwritten_domains_have_no_text() {
        assert_eq!(Plain::DOMAIN.domain_dsl(), None);
        assert_eq!(PlainFloat::DOMAIN.domain_dsl(), None);
    }

    #[test]
    fn refinement_uses_accepted_values_not_the_api_hull() {
        assert_eq!(Pct::DOMAIN.max().unwrap().raw(), 63);
        assert_eq!(Pct::DOMAIN.domain_dsl(), Some("..=63"));
        assert_eq!(PositivePct::DOMAIN.min().unwrap().raw(), 1);
    }

    #[test]
    fn callbacks_and_opaque_forms_have_no_extremes() {
        assert!(Odd::DOMAIN.min().is_none());
        assert!(Odd::DOMAIN.max().is_none());
        assert!(PlainOdd::DOMAIN.min().is_none());
        assert!(PlainOdd::DOMAIN.max().is_none());
        assert!(EvenPct::DOMAIN.min().is_none());
        assert!(EvenPct::DOMAIN.max().is_none());
        assert!(Sparse::DOMAIN.min().is_none());
        assert!(Sparse::DOMAIN.max().is_none());
        assert!(Magnitude::DOMAIN.min().is_none());
        assert!(Magnitude::DOMAIN.max().is_none());
        assert!(HalfSteps::DOMAIN.min().is_none());
        assert!(HalfSteps::DOMAIN.max().is_none());
        assert!(Missing::DOMAIN.min().is_none());
        assert!(Missing::DOMAIN.max().is_none());
    }

    #[test]
    fn functions_are_part_of_the_domain_as_written() {
        assert_eq!(Odd::DOMAIN.domain_dsl(), Some("1..=9 & self::is_odd(_)"));
        assert_eq!(PlainOdd::DOMAIN.domain_dsl(), Some("self::is_odd(_)"));
    }

    #[test]
    fn refinement_is_written_with_the_functions_of_both_domains() {
        assert_eq!(
            EvenPct::DOMAIN.domain_dsl(),
            Some("..=50 & self::is_even(_)")
        );
    }

    #[test]
    fn domain_without_known_extremes_is_still_written() {
        assert_eq!(Sparse::DOMAIN.domain_dsl(), Some("count_ones in {3}"));
        assert_eq!(Magnitude::DOMAIN.domain_dsl(), Some("abs in ..=1.0"));
        assert_eq!(
            HalfSteps::DOMAIN.domain_dsl(),
            Some("mul(0.5) & 0.0..=4.0")
        );
        assert_eq!(Missing::DOMAIN.domain_dsl(), Some("is_nan"));
    }

    #[test]
    fn functions_keep_the_path_as_written() {
        assert_eq!(
            paths::Digit::DOMAIN.domain_dsl(),
            Some(
                "1..=9 & super::is_odd_u32(_) & self::small(_) & \
                crate::fx_domain_consts::is_odd_u32(_) & Self::not_seven(_)"
            )
        );
        assert!(paths::Digit::try_make(5).is_ok());
        assert_eq!(paths::Digit::try_make(4).err(), Some(4));
        assert_eq!(paths::Digit::try_make(7).err(), Some(7));
        assert_eq!(paths::Digit::try_make(9).err(), Some(9));
    }
}

#[cfg(test)]
mod float {
    use super::*;

    #[test]
    fn closed_interval_publishes_its_ends() {
        let min = Ratio::DOMAIN.min().unwrap().raw();
        let max = Ratio::DOMAIN.max().unwrap().raw();

        assert_eq!(min, 0.0);
        assert!(min.is_sign_positive(), "{min}");
        assert_eq!(max, 1.0);
        assert_eq!(Ratio::DOMAIN.domain_dsl().unwrap(), "0.0..=1.0");
    }

    #[test]
    fn half_open_interval_publishes_the_value_below_its_end() {
        let max = Fraction::DOMAIN.max().unwrap().raw();

        assert_eq!(Fraction::DOMAIN.min().unwrap().raw(), 0.0);
        assert_eq!(max, 1.0_f64.next_down());
        assert!(Fraction::try_make(max).is_ok(), "{max}");
        assert_eq!(Fraction::DOMAIN.domain_dsl().unwrap(), "0.0..1.0");
    }

    #[test]
    fn half_open_f32_interval_steps_in_f32() {
        let min = Signal::DOMAIN.min().unwrap().raw();
        let max = Signal::DOMAIN.max().unwrap().raw();

        assert_eq!(min, -1.0);
        assert_eq!(max, 1.0_f32.next_down());
        assert!(Signal::try_make(max).is_ok(), "{max}");
    }

    #[test]
    fn excluded_zero_publishes_the_least_subnormal() {
        let min = Positive::DOMAIN.min().unwrap().raw();

        assert_eq!(min, f64::from_bits(1));
        assert!(Positive::try_make(min).is_ok(), "{min}");
        assert_eq!(Positive::DOMAIN.max().unwrap().raw(), 1.0);
    }

    #[test]
    fn unbounded_end_publishes_infinity() {
        let max = Distance::DOMAIN.max().unwrap().raw();

        assert_eq!(max, f64::INFINITY);
        assert!(Distance::try_make(max).is_ok(), "{max}");
    }

    #[test]
    fn domain_admitting_nan_publishes_the_infinities() {
        let min = NotHalf::DOMAIN.min().unwrap().raw();
        let max = NotHalf::DOMAIN.max().unwrap().raw();

        assert_eq!(min, f64::NEG_INFINITY);
        assert_eq!(max, f64::INFINITY);
    }

    #[test]
    fn f32_normal_min_is_min_positive() {
        let min = NormalPositive::DOMAIN.min().unwrap().raw();
        let max = NormalPositive::DOMAIN.max().unwrap().raw();

        assert_eq!(min, f32::MIN_POSITIVE);
        assert!(NormalPositive::try_make(min).is_ok(), "{min}");
        assert_eq!(max, f32::MAX);
    }

    #[test]
    fn negative_zero_alone_is_the_max() {
        let min = NegativeZeroToMinusOne::DOMAIN.min().unwrap().raw();
        let max = NegativeZeroToMinusOne::DOMAIN.max().unwrap().raw();

        assert_eq!(min, -1.0);
        assert_eq!(max, 0.0);
        assert!(max.is_sign_negative(), "{max}");
        assert!(NegativeZeroToMinusOne::try_make(max).is_ok(), "{max}");
    }
}
