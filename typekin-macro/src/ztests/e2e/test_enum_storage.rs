//! Enum storage (ADR 0012): the hull as the storage type, which rustc and
//! LLVM read; holes stay validation's.

use core::mem::size_of;

use typekin::prelude::*;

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
    fn opting_out_keeps_the_primitive() {
        assert_eq!(size_of::<Option<Unhulled>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn visible_field_keeps_the_primitive() {
        assert_eq!(size_of::<Option<Visible>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn plain_storage_keeps_and_lends_the_primitive() {
        let lent = Lent::try_make(5).unwrap();

        assert_eq!(*AsRef::<u8>::as_ref(&lent), 5);
        assert_eq!(size_of::<Option<Lent>>(), 2 * size_of::<u8>());
    }

    /// Also in a build where every type uses `unsafe`.
    #[test]
    fn explicit_borrow_without_unsafe_keeps_and_lends_the_primitive() {
        #[typekin::integral(domain = ..=100, with = as_ref)]
        struct Percent(u8);

        let raw = 12;
        let value = Percent::try_make(raw).unwrap();

        assert_eq!(*AsRef::<u8>::as_ref(&value), raw);
        assert_eq!(size_of::<Option<Percent>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn plain_storage_of_a_domain_without_zero_keeps_and_lends_non_zero() {
        let raw = 5;
        let lent = LentNonZero::try_make(raw).unwrap();

        assert_eq!(*AsRef::<u8>::as_ref(&lent), raw);
        assert_eq!(size_of::<Option<LentNonZero>>(), size_of::<u8>());
    }

    #[test]
    fn explicit_storage_includes_the_last_allowed_hull() {
        #[typekin::integral(
            domain = ..=255,
            overlay = [limit, enum_storage],
        )]
        struct Explicit(u16);

        assert_eq!(size_of::<Option<Explicit>>(), size_of::<u16>());
        assert_eq!(Explicit::DOMAIN.max().unwrap().raw(), 255);
    }

    #[test]
    fn later_storage_overlay_wins() {
        #[typekin::integral(
            domain = ..=1000,
            overlay = [narrow_storage, niche_storage],
        )]
        struct Niche(u32);
        #[typekin::integral(
            domain = ..=1000,
            overlay = [niche_storage, narrow_storage],
        )]
        struct Narrow(u32);

        assert_eq!(size_of::<Niche>(), size_of::<u32>());
        assert_eq!(size_of::<Option<Niche>>(), size_of::<u32>());
        assert_eq!(size_of::<Narrow>(), size_of::<u16>());
        assert_eq!(size_of::<Option<Narrow>>(), 2 * size_of::<u16>());
    }

    #[test]
    fn later_behavior_overlay_leaves_the_storage() {
        #[typekin::integral(
            domain = ..=1000,
            overlay = [narrow_storage, sequential],
        )]
        struct Narrow(u32);

        assert_eq!(size_of::<Narrow>(), size_of::<u16>());
    }

    #[test]
    fn one_more_value_keeps_the_primitive() {
        #[typekin::limit(domain = ..=256, overlay = unsafe)]
        struct Wider(u16);

        assert_eq!(size_of::<Option<Wider>>(), 2 * size_of::<u16>());
        assert_eq!(Wider::DOMAIN.max().unwrap().raw(), 256);
    }

    #[test]
    fn large_hull_keeps_the_primitive() {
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
}

#[cfg(test)]
mod construction {
    use super::*;

    #[test]
    fn the_hull_constructs_except_its_hole() {
        for (raw, expected) in [
            (9, Err(9)),
            (10, Ok(10)),
            (15, Err(15)),
            (20, Ok(20)),
            (21, Err(21)),
        ] {
            let result = Hulled::try_make(raw).map(Hulled::raw);

            assert_eq!(result, expected, "{raw}");
        }
    }

    #[test]
    fn signed_hull_constructs() {
        for (raw, expected) in [
            (-4, Err(-4)),
            (-3, Ok(-3)),
            (0, Ok(0)),
            (3, Ok(3)),
            (4, Err(4)),
        ] {
            let result = Around::try_make(raw).map(Around::raw);

            assert_eq!(result, expected, "{raw}");
        }
    }

    #[test]
    fn generic_type_constructs() {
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
    fn bitflag_value_on_enum_storage_keeps_its_bits() {
        let both = Duo::First | Duo::Second;

        assert_eq!(both.raw(), 0b11);
    }
}

/// The derived comparisons compare the storage enum in variant order, the
/// order of the raw values, also across zero on a signed type.
#[cfg(test)]
mod ordering {
    use super::*;

    #[test]
    fn signed_enum_storage_orders_by_value() {
        let negative = Around::try_make(-2).unwrap();
        let positive = Around::try_make(1).unwrap();

        assert!(negative < positive, "{negative:?} < {positive:?}");
        assert_eq!(negative.cmp(&positive), core::cmp::Ordering::Less);
        assert_eq!(negative.max(positive), positive);
    }

    #[test]
    fn signed_narrow_storage_orders_by_value() {
        let negative = Tilt::try_make(-100).unwrap();
        let positive = Tilt::try_make(50).unwrap();

        assert!(negative < positive, "{negative:?} < {positive:?}");
        assert_eq!(negative.cmp(&positive), core::cmp::Ordering::Less);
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

    #[test]
    #[should_panic(expected = "Entry: value not in 10..=20 & !{15}")]
    fn mapped_value_outside_the_hull_panics() {
        let outside = Loose(200);

        let _ = Entry::of(outside);
    }
}

#[cfg(test)]
mod narrow_storage {
    use super::*;

