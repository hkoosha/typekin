use typekin::prelude::*;
use typekin::proof::{
    IntKin,
    IntPiece,
};

use crate::fx_within::*;
use crate::*;

/// The domain available to a target in any crate.
#[cfg(test)]
mod publication {
    use super::*;

    #[test]
    fn owned_domain_publishes_its_form_table_and_extremes() {
        let domain = Centile::DOMAIN;
        let form = domain.form().unwrap();
        let table = domain.table().unwrap();

        assert_eq!(form.pieces(), &[IntPiece::new(1, 100)]);
        for raw in u8::MIN..=u8::MAX {
            assert_eq!(
                table[usize::from(raw)],
                (1..=100).contains(&raw),
                "{raw}"
            );
        }
        assert_eq!(domain.min().unwrap().raw(), 1);
        assert_eq!(domain.max().unwrap().raw(), 100);
    }

    #[test]
    fn visible_field_publishes_every_raw_value() {
        let domain = Open::DOMAIN;

        assert_eq!(domain.form().unwrap().pieces(), &[IntPiece::new(0, 255)]);
        assert_eq!(domain.table().unwrap(), &[true; 256]);
    }

    #[test]
    fn opaque_form_explains_the_missing_proof() {
        let domain = OpaqueBits::DOMAIN;

        assert_eq!(
            domain.form().unwrap_err(),
            "the domain of OpaqueBits uses count_ones, which is opaque to subdomain proofs"
        );
    }

    #[test]
    fn non_const_validation_publishes_no_table() {
        let domain = RuntimeOdd::DOMAIN;

        assert!(domain.table().is_none());
    }

    #[test]
    fn signed_table_starts_at_the_raw_minimum() {
        let domain = Odd::DOMAIN;
        let table = domain.table().unwrap();

        assert!(domain.signed());
        assert_eq!(domain.bits(), i8::BITS);
        for (index, raw) in (i8::MIN..=i8::MAX).enumerate() {
            let accepted = (-50..=50).contains(&raw) && is_odd(raw);
            assert_eq!(table[index], accepted, "{raw}");
        }
    }
}

/// Proven edges convert every source value to the same raw value.
#[cfg(test)]
mod proven {
    use super::*;

