use crate::fx_clamped::*;
use crate::*;

/// `make_clamped` on integers: the nearest valid value.
#[cfg(test)]
mod integers {
    use super::*;

    #[test]
    fn make_clamped_raises_a_value_below_the_domain() {
        let below = -51i16;

        assert_eq!(Offset::make_clamped(below).raw(), -50);
        assert_eq!(Offset::make_clamped(i16::MIN).raw(), -50);
    }

    #[test]
    fn make_clamped_lowers_a_value_above_the_domain() {
        let above = 101u8;

        assert_eq!(Percent::make_clamped(above).raw(), 100);
        assert_eq!(Percent::make_clamped(u8::MAX).raw(), 100);
        assert_eq!(Offset::make_clamped(51).raw(), 50);
        assert_eq!(Offset::make_clamped(i16::MAX).raw(), 50);
    }

    #[test]
    fn make_clamped_keeps_a_valid_value() {
        let valid = 42u8;

        assert_eq!(Percent::make_clamped(valid).raw(), valid);
        assert_eq!(Percent::make_clamped(0).raw(), 0);
        assert_eq!(Offset::make_clamped(-50).raw(), -50);
    }

    #[test]
    fn make_clamped_into_a_domain_open_at_the_top() {
        assert_eq!(Count::make_clamped(0).raw(), 1);
        assert_eq!(Count::make_clamped(u64::MAX).raw(), u64::MAX);
    }

    #[test]
    fn make_clamped_follows_refine() {
        let accepted_only = 80u8;

        assert_eq!(Refined::make_clamped(accepted_only).raw(), 63);
    }

    #[test]
    fn make_clamped_stays_below_panic_at_anything() {
        let reporting: Reporting = Reporting::make_clamped(200);

        assert_eq!(reporting.raw(), 100);
    }

    #[test]
    fn make_clamped_is_const() {
        const CLAMPED: Percent = Percent::make_clamped(200);

        assert_eq!(CLAMPED.raw(), 100);
    }
}

/// `from_f64_clamped` on integers: rounded half away from zero, clamped,
/// `None` only for NaN.
#[cfg(test)]
mod from_f64 {
    use super::*;

    #[test]
    fn from_f64_clamped_rejects_nan() {
        assert!(Percent::from_f64_clamped(f64::NAN).is_none());
        assert!(Percent::from_f64_clamped(-f64::NAN).is_none());
    }

    #[test]
    fn from_f64_clamped_clamps_the_infinities() {
        let up = Percent::from_f64_clamped(f64::INFINITY).map(Percent::raw);
        let down = Offset::from_f64_clamped(f64::NEG_INFINITY).map(Offset::raw);

        assert_eq!(up, Some(100));
        assert_eq!(down, Some(-50));
        assert_eq!(
            Percent::from_f64_clamped(f64::NEG_INFINITY).map(Percent::raw),
            Some(0)
        );
        assert_eq!(
            Offset::from_f64_clamped(f64::INFINITY).map(Offset::raw),
            Some(50)
        );
    }

    #[test]
    fn from_f64_clamped_rounds_half_away_from_zero() {
        let rounded =
            |value: f64| Offset::from_f64_clamped(value).map(Offset::raw);

        assert_eq!(rounded(2.5), Some(3));
        assert_eq!(rounded(2.4999999999999996), Some(2));
        assert_eq!(rounded(-2.5), Some(-3));
        assert_eq!(rounded(-2.4999999999999996), Some(-2));
        assert_eq!(rounded(-0.4), Some(0));
        assert_eq!(rounded(0.5), Some(1));
        assert_eq!(rounded(-0.5), Some(-1));
    }

    #[test]
    fn from_f64_clamped_clamps_both_ends() {
        let clamped =
            |value: f64| Percent::from_f64_clamped(value).map(Percent::raw);

        assert_eq!(clamped(-0.6), Some(0));
        assert_eq!(clamped(-1e300), Some(0));
        assert_eq!(clamped(100.4), Some(100));
        assert_eq!(clamped(100.5), Some(100));
        assert_eq!(clamped(1e300), Some(100));
    }

    #[test]
    fn from_f64_clamped_keeps_wide_whole_values() {
        let exact = 2f64.powi(60);
        let clamped =
            |value: f64| Count::from_f64_clamped(value).map(Count::raw);

        assert_eq!(clamped(exact), Some(1 << 60));
        assert_eq!(clamped(1e30), Some(u64::MAX));
        assert_eq!(clamped(0.4), Some(1));
    }

