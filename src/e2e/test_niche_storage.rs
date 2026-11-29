//! Niche storage (ADR 0034): `NonZero` storage of the raw value encoded so
//! that an excluded value lands on 0, which `Option` takes as its niche.

use core::mem::size_of;
use std::hash::{
    BuildHasher as _,
    RandomState,
};

use crate::fx_niche_storage::*;
use crate::*;

#[cfg(test)]
mod layout {
    use super::*;

    #[test]
    fn size_stays_the_raw_size() {
        assert_eq!(size_of::<Capped>(), size_of::<u32>());
        assert_eq!(size_of::<Level>(), size_of::<i32>());
        assert_eq!(size_of::<Handle>(), size_of::<i64>());
        assert_eq!(size_of::<Gapped>(), size_of::<u16>());
        assert_eq!(size_of::<Upto>(), size_of::<i8>());
        assert_eq!(size_of::<Slot>(), size_of::<usize>());
        assert_eq!(size_of::<Tagged<()>>(), size_of::<u32>());
    }

    #[test]
    fn option_of_an_excluded_unsigned_max_keeps_the_size() {
        assert_eq!(size_of::<Option<Capped>>(), size_of::<Capped>());
        assert_eq!(size_of::<Option<SafeCapped>>(), size_of::<SafeCapped>());
    }

    #[test]
    fn option_of_an_excluded_signed_min_keeps_the_size() {
        assert_eq!(size_of::<Option<Level>>(), size_of::<Level>());
    }

    #[test]
    fn option_of_an_excluded_minus_one_keeps_the_size() {
        assert_eq!(size_of::<Option<Handle>>(), size_of::<Handle>());
    }

    #[test]
    fn option_of_another_excluded_value_keeps_the_size() {
        assert_eq!(size_of::<Option<Gapped>>(), size_of::<Gapped>());
        assert_eq!(size_of::<Option<Upto>>(), size_of::<Upto>());
        assert_eq!(size_of::<Option<Slot>>(), size_of::<Slot>());
    }

    #[test]
    fn a_single_niche_leaves_nested_options_wider() {
        assert_eq!(size_of::<Option<Option<Capped>>>(), 2 * size_of::<u32>());
    }

    #[test]
    fn generic_wrapper_keeps_the_size() {
        assert_eq!(size_of::<Option<Tagged<()>>>(), size_of::<u32>());
    }

    #[test]
    fn lax_wrapper_keeps_the_size() {
        assert_eq!(size_of::<Option<Loose>>(), size_of::<u8>());
    }

    #[test]
    fn bitflag_value_opts_in() {
        assert_eq!(size_of::<Option<PairValue>>(), size_of::<u8>());
    }
}

/// The stored bits follow ADR 0034's table.
#[cfg(test)]
mod encoding {
    use super::*;

    #[test]
    fn excluded_unsigned_max_stores_the_complement() {
        let raw = 5;
        let capped = Capped::try_make(raw).unwrap();

        assert_eq!(stored_u32(capped), !raw);
    }

    #[test]
    fn excluded_signed_min_stores_the_sign_flipped_value() {
        let raw = -7;
        let level = Level::try_make(raw).unwrap();

        assert_eq!(stored_i32(level), raw ^ i32::MIN);
    }

    #[test]
    fn excluded_minus_one_stores_the_complement() {
        let raw = i64::MIN;
        let handle = Handle::try_make(raw).unwrap();

        assert_eq!(stored_i64(handle), !raw);
    }

    #[test]
    fn excluded_hole_is_subtracted() {
        let raw = 0;
        let gapped = Gapped::try_make(raw).unwrap();

        assert_eq!(stored_u16(gapped), raw.wrapping_sub(7));
    }

    #[test]
    fn value_past_the_hull_is_subtracted() {
        let raw = -128;
        let upto = Upto::try_make(raw).unwrap();

        assert_eq!(stored_i8(upto), raw.wrapping_sub(101));
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn excluded_value_follows_the_pointer_width() {
        let raw = usize::MAX;
        let slot = Slot::try_make(raw).unwrap();

        assert_eq!(stored_usize(slot), raw.wrapping_sub(65_535));
    }
}

/// Values at the domain's edges and around the value moved onto 0.
#[cfg(test)]
mod round_trip {
    use super::*;

    #[test]
    fn excluded_unsigned_max_round_trips() {
        let low = Capped::try_make(0).map(Capped::raw);
        let high = Capped::try_make(4_294_967_290).map(Capped::raw);
        let past = Capped::try_make(u32::MAX).map(Capped::raw);

        assert_eq!(low, Ok(0));
        assert_eq!(high, Ok(4_294_967_290));
        assert_eq!(past, Err(u32::MAX));
    }

    #[test]
    fn safe_excluded_unsigned_max_round_trips() {
        let low = SafeCapped::try_make(0).map(SafeCapped::raw);
        let high = SafeCapped::try_make(4_294_967_290).map(SafeCapped::raw);
        let past = SafeCapped::try_make(u32::MAX).map(SafeCapped::raw);

        assert_eq!(low, Ok(0));
        assert_eq!(high, Ok(4_294_967_290));
        assert_eq!(past, Err(u32::MAX));
    }

    #[test]
    fn excluded_signed_min_round_trips() {
        let low = Level::try_make(-1000).map(Level::raw);
        let zero = Level::try_make(0).map(Level::raw);
        let high = Level::try_make(1000).map(Level::raw);
        let min = Level::try_make(i32::MIN).map(Level::raw);

        assert_eq!(low, Ok(-1000));
        assert_eq!(zero, Ok(0));
        assert_eq!(high, Ok(1000));
        assert_eq!(min, Err(i32::MIN));
    }

