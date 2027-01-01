use typekin::lit;
use typekin::prelude::*;

use crate::fx_saturating::*;
use crate::*;

#[cfg(test)]
mod operators {
    use super::*;

    #[test]
    fn add_saturates_at_the_domain_maximum() {
        assert_eq!(volume(90) + volume(20), Volume::DOMAIN.max().unwrap());
        assert_eq!((volume(90) + volume(20)).raw(), 100);
        assert_eq!((volume(30) + volume(20)).raw(), 50);
    }

    #[test]
    fn sub_saturates_at_the_domain_minimum() {
        assert_eq!(volume(5) - volume(10), Volume::DOMAIN.min().unwrap());
        assert_eq!((volume(5) - volume(10)).raw(), 1);
        assert_eq!((volume(50) - volume(20)).raw(), 30);
    }

    #[test]
    fn mul_saturates_at_the_domain_maximum() {
        assert_eq!(volume(20) * volume(20), Volume::DOMAIN.max().unwrap());
        assert_eq!((volume(5) * volume(6)).raw(), 30);
    }

    #[test]
    fn div_saturates_at_the_domain_minimum() {
        assert_eq!(
            lit!(10 as Tenths) / lit!(100 as Tenths),
            Tenths::DOMAIN.min().unwrap()
        );
        assert_eq!((lit!(100 as Tenths) / lit!(10 as Tenths)).raw(), 10);
        assert_eq!((lit!(100 as Tenths) / lit!(50 as Tenths)).raw(), 10);
        assert_eq!((volume(90) / volume(3)).raw(), 30);
    }

    #[test]
    fn signed_results_saturate_at_both_bounds() {
        assert_eq!(balance(40) + balance(30), Balance::DOMAIN.max().unwrap());
        assert_eq!(balance(-40) - balance(30), Balance::DOMAIN.min().unwrap());
        assert_eq!(balance(-10) * balance(10), Balance::DOMAIN.min().unwrap());
        assert_eq!((balance(-10) + balance(30)).raw(), 20);
        assert_eq!((-balance(-50)).raw(), 50);
        assert_eq!((-balance(7)).raw(), -7);
    }

    #[test]
    fn no_domain_saturates_at_the_primitive_bounds() {
        assert_eq!((-Lean::make(i8::MIN)).raw(), i8::MAX);
        assert_eq!((Lean::make(100) + Lean::make(100)).raw(), i8::MAX);
        assert_eq!((Lean::make(-100) - Lean::make(100)).raw(), i8::MIN);
        assert_eq!((Lean::make(i8::MIN) / Lean::make(-1)).raw(), i8::MAX);
        assert_eq!((Tally::make(3) - Tally::make(5)).raw(), 0);
        assert_eq!((Tally::make(200) * Tally::make(2)).raw(), u8::MAX);
    }

    #[test]
    fn pointer_width_domain_saturates() {
        let small = Slots::try_make(10).unwrap();
        let large = Slots::try_make(900).unwrap();

        assert_eq!((large + large).raw(), 1000);
        assert_eq!((small - large).raw(), 1);
        assert_eq!((small * small).raw(), 100);
    }

    #[test]
    fn per_width_bounds_saturate() {
        let top = WideSlots::try_make(4_294_967_295).unwrap();
        let one = WideSlots::try_make(1).unwrap();

        assert_eq!((top + one).raw(), 4_294_967_295);
        assert_eq!((one - top).raw(), 1);
    }

    #[test]
    fn primitive_friend_saturates() {
        assert_eq!((volume(50) + 200u8).raw(), 100);
        assert_eq!((volume(50) - 200u8).raw(), 1);
        assert_eq!((volume(50) * 3u8).raw(), 100);
        assert_eq!((volume(50) / 100u8).raw(), 1);
        assert_eq!((volume(50) + 2u8).raw(), 52);
    }

    #[test]
    fn assignments_saturate() {
        let mut it = volume(50);
        it += volume(60);
        assert_eq!(it.raw(), 100);
        it -= volume(100);
        assert_eq!(it.raw(), 1);
        it *= volume(7);
        assert_eq!(it.raw(), 7);
        it /= volume(10);
        assert_eq!(it.raw(), 1);
        it += 250u8;
        assert_eq!(it.raw(), 100);
    }

    #[test]
    fn checked_forms_keep_core_semantics() {
        assert_eq!(volume(90).checked_add(volume(20)), None);
        assert_eq!(volume(90).checked_add(volume(5)), Some(volume(95)));
    }

    #[test]
    fn point_keeps_the_saturating_arithmetic() {
        let near = Position::try_make(5).unwrap();
        let far = Position::try_make(50).unwrap();

        assert_eq!((near - far).raw(), 1);
        assert_not_impl!(Position: core::ops::Add<Position>);
    }

    #[test]
    fn facet_types_keep_the_saturating_operators() {
        let loud = FacetVolume::try_make(90).unwrap();

        assert_eq!((loud + loud).raw(), 100);
        assert_eq!(
            <FacetVolume as typekin::facet::Typekin>::raw(loud - loud),
            1,
        );
    }

    #[test]
    fn remainder_and_bitwise_operators_are_absent() {
        assert_not_impl!(Volume: core::ops::Rem<Volume>);
        assert_not_impl!(Volume: core::ops::RemAssign<Volume>);
        assert_not_impl!(Volume: core::ops::BitAnd<Volume>);
        assert_not_impl!(Volume: core::ops::BitOr<Volume>);
        assert_not_impl!(Volume: core::ops::BitXor<Volume>);
        assert_not_impl!(Volume: core::ops::BitXorAssign<Volume>);
        assert_not_impl!(Volume: core::ops::Not);
        assert_not_impl!(Volume: core::ops::Shl<u32>);
        assert_not_impl!(Volume: core::ops::Shr<u32>);
        assert_not_impl!(Volume: core::ops::Neg);
        assert_not_impl!(Balance: core::ops::Rem<Balance>);
    }
}

#[cfg(test)]
mod levels {
    use super::*;

    #[test]
    fn nothing_keeps_plain_outputs() {
        let sum: VolumeNothing =
            lit!(90 as VolumeNothing) + lit!(20 as VolumeNothing);
        let quotient: VolumeNothing =
            lit!(9 as VolumeNothing) / lit!(10 as VolumeNothing);
        let fill: FillNothing =
            lit!(90 as FillNothing) + lit!(20 as FillNothing);

        assert_eq!(sum.raw(), 100);
        assert_eq!(quotient.raw(), 1);
        assert_eq!(fill.raw(), 100);
    }

    #[test]
    fn division_by_zero_panics_at_anything() {
        assert_panics(|| lit!(5 as Fill) / lit!(0 as Fill));
        assert_eq!((lit!(5 as Fill) / lit!(2 as Fill)).raw(), 2);
    }

    #[test]
    fn nothing_reports_division_by_zero() {
        let quotient = lit!(5 as FillNothing) / lit!(0 as FillNothing);
        let valid = lit!(5 as FillNothing) / lit!(2 as FillNothing);

        assert_eq!(quotient.map(FillNothing::raw), Err(None));
        assert_eq!(valid.map(FillNothing::raw), Ok(2));
    }
}

#[cfg(all(test, feature = "nightly"))]
mod nightly {
    use super::*;

    #[test]
    fn const_operators_saturate() {
        assert_eq!(CONST_LOUD.raw(), 100);
    }
}