    #[test]
    fn from_f64_clamped_is_const() {
        const ROUNDED: Option<Percent> = Percent::from_f64_clamped(99.5);

        assert_eq!(ROUNDED.map(Percent::raw), Some(100));
    }
}

/// `make_clamped` on floats: the nearest valid number; NaN panics.
#[cfg(test)]
mod floats {
    use super::*;

    #[test]
    fn make_clamped_clamps_both_ends() {
        let below = -1.0;
        let above = 2.0;

        assert_eq!(Unit::make_clamped(below).raw(), 0.0);
        assert_eq!(Unit::make_clamped(above).raw(), 1.0);
        assert_eq!(Unit::make_clamped(f64::NEG_INFINITY).raw(), 0.0);
        assert_eq!(Unit::make_clamped(f64::INFINITY).raw(), 1.0);
    }

    #[test]
    fn make_clamped_keeps_a_valid_number() {
        let valid = 0.25;

        assert_eq!(Unit::make_clamped(valid).raw(), valid);
    }

    #[test]
    fn make_clamped_stops_before_an_exclusive_end() {
        let one = 1.0;

        assert_eq!(Fraction::make_clamped(one).raw(), 1.0_f64.next_down());
    }

    #[test]
    fn make_clamped_clamps_an_f32() {
        let below = -2.0f32;

        assert_eq!(Signal::make_clamped(below).raw(), -1.0);
        assert_eq!(Signal::make_clamped(f32::MAX).raw(), 1.0);
    }

    #[test]
    fn make_clamped_keeps_an_infinite_end() {
        let negative = -5.0;

        assert_eq!(Distance::make_clamped(negative).raw(), 0.0);
        assert_eq!(Distance::make_clamped(f64::INFINITY).raw(), f64::INFINITY);
    }

    #[test]
    #[should_panic(expected = "Unit: value not in 0.0..=1.0")]
    fn make_clamped_panics_on_nan() {
        let _ = Unit::make_clamped(f64::NAN);
    }

    #[test]
    fn make_clamped_is_const() {
        const CLAMPED: Unit = Unit::make_clamped(3.0);

        assert_eq!(CLAMPED.raw(), 1.0);
    }
}

/// No clamping where there is no single nearest valid value, or where it
/// is turned off.
#[cfg(test)]
mod absence {
    use super::*;
    use crate::assert_no_associated_fn;

    #[test]
    fn holey_domain_has_no_clamping() {
        assert_no_associated_fn!(Holey, make_clamped);
        assert_no_associated_fn!(Holey, from_f64_clamped);
    }

    #[test]
    fn callbacks_have_no_clamping() {
        assert_no_associated_fn!(Called, make_clamped);
        assert_no_associated_fn!(Called, from_f64_clamped);
    }

    #[test]
    fn no_domain_has_no_clamping() {
        assert_no_associated_fn!(Plain, make_clamped);
        assert_no_associated_fn!(Plain, from_f64_clamped);
    }

    #[test]
    fn nominal_has_no_clamping() {
        assert_no_associated_fn!(Id, make_clamped);
        assert_no_associated_fn!(Id, from_f64_clamped);
    }

    #[test]
    fn circular_has_no_clamping() {
        assert_no_associated_fn!(Degrees, make_clamped);
        assert_no_associated_fn!(Degrees, from_f64_clamped);
    }

    #[test]
    fn without_fn_make_clamped_keeps_from_f64_clamped() {
        let rounded = Unclamped::from_f64_clamped(7.5).map(Unclamped::raw);

        assert_no_associated_fn!(Unclamped, make_clamped);
        assert_eq!(rounded, Some(8));
    }

    #[test]
    fn bitflag_value_has_no_clamping() {
        assert_no_associated_fn!(ModeValue, make_clamped);
        assert_no_associated_fn!(ModeValue, from_f64_clamped);
    }

    #[test]
    fn holey_float_domain_has_no_clamping() {
        assert_no_associated_fn!(NotHalf, make_clamped);
    }

    #[test]
    fn float_without_domain_has_no_clamping() {
        assert_no_associated_fn!(Meters, make_clamped);
    }

    #[test]
    fn float_has_no_from_f64_clamped() {
        assert_no_associated_fn!(Unit, from_f64_clamped);
    }

    #[test]
    fn float_below_panic_at_anything_has_no_make_clamped() {
        assert_no_associated_fn!(ReportingUnit, make_clamped);
    }
}