    #[test]
    fn excluded_minus_one_round_trips() {
        let min = Handle::try_make(i64::MIN).map(Handle::raw);
        let below = Handle::try_make(-2).map(Handle::raw);
        let zero = Handle::try_make(0).map(Handle::raw);
        let max = Handle::try_make(i64::MAX).map(Handle::raw);
        let excluded = Handle::try_make(-1).map(Handle::raw);

        assert_eq!(min, Ok(i64::MIN));
        assert_eq!(below, Ok(-2));
        assert_eq!(zero, Ok(0));
        assert_eq!(max, Ok(i64::MAX));
        assert_eq!(excluded, Err(-1));
    }

    #[test]
    fn excluded_hole_round_trips() {
        let zero = Gapped::try_make(0).map(Gapped::raw);
        let below = Gapped::try_make(6).map(Gapped::raw);
        let above = Gapped::try_make(8).map(Gapped::raw);
        let max = Gapped::try_make(u16::MAX).map(Gapped::raw);
        let hole = Gapped::try_make(7).map(Gapped::raw);

        assert_eq!(zero, Ok(0));
        assert_eq!(below, Ok(6));
        assert_eq!(above, Ok(8));
        assert_eq!(max, Ok(u16::MAX));
        assert_eq!(hole, Err(7));
    }

    #[test]
    fn value_past_the_hull_round_trips() {
        let min = Upto::try_make(i8::MIN).map(Upto::raw);
        let zero = Upto::try_make(0).map(Upto::raw);
        let high = Upto::try_make(100).map(Upto::raw);
        let past = Upto::try_make(101).map(Upto::raw);

        assert_eq!(min, Ok(i8::MIN));
        assert_eq!(zero, Ok(0));
        assert_eq!(high, Ok(100));
        assert_eq!(past, Err(101));
    }

    #[test]
    fn per_width_encoding_round_trips() {
        let zero = Slot::try_make(0).map(Slot::raw);
        let max = Slot::try_make(usize::MAX - 1).map(Slot::raw);
        let excluded = Slot::try_make(65_535).map(Slot::raw);

        assert_eq!(zero, Ok(0));
        assert_eq!(max, Ok(usize::MAX - 1));
        assert_eq!(excluded, Err(65_535));
    }

    #[test]
    fn generic_wrapper_round_trips() {
        let tagged = Tagged::<()>::try_make(4_294_967_290).map(Tagged::raw);

        assert_eq!(tagged, Ok(4_294_967_290));
    }

    #[test]
    fn lax_wrapper_round_trips() {
        let loose = Loose::try_make(254).map(Loose::raw);

        assert_eq!(loose, Ok(254));
    }

    #[test]
    fn bitflag_value_keeps_its_bits() {
        let both = Pair::Left | Pair::Right;

        assert_eq!(both.raw(), 0b11);
    }
}

/// Traits and operators read the decoded raw value.
#[cfg(test)]
mod decoded {
    use super::*;

    #[test]
    fn operators_compute_on_the_raw_value() {
        let lhs = Level::try_make(-300).unwrap();
        let rhs = Level::try_make(200).unwrap();

        assert_eq!((lhs + rhs).raw(), -100);
        assert_eq!((lhs - rhs).raw(), -500);
    }

    #[test]
    fn operation_results_stay_validated() {
        let lhs = Level::try_make(900).unwrap();
        let rhs = Level::try_make(200).unwrap();

        let sum = lhs.checked_add(rhs).map(Level::raw);

        assert_eq!(sum, None);
    }

    #[test]
    fn ordering_follows_the_raw_value() {
        let low = Capped::try_make(1).unwrap();
        let high = Capped::try_make(2).unwrap();

        assert!(low < high, "!1 > !2 in storage");
        assert_eq!(low.max(high).raw(), 2);
    }

    #[test]
    fn signed_ordering_follows_the_raw_value() {
        let negative = Level::try_make(-1).unwrap();
        let positive = Level::try_make(1).unwrap();

        assert!(negative < positive, "-1 ^ MIN > 1 ^ MIN in storage");
    }

    #[test]
    fn equality_follows_the_raw_value() {
        let lhs = Gapped::try_make(8).unwrap();
        let rhs = Gapped::try_make(8).unwrap();
        let other = Gapped::try_make(9).unwrap();

        assert_eq!(lhs, rhs);
        assert_ne!(lhs, other);
    }

    #[test]
    fn hash_is_the_raw_value_hash() {
        let raw = 42;
        let handle = Handle::try_make(raw).unwrap();
        let state = RandomState::new();

        assert_eq!(state.hash_one(handle), state.hash_one(raw));
    }

    #[test]
    fn parsing_reads_the_raw_value() {
        let text = "-7";

        let parsed = text.parse::<Level>().map(Level::raw);

        assert_eq!(parsed, Ok(-7));
    }

    #[test]
    fn parsing_rejects_the_excluded_value() {
        let text = "-1";

        let parsed = text.parse::<Handle>();

        assert!(parsed.is_err(), "{text}");
    }

    #[test]
    #[should_panic(expected = "Capped: value not in ..=4_294_967_290")]
    fn excluded_value_panics_as_an_operation_result() {
        let lhs = Capped::try_make(4_294_967_290).unwrap();
        let rhs = Capped::try_make(5).unwrap();

        let _ = lhs + rhs;
    }
}