    #[test]
    fn size_shrinks_to_the_narrow_type() {
        assert_eq!(size_of::<Meters>(), size_of::<u16>());
        assert_eq!(size_of::<Percent>(), size_of::<u8>());
        assert_eq!(size_of::<Tilt>(), size_of::<i8>());
        assert_eq!(size_of::<Altitude>(), size_of::<u16>());
    }

    #[test]
    fn primitive_ends_at_the_domain() {
        let far = Meters::try_make(60_000).map(Meters::raw);
        let past = Meters::try_make(60_001).map(Meters::raw);

        assert_eq!(far, Ok(60_000));
        assert_eq!(past, Err(60_001));
    }

    #[test]
    fn operations_read_the_raw_type() {
        let lhs = Meters::try_make(40_000).unwrap();
        let rhs = Meters::try_make(20_000).unwrap();

        assert_eq!((lhs + rhs).raw(), 60_000);
    }

    #[test]
    fn every_unsigned_value_round_trips() {
        for raw in 0..=300 {
            let expected = if raw <= 200 { Ok(raw) } else { Err(raw) };
            let stored = Percent::try_make(raw).ok();

            assert_eq!(Percent::try_make(raw).map(Percent::raw), expected);
            assert_eq!(stored.map(Percent::raw), expected.ok());
        }
    }

    #[test]
    fn every_signed_value_round_trips() {
        for raw in -200..=200 {
            let valid = (-100..=100).contains(&raw);
            let expected = if valid { Ok(raw) } else { Err(raw) };
            let stored = Tilt::try_make(raw).ok();

            assert_eq!(Tilt::try_make(raw).map(Tilt::raw), expected);
            assert_eq!(stored.map(Tilt::raw), expected.ok());
        }
    }

    #[test]
    fn every_value_away_from_zero_round_trips() {
        for raw in 900..=1200 {
            let valid = (1000..=1100).contains(&raw);
            let expected = if valid { Ok(raw) } else { Err(raw) };
            let stored = Altitude::try_make(raw).ok();

            assert_eq!(Altitude::try_make(raw).map(Altitude::raw), expected);
            assert_eq!(stored.map(Altitude::raw), expected.ok());
        }
    }

    #[test]
    fn narrow_storage_is_built_and_read_in_const() {
        const LOW: i64 = match Tilt::try_make(-100) {
            Ok(it) => it.raw(),
            Err(_) => 0,
        };

        assert_eq!(LOW, -100);
    }

    #[test]
    fn operations_read_the_narrow_value() {
        let lhs = Percent::try_make(150).unwrap();
        let rhs = Percent::try_make(50).unwrap();
        let low = Tilt::try_make(-100).unwrap();

        assert_eq!((lhs + rhs).raw(), 200);
        assert_eq!((low * Tilt::try_make(-1).unwrap()).raw(), 100);
    }

    #[test]
    fn a_large_hull_keeps_the_primitive() {
        assert_eq!(size_of::<Option<Meters>>(), 2 * size_of::<u16>());
    }
}

/// With the overlay `unsafe`, a hull of at most 256 values takes an enum without
/// a storage overlay.
#[cfg(test)]
mod automatic {
    use super::*;

    #[test]
    fn option_takes_a_niche() {
        assert_eq!(size_of::<Option<Hulled>>(), size_of::<Hulled>());
        assert_eq!(size_of::<Option<Around>>(), size_of::<Around>());
    }

    #[test]
    fn a_small_hull_gives_option_a_niche() {
        assert_eq!(size_of::<Percent>(), size_of::<u8>());
        assert_eq!(size_of::<Option<Percent>>(), 1);
        assert_eq!(size_of::<Option<Tilt>>(), 1);
        assert_eq!(size_of::<Option<Altitude>>(), 2);
    }

    #[test]
    fn automatic_storage_includes_the_last_allowed_hull() {
        #[typekin::limit(domain = ..=255, overlay = unsafe)]
        struct Automatic(u16);

        assert_eq!(size_of::<Option<Automatic>>(), size_of::<u16>());
        assert_eq!(Automatic::DOMAIN.max().unwrap().raw(), 255);
    }

    #[test]
    fn automatic_storage_lends_no_raw_value() {
        assert_not_impl!(Hulled: AsRef<u8>);
        assert_not_impl!(Around: AsRef<i16>);
    }
}

/// Without the overlay `unsafe`, only `enum_storage` takes an enum.
#[cfg(test)]
mod unsafe_off {
    use super::*;

    #[test]
    fn small_hull_keeps_the_primitive() {
        #[typekin::integral(domain = ..=100)]
        struct Percent(u8);

        assert_eq!(size_of::<Option<Percent>>(), 2 * size_of::<u8>());
    }

    #[test]
    fn small_narrow_hull_keeps_the_primitive() {
        #[typekin::integral(domain = ..=200, overlay = narrow_storage)]
        struct Percent(u32);
        #[typekin::integral(domain = -100..=100, overlay = narrow_storage)]
        struct Tilt(i64);

        assert_eq!(size_of::<Option<Percent>>(), 2 * size_of::<u8>());
        assert_eq!(size_of::<Option<Tilt>>(), 2 * size_of::<i8>());
    }
}
