use typekin::prelude::*;

use crate::fx_facet_float::*;
use crate::*;

#[cfg(test)]
mod core_float {
    use super::*;

    #[test]
    fn valid_result_builds() {
        let ratio = Ratio::try_make(0.25).unwrap();
        is_core_float::<Ratio>();
        assert!(CoreFloat::next_up(ratio).raw() > 0.25, "{ratio:?}");
    }

    #[test]
    #[should_panic(expected = "Ratio: operation result not in")]
    fn invalid_result_panics_with_the_result_message() {
        let ratio = Ratio::try_make(0.5).unwrap();
        let _ = CoreFloat::recip(ratio);
    }

    #[test]
    fn checked_form_rejects_an_invalid_result() {
        let (half, one) =
            (Ratio::try_make(0.5).unwrap(), Ratio::try_make(1.0).unwrap());
        assert_eq!(CoreFloat::checked_recip(half), None, "{half:?}");
        assert_eq!(CoreFloat::checked_recip(one).map(Ratio::raw), Some(1.0));
    }

    #[test]
    fn raw_results_pass_through() {
        let ratio = Ratio::try_make(0.5).unwrap();
        assert_eq!(CoreFloat::to_bits(ratio), 0.5f64.to_bits());
        assert_eq!(CoreFloat::classify(ratio), core::num::FpCategory::Normal);
    }

    #[test]
    fn decided_query_answers() {
        let ratio = Ratio::try_make(0.5).unwrap();
        assert!(!CoreFloat::is_nan(ratio), "{ratio:?}");
    }

    #[test]
    fn borrowed_receiver_compares() {
        let (low, high) = (Reading::make(1.0), Reading::make(2.0));
        assert_eq!(low.total_cmp(&high), core::cmp::Ordering::Less);
    }

    #[test]
    fn widening_preserves_the_exact_f32_value() {
        let raw = 0.1_f32;
        let value = Unit::try_make(raw).unwrap();
        assert_eq!(IntoF64::into_f64(value), f64::from(raw));
        assert_eq!(IntoF32::into_f32(value), raw);
        assert_not_impl!(Unit: IntoU32);
        assert_not_impl!(Reading: IntoF32);
    }

    #[test]
    fn f32_rows_follow_the_raw_type() {
        let unit = Unit::try_make(-0.5).unwrap();
        assert_eq!(CoreFloat::abs(unit).raw(), 0.5);
        assert_eq!(CoreFloat::signum(unit).raw(), -1.0);
    }
}

/// `min`, `max`, and `clamp`: the facet module's without `Ord`, `Ord`'s with
/// it.
#[cfg(test)]
mod unordered {
    use super::*;

    #[test]
    fn type_without_ord_takes_the_facet_ones() {
        let (low, high) = (Reading::make(1.0), Reading::make(2.0));
        is_unordered::<Reading>();
        assert_eq!(CoreFloatUnordered::max(low, high).raw(), 2.0);
        assert_eq!(CoreFloatUnordered::min(low, high).raw(), 1.0);
    }

    #[test]
    fn type_with_ord_takes_ord_ones() {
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
        assert_eq!(FloatMath::round(fraction).raw(), 0.0);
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
        assert_eq!(TryIntoPrim::try_into_u8(one), Ok(1));
        assert_eq!(TryIntoPrim::try_into_u8(half), Err(()));
    }
}

#[cfg(test)]
mod extremes {
    use super::*;

    #[test]
    fn publishes_the_accepted_domain_with_facet() {
        let domain = Ratio::DOMAIN;

        assert_eq!(domain.min().unwrap().raw(), 0.0);
        assert_eq!(domain.max().unwrap().raw(), 1.0);
        assert_eq!(domain.domain_dsl(), Some("0.0..=1.0"));
    }
}

/// Without the facet module's traits in scope: what remains inherent.
#[cfg(test)]
mod inherent {
    use crate::fx_facet_float::*;
    use crate::*;

    #[test]
    fn non_const_forwards_need_their_traits() {
        assert_no_method!(Fraction, sqrt);
        assert_no_method!(Fraction, sin);
    }
}

/// Without the facet module's traits in scope, and without const traits: the
/// `const` methods are inherent.
#[cfg(all(test, not(feature = "nightly")))]
mod stable_inherent {
    use crate::fx_facet_float::*;
    use crate::*;

    #[test]
    fn stable_forwards_are_inherent_and_const() {
        const fn reciprocal(value: Ratio) -> Ratio {
            return value.recip();
        }
        const HIGH: Reading = Reading::make(1.0).max(Reading::make(2.0));
        const fn rounded(value: Fraction) -> Fraction {
            return value.round();
        }

        assert_eq!(reciprocal(Ratio::try_make(1.0).unwrap()).raw(), 1.0);
        assert_eq!(HIGH.raw(), 2.0);
        assert_eq!(rounded(Fraction::try_make(0.25).unwrap()).raw(), 0.0);
    }

    #[test]
    fn total_cmp_needs_its_trait() {
        assert_no_method!(Reading, total_cmp);
    }
}

/// With the feature `nightly` the facet module's traits are `const`, so the
/// shared methods work in constants.
#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn facet_forwards_are_const() {
        const fn reciprocal(value: Ratio) -> Ratio {
            return value.recip();
        }
        const HIGH: Reading =
            CoreFloatUnordered::max(Reading::make(1.0), Reading::make(2.0));

        assert_eq!(reciprocal(Ratio::try_make(1.0).unwrap()).raw(), 1.0);
        assert_eq!(HIGH.raw(), 2.0);
    }

    #[test]
    fn total_cmp_is_inherent_and_const() {
        const ORDER: core::cmp::Ordering =
            Reading::make(-0.0).total_cmp(&Reading::make(0.0));

        assert_eq!(ORDER, core::cmp::Ordering::Less);
    }
}