    #[test]
    fn every_percent_converts_into_a_byte() {
        for raw in 0..=100u8 {
            let percent = Percent::try_make(raw).unwrap();

            assert_eq!(Byte::of(percent).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn a_nominal_source_converts() {
        let code = RoomCode::try_make(42).unwrap();

        assert_eq!(RoomNumber::of(code).raw(), 42);
    }

    #[test]
    fn every_u8_converts_into_a_byte() {
        for raw in u8::MIN..=u8::MAX {
            assert_eq!(Byte::of(raw).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn try_of_a_proven_source_is_ok() {
        let percent = Percent::try_make(100).unwrap();

        let byte = Byte::try_of(percent);

        assert_eq!(byte.map(Byte::raw), Ok(100), "{percent:?}");
    }

    #[test]
    fn every_port_converts_into_a_positive() {
        for raw in u16::MIN..=u16::MAX {
            let Ok(port) = Port::try_make(raw)
            else {
                continue;
            };

            assert_eq!(Positive16::of(port).raw(), raw, "{raw}");
        }
    }

    #[test]
    fn every_odd_converts_into_a_wide_odd() {
        for raw in i8::MIN..=i8::MAX {
            let Ok(odd) = Odd::try_make(raw)
            else {
                continue;
            };

            assert_eq!(WideOdd::of(odd).raw(), i32::from(raw), "{raw}");
        }
    }

    #[test]
    fn every_multiple_of_six_converts_into_an_even() {
        for raw in (0..=60u32).step_by(6) {
            let sixes = Sixes::try_make(raw).unwrap();

            assert_eq!(Even::of(sixes).raw(), raw, "{raw}");
        }
    }

    #[test]
    fn every_mode_value_converts_into_its_bits() {
        for bits in 0..=0b111u8 {
            let mode = ModeValue::try_make(bits).unwrap();

            assert_eq!(ModeBits::of(mode).raw(), bits, "{bits}");
        }
    }

    #[test]
    fn every_mask_converts_into_a_lane_value() {
        for raw in 0..=15u8 {
            let mask = Mask::try_make(raw).unwrap();

            assert_eq!(LaneValue::of(mask).bits(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn every_tagged_value_converts_into_a_tagged_byte() {
        for raw in 0..=100u16 {
            let tagged = Tagged::<In>::try_make(raw).unwrap();

            assert_eq!(TaggedByte::of(tagged).raw(), u32::from(raw), "{raw}");
        }
    }

    #[test]
    fn generic_target_carries_its_own_instantiation() {
        for raw in 0..=100u16 {
            let tagged = Tagged::<In>::try_make(raw).unwrap();

            assert_eq!(Carried::of(tagged).raw(), u32::from(raw), "{raw}");
        }
    }
}

/// `Within` changes how `Make` constructs; `Rel` and `Math` keep their
/// meaning, and operator results are still validated.
#[cfg(test)]
mod relations {
    use super::*;

    #[test]
    fn within_friend_compares_by_raw_value() {
        let percent = Percent::try_make(40).unwrap();
        let score = Score::of(percent);

        assert!(score == percent);
        assert!(score < Percent::try_make(41).unwrap());
    }

    #[test]
    fn within_friend_math_result_is_still_validated() {
        let percent = Percent::try_make(60).unwrap();
        let score = Score::try_make(150).unwrap();

        assert_eq!((Score::of(percent) + percent).raw(), 120);
        assert_panics(move || score + percent);
    }
}

#[cfg(all(test, feature = "nightly"))]
mod constness {
    use super::*;

    #[test]
    fn nightly_constructs_in_a_const_item() {
        const PERCENT: Percent = percent!(42);
        const BYTE: ConstByte = ConstByte::of(PERCENT);

        assert_eq!(BYTE.raw(), 42);
    }
}

#[cfg(test)]
mod validated_friends {
    use super::*;

    fn small(raw: u8) -> Small {
        return Small::try_make(raw).unwrap();
    }

    #[test]
    fn friend_value_constructs() {
        let two = small(2);

        let sparse = Sparse::of(two);

        assert_eq!(sparse.raw(), 2, "{two:?}");
    }

    #[test]
    #[should_panic(expected = "Sparse: value not in 1..10 & !{3}")]
    fn invalid_value_panics() {
        let three = small(3);

        let _ = Sparse::of(three);
    }

    #[test]
    fn bit_friend_constructs() {
        let two = small(2);

        let hundred = Hundred::of(two);

        assert_eq!(hundred.raw(), 2, "{two:?}");
    }

    #[test]
    fn bit_implies_make() {
        let raw = 7u8;

        let built = BitBuilt::of(raw);

        assert_eq!(built.raw(), 7, "{raw}");
    }

    #[test]
    #[should_panic(expected = "BitBuilt: value not in ..=100")]
    fn make_through_bit_validates() {
        let raw = 200u8;

        let _ = BitBuilt::of(raw);
    }

    #[test]
    fn try_of_reports_an_invalid_value() {
        let three = small(3);

        let sparse = Sparse::try_of(three);

        assert_eq!(sparse.unwrap_err(), Some(3), "{three:?}");
    }
}

/// Text friends compare the source's published literal domain with their own.
#[cfg(test)]
mod text_friends {
    use super::*;

    #[test]
    fn implied_source_constructs_its_value() {
        let color = Color::try_make(String::from("green")).unwrap();

        let paint = Paint::of(color);

        assert_eq!(paint.as_str(), "green");
    }

    #[test]
    fn source_outside_the_domain_still_validates() {
        let shade = Shade::try_make(String::from("red")).unwrap();

        let pigment = Pigment::of(shade);

        assert_eq!(pigment.as_str(), "red");
    }

    #[test]
    #[should_panic(expected = "Pigment: friend value not in")]
    fn source_outside_the_domain_panics_on_an_invalid_value() {
        let shade = Shade::try_make(String::from("black")).unwrap();

        let _ = Pigment::of(shade);
    }

    #[test]
    fn try_of_reports_an_invalid_value() {
        let shade = Shade::try_make(String::from("black")).unwrap();

        let pigment = Pigment::try_of(shade);

        assert!(pigment.is_err());
    }
}

/// The 8-bit table tiers against wide targets and callbacks.
#[cfg(test)]
mod table_tiers {
    use super::*;

    #[test]
    fn eight_bit_source_converts_into_a_128_bit_target() {
        let percent = Percent::try_make(100).unwrap();

        let huge = Huge::of(percent);

        assert_eq!(huge.raw(), 100, "{percent:?}");
    }
}

/// A hand-written look-alike does not vouch for its published domain
/// (`typekin::proof`), whatever the features: its values are checked.
#[cfg(test)]
mod unvouched {
    use super::*;

    #[test]
    fn a_look_alike_does_not_vouch() {
        let copied = <LookAlike as IntKin>::DOMAIN;
        let original = LookAlike::DOMAIN;

        assert_eq!(copied.form(), original.form());
        assert_eq!(copied.table(), original.table());
        assert!(!copied.is_vouched());
    }

    #[test]
    fn within_converts_an_honest_look_alike() {
        let honest = LookAlike(42);

        let present = Present::of(honest);

        assert_eq!(present.raw(), 42, "{honest:?}");
    }

    #[test]
    #[should_panic(expected = "Present: value not in 1..=100")]
    fn within_validates_a_lying_look_alike() {
        let lying = LookAlike(0);

        let _ = Present::of(lying);
    }

    #[test]
    fn make_rejects_a_lying_look_alike() {
        let lying = LookAlike(200);

        let share = Share::try_of(lying);

        assert_eq!(share.unwrap_err(), Some(200), "{lying:?}");
    }

    #[test]
    #[should_panic(
        expected = "Decile: value outside the published domain of LookAlike"
    )]
    fn rescale_rejects_a_lying_look_alike() {
        let lying = LookAlike(250);

        let _ = Decile::rescale(lying);
    }

    #[test]
    #[should_panic(
        expected = "Balance: value outside the published domain of LookAlike"
    )]
    fn rel_rejects_a_value_the_raw_type_cannot_hold() {
        let lying = LookAlike(200);

        let _ = Balance::make(-56) == lying;
    }
}

/// With the feature `unsafe`, generated types vouch for their domain, so what
/// it implies is not checked again.
#[cfg(all(test, feature = "unsafe"))]
mod vouched {
    use super::*;

    #[test]
    fn implied_source_skips_validation() {
        let outside = color_outside("purple");

        let paint = Paint::of(outside);

        assert_eq!(paint.as_str(), "purple");
    }

    #[test]
    fn try_of_skips_what_the_source_implies() {
        let outside = color_outside("purple");

        let paint = Paint::try_of(outside);

        assert!(paint.is_ok());
    }

    #[test]
    fn a_generated_type_vouches() {
        let domain = Centile::DOMAIN;

        assert!(domain.is_vouched());
    }
}

/// Without the feature `unsafe` nothing vouches: a source is checked even where
/// its published domain implies the target's.
#[cfg(all(test, not(feature = "unsafe")))]
mod unvouched_by_default {
    use super::*;

    #[test]
    fn a_generated_type_does_not_vouch() {
        let domain = Centile::DOMAIN;

        assert!(!domain.is_vouched());
    }

    #[test]
    #[should_panic(expected = "Paint: friend value not in")]
    fn implied_source_is_validated() {
        let outside = color_outside("purple");

        let _ = Paint::of(outside);
    }

    #[test]
    fn try_of_validates_what_the_source_implies() {
        let outside = color_outside("purple");

        let paint = Paint::try_of(outside);

        assert!(paint.is_err());
    }
}
