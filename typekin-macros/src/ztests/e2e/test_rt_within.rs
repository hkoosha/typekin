use typekin::prelude::*;
use typekin::rt::Typekin;

use crate::fx_rt_within::*;
use crate::*;

/// `Within` friends across `rt` and inline types share `IntKin` domains.
#[cfg(test)]
mod within {
    use super::*;

    #[test]
    fn inline_source_converts_into_an_rt_target() {
        for raw in 0..=100u8 {
            let percent = Percent::try_make(raw).unwrap();

            let byte = RtByte::of(percent);
            assert_eq!(Typekin::raw(byte), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn rt_source_converts_into_an_rt_target() {
        for raw in 0..=100u8 {
            let percent = RtPercent::try_make(raw).unwrap();

            assert_eq!(RtByte::of(percent).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn rt_source_converts_into_an_inline_target() {
        for raw in 0..=100u8 {
            let percent = RtPercent::try_make(raw).unwrap();

            assert_eq!(Byte::of(percent).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn primitive_converts_into_an_rt_target() {
        for raw in u8::MIN..=u8::MAX {
            assert_eq!(RtByte::of(raw).raw(), u16::from(raw), "{raw}");
        }
    }

    #[test]
    fn generic_rt_target_converts_where_instantiated() {
        for raw in 0..=100u8 {
            let percent = RtPercent::try_make(raw).unwrap();

            assert_eq!(
                Carried::<In>::of(percent).raw(),
                u32::from(raw),
                "{raw}"
            );
        }
    }
}

/// `Rescale` friends across `rt` and inline types.
#[cfg(test)]
mod rescale {
    use super::*;

    #[test]
    fn inline_source_maps_onto_an_rt_target() {
        for raw in 0..=200u8 {
            let level = Level::try_make(raw).unwrap();

            let half = RtHalf::rescale(level);
            assert_eq!(Typekin::raw(half), halved(raw), "{raw}");
        }
    }

    #[test]
    fn rt_source_maps_onto_an_rt_target() {
        for raw in 0..=200u8 {
            let level = RtLevel::try_make(raw).unwrap();

            assert_eq!(RtHalf::rescale(level).raw(), halved(raw), "{raw}");
        }
    }

    #[test]
    fn rt_source_maps_onto_an_inline_target() {
        for raw in 0..=200u8 {
            let level = RtLevel::try_make(raw).unwrap();

            assert_eq!(Half::rescale(level).raw(), halved(raw), "{raw}");
        }
    }

    #[test]
    fn primitive_maps_onto_an_rt_target() {
        let (low, middle, high) = (0u8, 128u8, u8::MAX);

        assert_eq!(RtHalf::rescale(low).raw(), 0, "{low}");
        assert_eq!(RtHalf::rescale(middle).raw(), 50, "{middle}");
        assert_eq!(RtHalf::rescale(high).raw(), 100, "{high}");
    }
}

/// An `rt` target validates a source that does not vouch for its domain
/// (`typekin::proof`), as an inline one does.
#[cfg(test)]
mod unvouched {
    use super::*;

    #[test]
    #[should_panic(expected = "RtPresent: value not in 1..=100")]
    fn rt_within_ignores_a_look_alikes_inherent_domain() {
        let lying = crate::fx_within::LookAlike(0);

        let _ = RtPresent::of(lying);
    }
}
