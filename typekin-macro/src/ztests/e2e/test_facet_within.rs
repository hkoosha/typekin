use typekin::facet::Typekin;
use typekin::prelude::*;

use crate::fx_facet_within::*;
use crate::*;

/// `Within` friends across `facet` and inline types share `IntKin` domains.
#[cfg(test)]
mod within {
    use super::*;

    #[test]
    fn inline_source_converts_into_a_facet_target() {
        for raw in 0..=100u8 {
            let percent = Percent::try_make(raw).unwrap();

            let byte = FacetByte::of(percent);
            assert_eq!(Typekin::raw(byte), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn facet_source_converts_into_a_facet_target() {
        for raw in 0..=100u8 {
            let percent = FacetPercent::try_make(raw).unwrap();

            assert_eq!(FacetByte::of(percent).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn facet_source_converts_into_an_inline_target() {
        for raw in 0..=100u8 {
            let percent = FacetPercent::try_make(raw).unwrap();

            assert_eq!(Byte::of(percent).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn primitive_converts_into_a_facet_target() {
        for raw in u8::MIN..=u8::MAX {
            assert_eq!(FacetByte::of(raw).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn generic_facet_target_converts_where_instantiated() {
        for raw in 0..=100u8 {
            let percent = FacetPercent::try_make(raw).unwrap();

            assert_eq!(
                Carried::<In>::of(percent).raw(),
                u32::from(raw),
                "{raw}"
            );
        }
    }
}

/// `Rescale` friends across `facet` and inline types.
#[cfg(test)]
mod rescale {
    use super::*;

    #[test]
    fn inline_source_maps_onto_a_facet_target() {
        for raw in 0..=200u8 {
            let level = Level::try_make(raw).unwrap();

            let half = FacetHalf::rescale(level);
            assert_eq!(Typekin::raw(half), halved(raw), "{raw}");
        }
    }

    #[test]
    fn facet_source_maps_onto_a_facet_target() {
        for raw in 0..=200u8 {
            let level = FacetLevel::try_make(raw).unwrap();

            assert_eq!(FacetHalf::rescale(level).raw(), halved(raw), "{raw}");
        }
    }

    #[test]
    fn facet_source_maps_onto_an_inline_target() {
        for raw in 0..=200u8 {
            let level = FacetLevel::try_make(raw).unwrap();

            assert_eq!(Half::rescale(level).raw(), halved(raw), "{raw}");
        }
    }

    #[test]
    fn primitive_maps_onto_a_facet_target() {
        let (low, middle, high) = (0u8, 128u8, u8::MAX);

        assert_eq!(FacetHalf::rescale(low).raw(), 0, "{low}");
        assert_eq!(FacetHalf::rescale(middle).raw(), 50, "{middle}");
        assert_eq!(FacetHalf::rescale(high).raw(), 100, "{high}");
    }
}

/// A `facet` target validates a source that does not vouch for its domain
/// (`typekin::proof`), as an inline one does.
#[cfg(test)]
mod unvouched {
    use super::*;

    #[test]
    #[should_panic(expected = "FacetPresent: value not in 1..=100")]
    fn facet_within_ignores_a_look_alikes_inherent_domain() {
        let lying = crate::fx_within::LookAlike(0);

        let _ = FacetPresent::of(lying);
    }
}
