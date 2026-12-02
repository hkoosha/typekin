use typekin::rt::prelude::*;

use crate::fx_rt_float::*;
use crate::*;

#[cfg(test)]
mod core_float {
    use super::*;

    #[test]
    fn valid_result_builds() {
        let ratio = Ratio::try_make(0.25).unwrap();
        is_core_float::<Ratio>();
        assert!(ratio.next_up().raw() > 0.25, "{ratio:?}");
    }

    #[test]
    #[should_panic(expected = "Ratio: operation result not in")]
    fn invalid_result_panics_with_the_result_message() {
        let ratio = Ratio::try_make(0.5).unwrap();
        let _ = ratio.recip();
    }

    #[test]
    fn checked_form_rejects_an_invalid_result() {
        let (half, one) =
            (Ratio::try_make(0.5).unwrap(), Ratio::try_make(1.0).unwrap());
        assert_eq!(half.checked_recip(), None, "{half:?}");
        assert_eq!(one.checked_recip().map(Ratio::raw), Some(1.0));
    }

    #[test]
    fn raw_results_pass_through() {
        let ratio = Ratio::try_make(0.5).unwrap();
        assert_eq!(ratio.to_bits(), 0.5f64.to_bits());
        assert_eq!(ratio.classify(), core::num::FpCategory::Normal);
    }

    #[test]
    fn decided_query_answers() {
        let ratio = Ratio::try_make(0.5).unwrap();
        assert!(!ratio.is_nan(), "{ratio:?}");
    }

    #[test]
    fn constants_are_the_primitive_ones() {
        assert_eq!(Ratio::MANTISSA_DIGITS, f64::MANTISSA_DIGITS);
        assert_eq!(Unit::MANTISSA_DIGITS, f32::MANTISSA_DIGITS);
        assert_eq!(radix::<Ratio>(), 2);
    }

    #[test]
    fn borrowed_receiver_compares() {
        let (low, high) = (Reading::make(1.0), Reading::make(2.0));
        assert_eq!(low.total_cmp(&high), core::cmp::Ordering::Less);
    }

    #[test]
    fn f32_rows_follow_the_raw_type() {
        let unit = Unit::try_make(-0.5).unwrap();
        assert_eq!(unit.abs().raw(), 0.5);
        assert_eq!(unit.signum().raw(), -1.0);
    }
}

/// `min`, `max`, and `clamp`: the runtime's without `Ord`, `Ord`'s with it.
#[cfg(test)]
mod unordered {
    use super::*;

    #[test]
    fn wrapper_without_ord_takes_the_runtime_ones() {
        let (low, high) = (Reading::make(1.0), Reading::make(2.0));
        is_unordered::<Reading>();
        assert_eq!(low.max(high).raw(), 2.0);
        assert_eq!(low.min(high).raw(), 1.0);
    }

    #[test]
    fn wrapper_with_ord_takes_ord_ones() {
        let (low, high) = (
            Ratio::try_make(0.25).unwrap(),
            Ratio::try_make(0.75).unwrap(),
        );
        assert_not_impl!(Ratio: CoreFloatUnordered);
        assert_eq!(low.max(high), high);
    }
}

#[cfg(test)]
mod float_math {
    use super::*;

    #[test]
    fn valid_result_builds() {
        let fraction = Fraction::try_make(0.25).unwrap();
        is_float_math_std::<Fraction>();
        assert_eq!(fraction.sqrt().raw(), 0.5);
        assert_eq!(fraction.round().raw(), 0.0);
    }

    #[test]
    #[should_panic(expected = "Fraction: operation result not in")]
    fn invalid_std_result_panics_with_the_result_message() {
        let fraction = Fraction::try_make(0.5).unwrap();
        let _ = fraction.exp();
    }

    #[test]
    fn checked_std_form_rejects_an_invalid_result() {
        let (zero, half) = (
            Fraction::try_make(0.0).unwrap(),
            Fraction::try_make(0.5).unwrap(),
        );
        assert_eq!(zero.checked_sin().map(Fraction::raw), Some(0.0));
        assert_eq!(half.checked_exp(), None, "{half:?}");
    }

    #[test]
    fn pair_result_validates_both() {
        let fraction = Fraction::try_make(0.0).unwrap();
        let (sin, cos) = fraction.sin_cos();
        assert_eq!((sin.raw(), cos.raw()), (0.0, 1.0));
    }
}

#[cfg(test)]
mod conversions {
    use super::*;

    #[test]
    fn try_into_converts_an_exact_value() {
        let (one, half) =
            (Ratio::try_make(1.0).unwrap(), Ratio::try_make(0.5).unwrap());
        assert_eq!(one.try_into_u8(), Ok(1));
        assert_eq!(half.try_into_u8(), Err(()));
    }
}

/// Where the runtime's default bodies are not the wrapper's: the forwards
/// stay inherent.
#[cfg(test)]
mod inline {
    use super::*;

    #[test]
    fn strict_forwards_stay_inline() {
        let fraction = StrictFraction::try_make(0.25).unwrap();
        assert_not_impl!(StrictFraction: CoreFloat);
        assert_not_impl!(StrictFraction: FloatMath);
        assert_eq!(StrictFraction::sqrt(fraction).raw(), 0.5);
    }
}

#[cfg(test)]
mod bounded {
    use super::*;
    use crate::fx_rt_int::span;

    #[test]
    fn publishes_the_domain_through_the_runtime() {
        let (min, max) = span::<Ratio>();
        assert_eq!((min, max), (0.0, 1.0));
        assert_eq!(<Ratio as Bounded>::DOMAIN, "0.0..=1.0");
    }

    #[test]
    fn no_domain_is_not_bounded() {
        assert_not_impl!(Reading: Bounded);
    }
}

/// Without the runtime's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_rt_float::*;
    use crate::*;

    #[test]
    fn forwards_are_no_inherent_methods_under_rt() {
        assert_no_method!(Ratio, recip);
        assert_no_method!(Reading, max);
        assert_no_method!(Fraction, sqrt);
        assert_no_method!(Fraction, sin);
    }
}
