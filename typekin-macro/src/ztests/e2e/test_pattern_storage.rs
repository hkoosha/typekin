//! Pattern-type storage (U6 of ADR 0011): the field is
//! `pattern_type!(raw is lo..=hi)` over the domain's hull, which rustc and
//! LLVM read at any hull size.

use core::mem::size_of;
use std::hash::{
    BuildHasher as _,
    RandomState,
};

use typekin::prelude::*;

use crate::fx_pattern_storage::*;
use crate::*;

#[cfg(test)]
mod layout {
    use super::*;

    #[test]
    fn size_stays_the_raw_size() {
        assert_eq!(size_of::<Reading>(), size_of::<u32>());
        assert_eq!(size_of::<Offset>(), size_of::<i16>());
        assert_eq!(size_of::<Distance>(), size_of::<u64>());
        assert_eq!(size_of::<Tagged<()>>(), size_of::<u8>());
    }

    #[test]
    fn option_keeps_the_size() {
        assert_eq!(size_of::<Option<Reading>>(), size_of::<Reading>());
        assert_eq!(size_of::<Option<Offset>>(), size_of::<Offset>());
        assert_eq!(size_of::<Option<Distance>>(), size_of::<Distance>());
        assert_eq!(size_of::<Option<Tagged<()>>>(), size_of::<u8>());
    }

    #[test]
    fn nested_options_keep_the_size() {
        assert_eq!(size_of::<Option<Option<Reading>>>(), size_of::<Reading>());
        assert_eq!(
            size_of::<Option<Option<Distance>>>(),
            size_of::<Distance>(),
        );
    }
}

#[cfg(test)]
mod round_trip {
    use super::*;

    #[test]
    fn hull_edges_round_trip() {
        let low = Reading::try_make(0).map(Reading::raw);
        let high = Reading::try_make(4_294_967_290).map(Reading::raw);

        assert_eq!(low, Ok(0));
        assert_eq!(high, Ok(4_294_967_290));
    }

    #[test]
    fn signed_hull_edges_round_trip() {
        let low = Offset::try_make(-1000).map(Offset::raw);
        let zero = Offset::try_make(0).map(Offset::raw);
        let high = Offset::try_make(1000).map(Offset::raw);

        assert_eq!(low, Ok(-1000));
        assert_eq!(zero, Ok(0));
        assert_eq!(high, Ok(1000));
    }

    #[test]
    fn wide_hull_edges_round_trip() {
        let low = Distance::try_make(10).map(Distance::raw);
        let high = Distance::try_make(1_000_000_000_000).map(Distance::raw);

        assert_eq!(low, Ok(10));
        assert_eq!(high, Ok(1_000_000_000_000));
    }

    #[test]
    fn values_past_the_hull_are_rejected() {
        let above = Reading::try_make(4_294_967_291).map(Reading::raw);
        let below = Offset::try_make(-1001).map(Offset::raw);
        let low = Distance::try_make(9).map(Distance::raw);

        assert_eq!(above, Err(4_294_967_291));
        assert_eq!(below, Err(-1001));
        assert_eq!(low, Err(9));
    }

    #[test]
    fn holes_are_rejected() {
        let hole = Holed::try_make(500).map(Holed::raw);
        let beside = Holed::try_make(501).map(Holed::raw);

        assert_eq!(hole, Err(500));
        assert_eq!(beside, Ok(501));
    }

    #[test]
    fn generic_wrapper_round_trips() {
        let tagged = Tagged::<()>::try_make(100).map(Tagged::raw);
        let zero = Tagged::<()>::try_make(0).map(Tagged::raw);

        assert_eq!(tagged, Ok(100));
        assert_eq!(zero, Err(0));
    }

    #[test]
    fn constants_build_in_const_code() {
        assert_eq!(READING.raw(), 7);
    }

    #[test]
    #[allow(
        clippy::assertions_on_constants,
        reason = "the constant is what const code computed"
    )]
    fn clone_and_equality_are_const_under_nightly_konst() {
        assert!(KONSTANT_CLONE_EQUAL, "a clone equals its original");
    }

    #[test]
    #[should_panic(expected = "Reading: value not in ..=4_294_967_290")]
    fn value_outside_the_domain_panics_as_an_operation_result() {
        let lhs = Reading::try_make(4_294_967_290).unwrap();
        let rhs = Reading::try_make(1).unwrap();

        let _ = lhs + rhs;
    }
}

/// Traits and operators read the raw value.
#[cfg(test)]
mod raw_value {
    use super::*;

    #[test]
    fn operators_compute_on_the_raw_value() {
        let lhs = Offset::try_make(-300).unwrap();
        let rhs = Offset::try_make(200).unwrap();

        assert_eq!((lhs + rhs).raw(), -100);
        assert_eq!((lhs - rhs).raw(), -500);
    }

    #[test]
    fn operation_results_stay_validated() {
        let lhs = Offset::try_make(900).unwrap();
        let rhs = Offset::try_make(200).unwrap();

        let sum = lhs.checked_add(rhs).map(Offset::raw);

        assert_eq!(sum, None);
    }

    #[test]
    fn clones_and_copies_keep_the_value() {
        let distance = Distance::try_make(12).unwrap();

        let copied = distance;

        assert_eq!(copied.raw(), distance.raw());
    }

    #[test]
    fn equality_and_ordering_follow_the_raw_value() {
        let low = Offset::try_make(-1).unwrap();
        let high = Offset::try_make(1).unwrap();

        assert!(low < high, "-1 < 1");
        assert_eq!(low, Offset::try_make(-1).unwrap());
        assert_ne!(low, high);
    }

    #[test]
    fn hash_is_the_raw_value_hash() {
        let raw = 42;
        let reading = Reading::try_make(raw).unwrap();
        let state = RandomState::new();

        assert_eq!(state.hash_one(reading), state.hash_one(raw));
    }

    #[test]
    fn parsing_rejects_a_value_outside_the_domain() {
        let text = "4294967295";

        let parsed = text.parse::<Reading>();

        assert!(parsed.is_err(), "{text}");
    }
}
