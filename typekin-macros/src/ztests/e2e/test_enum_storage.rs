//! Enum storage (ADR 0038): the hull as the storage type, which rustc and
//! LLVM read; holes stay validation's.

use core::mem::size_of;

use crate::fx_enum_storage::*;
use crate::*;

#[cfg(test)]
mod layout {
    use super::*;

    #[test]
    fn size_stays_the_raw_size() {
        assert_eq!(size_of::<Hulled>(), size_of::<u8>());
        assert_eq!(size_of::<Around>(), size_of::<i16>());
        assert_eq!(size_of::<Tagged<()>>(), size_of::<u32>());
    }

    #[test]
    fn option_takes_a_niche() {
        assert_eq!(size_of::<Option<Hulled>>(), size_of::<Hulled>());
        assert_eq!(size_of::<Option<Around>>(), size_of::<Around>());
    }

    #[test]
    fn opting_out_keeps_the_primitive() {
        assert_eq!(size_of::<Option<Unhulled>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn visible_field_keeps_the_primitive() {
        assert_eq!(size_of::<Option<Visible>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn default_storage_keeps_the_primitive() {
        let lent = Lent::try_make(5).unwrap();

        assert_eq!(*AsRef::<u8>::as_ref(&lent), 5);
        assert_eq!(size_of::<Option<Lent>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn default_storage_beside_a_domain_without_zero_keeps_non_zero_storage() {
        let raw = 5;
        let lent = LentNonZero::try_make(raw).unwrap();

        assert_eq!(*AsRef::<u8>::as_ref(&lent), raw);
        assert_eq!(size_of::<Option<LentNonZero>>(), size_of::<u8>());
    }

    #[test]
    fn opting_in_raises_the_limit() {
        assert_eq!(size_of::<Option<Wide>>(), size_of::<u16>());
    }

    #[test]
    fn default_limit_keeps_a_large_hull_primitive() {
        assert_eq!(size_of::<Option<Thousand>>(), 2 * size_of::<u16>());
    }

    #[test]
    fn bitflag_value_keeps_the_primitive_without_opting_in() {
        assert_eq!(size_of::<Option<PairValue>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn bitflag_value_opts_in() {
        assert_eq!(size_of::<Option<DuoValue>>(), size_of::<u8>());
    }

    #[test]
    fn float_takes_default_storage() {
        let raw = 0.5;
        let share = Share::try_make(raw).unwrap();

        assert_eq!(share.raw(), raw);
        assert_eq!(size_of::<Share>(), size_of::<f64>());
    }
}

#[cfg(test)]
mod construction {
    use super::*;

    #[test]
    fn hull_edges_construct() {
        let low = Hulled::try_make(10).map(Hulled::raw);
        let high = Hulled::try_make(20).map(Hulled::raw);

        assert_eq!(low, Ok(10));
        assert_eq!(high, Ok(20));
    }

    #[test]
    fn values_past_the_hull_are_rejected() {
        let below = Hulled::try_make(9).map(Hulled::raw);
        let above = Hulled::try_make(21).map(Hulled::raw);

        assert_eq!(below, Err(9));
        assert_eq!(above, Err(21));
    }

    #[test]
    fn holes_are_rejected() {
        let hole = Hulled::try_make(15).map(Hulled::raw);

        assert_eq!(hole, Err(15));
    }

    #[test]
    fn signed_hull_constructs() {
        let low = Around::try_make(-3).map(Around::raw);
        let zero = Around::try_make(0).map(Around::raw);
        let below = Around::try_make(-4).map(Around::raw);

        assert_eq!(low, Ok(-3));
        assert_eq!(zero, Ok(0));
        assert_eq!(below, Err(-4));
    }

    #[test]
    fn generic_wrapper_constructs() {
        let tagged = Tagged::<()>::try_make(100).map(Tagged::raw);

        assert_eq!(tagged, Ok(100));
    }

    #[test]
    fn operation_results_stay_validated() {
        let lhs = Hulled::try_make(12).unwrap();
        let rhs = Hulled::try_make(3 + 10).unwrap();

        assert_panics(move || lhs + rhs);
    }

    #[test]
    #[should_panic(expected = "Guarded: value not in 1..10 & !{3}")]
    fn value_outside_the_hull_is_rejected_where_validation_skips() {
        let outside = loose_outside(200);

        let _ = Guarded::of(outside);
    }

    #[test]
    fn bitflag_value_on_enum_storage_keeps_its_bits() {
        let both = Duo::First | Duo::Second;

        assert_eq!(both.raw(), 0b11);
    }
}

/// A value outside the hull never reaches enum storage: validating paths
/// reject it, and paths that skip validation fail at the storage.
#[cfg(test)]
mod outside_the_hull {
    use serde_test::{
        Token,
        assert_de_tokens_error,
    };

    use super::*;

    #[test]
    #[should_panic(expected = "Entry: value not in")]
    fn friend_construction_panics() {
        let raw = 21u8;

        let _ = Entry::of(raw);
    }

    #[test]
    fn parsing_is_rejected() {
        let text = "21";

        let parsed = text.parse::<Entry>();

        assert!(parsed.is_err(), "{text}");
    }

    #[test]
    fn deserialization_is_rejected() {
        assert_de_tokens_error::<Entry>(
            &[Token::U8(21)],
            "Entry: value not in 10..=20 & !{15}: 21",
        );
    }

    #[test]
    #[should_panic(expected = "Entry: map result not in")]
    fn map_panics() {
        let entry = Entry::try_make(12).unwrap();

        let _ = entry.map(|raw| raw + 9);
    }

    #[test]
    fn try_map_is_rejected() {
        let entry = Entry::try_make(12).unwrap();

        let mapped = entry.try_map(|raw| raw + 9).map(Entry::raw);

        assert_eq!(mapped, Err(21));
    }

    #[test]
    fn checked_operation_is_rejected() {
        let lhs = Entry::try_make(11).unwrap();
        let rhs = Entry::try_make(10).unwrap();

        let sum = lhs.checked_add(rhs).map(Entry::raw);

        assert_eq!(sum, None);
    }

    /// Debug builds check the proof first; release builds reach the
    /// storage, which rejects the value.
    #[test]
    #[should_panic(expected = "typekin within proof violated")]
    fn within_friend_outside_its_domain_panics() {
        let outside = narrow_outside(200);

        let _ = Entry::of(outside);
    }
}

#[cfg(test)]
mod narrow_storage {
    use super::*;

    #[test]
    fn size_shrinks_to_the_narrow_type() {
        assert_eq!(size_of::<Meters>(), size_of::<u16>());
        assert_eq!(size_of::<Offset>(), size_of::<i8>());
    }

    #[test]
    fn values_round_trip() {
        let far = Meters::try_make(60_000).map(Meters::raw);
        let low = Offset::try_make(-100).map(Offset::raw);
        let high = Offset::try_make(100).map(Offset::raw);

        assert_eq!(far, Ok(60_000));
        assert_eq!(low, Ok(-100));
        assert_eq!(high, Ok(100));
    }

    #[test]
    fn values_past_the_domain_are_rejected() {
        let far = Meters::try_make(60_001).map(Meters::raw);
        let low = Offset::try_make(-101).map(Offset::raw);

        assert_eq!(far, Err(60_001));
        assert_eq!(low, Err(-101));
    }

    #[test]
    fn operations_read_the_raw_type() {
        let lhs = Meters::try_make(40_000).unwrap();
        let rhs = Meters::try_make(20_000).unwrap();

        assert_eq!((lhs + rhs).raw(), 60_000);
    }
}
