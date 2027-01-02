use typekin::facet::Typekin;

use crate::fx_facet_within::*;

/// `Within` friends convert through the facet module's protocol.
#[cfg(test)]
mod within {
    use super::*;

    #[test]
    fn typekin_source_converts() {
        for raw in 0..=100u8 {
            let percent = Percent::try_make(raw).unwrap();
            let byte = Byte::of(percent);

            assert_eq!(byte.raw(), u16::from(raw), "{raw}");
            assert_eq!(Typekin::raw(byte), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn primitive_converts() {
        for raw in u8::MIN..=u8::MAX {
            assert_eq!(Byte::of(raw).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn generic_target_converts_where_instantiated() {
        for raw in 0..=100u8 {
            let percent = Percent::try_make(raw).unwrap();

            assert_eq!(
                Carried::<In>::of(percent).raw(),
                u32::from(raw),
                "{raw}"
            );
        }
    }
}

/// `Rescale` friends map through the facet module's protocol.
#[cfg(test)]
mod rescale {
    use super::*;

    #[test]
    fn typekin_source_maps_onto_the_target() {
        for raw in 0..=200u8 {
            let level = Level::try_make(raw).unwrap();

            assert_eq!(Half::rescale(level).raw(), halved(raw), "{raw}");
        }
    }

    #[test]
    fn primitive_maps_onto_the_target() {
        let (low, middle, high) = (0u8, 128u8, u8::MAX);

        assert_eq!(Half::rescale(low).raw(), 0, "{low}");
        assert_eq!(Half::rescale(middle).raw(), 50, "{middle}");
        assert_eq!(Half::rescale(high).raw(), 100, "{high}");
    }
}

/// A target validates a source that does not vouch for its domain
/// (`typekin::proof`).
#[cfg(test)]
mod unvouched {
    use super::*;

    #[test]
    #[should_panic(expected = "Present: value not in 1..=100")]
    fn within_validates_a_lying_look_alike() {
        let lying = crate::fx_within::LookAlike(0);

        let _ = Present::of(lying);
    }
}
