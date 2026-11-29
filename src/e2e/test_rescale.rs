use crate::fx_rescale::*;
use crate::*;

/// 8-bit sources onto 8-bit targets under every rounding mode, at every
/// source value, against an `f64` reference.
#[cfg(test)]
mod exhaustive {
    use super::*;

    #[test]
    fn half_away_maps_every_u8() {
        for raw in u8::MIN..=u8::MAX {
            let expected =
                reference(raw.into(), (0, 255), (0, 100), Mode::HalfAway);

            assert_eq!(
                i128::from(HalfAway::rescale(raw).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn half_away_maps_every_level() {
        for raw in 0..=200u8 {
            let level = Level::try_make(raw).unwrap();
            let expected =
                reference(raw.into(), (0, 200), (0, 100), Mode::HalfAway);

            assert_eq!(
                i128::from(HalfAway::rescale(level).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn half_away_maps_every_signed_value() {
        for raw in i8::MIN..=i8::MAX {
            let expected =
                reference(raw.into(), (-128, 127), (-50, 50), Mode::HalfAway);

            assert_eq!(
                i128::from(SignedHalfAway::rescale(raw).raw()),
                expected,
                "{raw}"
            );
        }
        for raw in -100..=100i8 {
            let swing = Swing::try_make(raw).unwrap();
            let expected =
                reference(raw.into(), (-100, 100), (-50, 50), Mode::HalfAway);

            assert_eq!(
                i128::from(SignedHalfAway::rescale(swing).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn floor_maps_every_u8() {
        for raw in u8::MIN..=u8::MAX {
            let expected =
                reference(raw.into(), (0, 255), (0, 100), Mode::Floor);

            assert_eq!(
                i128::from(Floor::rescale(raw).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn floor_maps_every_level() {
        for raw in 0..=200u8 {
            let level = Level::try_make(raw).unwrap();
            let expected =
                reference(raw.into(), (0, 200), (0, 100), Mode::Floor);

            assert_eq!(
                i128::from(Floor::rescale(level).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn floor_maps_every_signed_value() {
        for raw in i8::MIN..=i8::MAX {
            let expected =
                reference(raw.into(), (-128, 127), (-50, 50), Mode::Floor);

            assert_eq!(
                i128::from(SignedFloor::rescale(raw).raw()),
                expected,
                "{raw}"
            );
        }
        for raw in -100..=100i8 {
            let swing = Swing::try_make(raw).unwrap();
            let expected =
                reference(raw.into(), (-100, 100), (-50, 50), Mode::Floor);

            assert_eq!(
                i128::from(SignedFloor::rescale(swing).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn ceil_maps_every_u8() {
        for raw in u8::MIN..=u8::MAX {
            let expected =
                reference(raw.into(), (0, 255), (0, 100), Mode::Ceil);

            assert_eq!(i128::from(Ceil::rescale(raw).raw()), expected, "{raw}");
        }
    }

    #[test]
    fn ceil_maps_every_level() {
        for raw in 0..=200u8 {
            let level = Level::try_make(raw).unwrap();
            let expected =
                reference(raw.into(), (0, 200), (0, 100), Mode::Ceil);

            assert_eq!(
                i128::from(Ceil::rescale(level).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn ceil_maps_every_signed_value() {
        for raw in i8::MIN..=i8::MAX {
            let expected =
                reference(raw.into(), (-128, 127), (-50, 50), Mode::Ceil);

            assert_eq!(
                i128::from(SignedCeil::rescale(raw).raw()),
                expected,
                "{raw}"
            );
        }
        for raw in -100..=100i8 {
            let swing = Swing::try_make(raw).unwrap();
            let expected =
                reference(raw.into(), (-100, 100), (-50, 50), Mode::Ceil);

            assert_eq!(
                i128::from(SignedCeil::rescale(swing).raw()),
                expected,
                "{raw}"
            );
        }
    }

    #[test]
    fn half_away_rounds_a_negative_tie_down() {
        let swing = Swing::try_make(-1).unwrap();

        // -50 + 99 / 2 = -0.5: away from zero is -1.
        assert_eq!(SignedHalfAway::rescale(swing).raw(), -1);
        assert_eq!(SignedFloor::rescale(swing).raw(), -1);
        assert_eq!(SignedCeil::rescale(swing).raw(), 0);
    }
}

/// Wide sources and targets: the map never overflows its intermediate.
#[cfg(test)]
mod wide {
    use super::*;

    /// `value` (a `u64`) onto `0..=255`, rounded half up.
    fn u64_onto_u8(value: u64) -> u128 {
        return nearest(u128::from(value) * 255, u128::from(u64::MAX));
    }

    #[test]
    fn u64_onto_u8_maps_the_ends() {
        let zero = 0u64;
        let max = u64::MAX;

        assert_eq!(Shade::rescale(zero).raw(), 0);
        assert_eq!(Shade::rescale(max).raw(), 255);
    }

    #[test]
    fn u64_onto_u8_has_no_intermediate_overflow() {
        for value in [
            1,
            u64::MAX / 2,
            u64::MAX / 2 + 1,
            u64::MAX / 255,
            u64::MAX / 255 + 1,
            u64::MAX - 1,
        ] {
            let expected = u64_onto_u8(value);

            assert_eq!(
                u128::from(Shade::rescale(value).raw()),
                expected,
                "{value}"
            );
        }
    }

    #[test]
    fn i64_onto_u8_maps_signed_bounds() {
        let min = i64::MIN;
        let minus_one = -1i64;
        let zero = 0i64;
        let max = i64::MAX;

        assert_eq!(Shade::rescale(min).raw(), 0);
        // 255 * (2^63 - 1) / (2^64 - 1) is just below 127.5.
        assert_eq!(Shade::rescale(minus_one).raw(), 127);
        // 255 * 2^63 / (2^64 - 1) is just above 127.5.
        assert_eq!(Shade::rescale(zero).raw(), 128);
        assert_eq!(Shade::rescale(max).raw(), 255);
    }

    #[test]
    fn u128_onto_u8_divides_a_wide_product() {
        let below_half = u128::MAX / 2;
        let above_half = u128::MAX / 2 + 1;

        assert_eq!(Shade::rescale(0u128).raw(), 0);
        assert_eq!(Shade::rescale(below_half).raw(), 127);
        assert_eq!(Shade::rescale(above_half).raw(), 128);
        assert_eq!(Shade::rescale(u128::MAX).raw(), 255);
    }

    #[test]
    fn u8_onto_u128_spans_the_whole_target() {
        let step = u128::MAX / 255;

        assert_eq!(Huge::rescale(0u8).raw(), 0);
        assert_eq!(Huge::rescale(1u8).raw(), step);
        assert_eq!(Huge::rescale(128u8).raw(), 128 * step);
        assert_eq!(Huge::rescale(255u8).raw(), u128::MAX);
    }

    #[test]
    fn i128_onto_a_signed_target_maps_signed_bounds() {
        let minus_one = -1i128;
        let zero = 0i128;

        assert_eq!(Tilt::rescale(i128::MIN).raw(), -10);
        // -10 + 20 * (2^127 - 1) / (2^128 - 1): just below zero.
        assert_eq!(Tilt::rescale(minus_one).raw(), 0);
        // -10 + 20 * 2^127 / (2^128 - 1): just above zero.
        assert_eq!(Tilt::rescale(zero).raw(), 0);
        assert_eq!(Tilt::rescale(i128::MAX).raw(), 10);
    }

    #[test]
    fn u128_onto_a_signed_target_maps_the_ends() {
        let half = u128::MAX / 2;

        assert_eq!(Tilt::rescale(0u128).raw(), -10);
        assert_eq!(Tilt::rescale(half).raw(), 0);
        assert_eq!(Tilt::rescale(u128::MAX).raw(), 10);
    }

    #[test]
    fn usize_onto_u8_maps_the_ends() {
        assert_eq!(Shade::rescale(0usize).raw(), 0);
        assert_eq!(Shade::rescale(usize::MAX).raw(), 255);
    }
}

/// `Rescale` beside other friendship and settings.
#[cfg(test)]
mod friends {
    use super::*;

    #[test]
    fn via_friend_converts_before_it_rescales() {
        let top = Reading(250);
        let one = Reading(1);

        assert_eq!(ViaLevel::rescale(top).raw(), 100);
        // 1 / 2 rounds half away from zero.
        assert_eq!(ViaLevel::rescale(one).raw(), 1);
    }

    #[test]
    fn within_and_rescale_share_a_source() {
        let level = Level::try_make(100).unwrap();

        assert_eq!(Both::of(level).raw(), 100);
        // 100 * 255 / 200 = 127.5.
        assert_eq!(Both::rescale(level).raw(), 128);
    }

    #[test]
    fn own_primitive_keeps_its_comparisons() {
        let five = HalfAway::try_make(5).unwrap();

        assert_eq!(HalfAway::rescale(255u8).raw(), 100);
        assert!(five == 5u8);
        assert!(5u8 == five);
    }

    #[test]
    fn generic_target_rescales() {
        let tagged: Tagged<In> = Tagged::rescale(255u8);

        assert_eq!(tagged.raw(), 100);
    }

    #[test]
    fn panic_at_nothing_keeps_rescale() {
        let quiet: Quiet = Quiet::rescale(128u8);

        assert_eq!(quiet.raw(), 50);
    }

    #[test]
    fn bitflag_value_rescales() {
        let top = 255u8;

        assert_eq!(AccessValue::rescale(top).bits(), 0b111);
        assert_eq!(AccessValue::rescale(0u8).bits(), 0);
    }

    #[test]
    fn lax_target_rescales() {
        assert_eq!(Loose::rescale(255u8).raw(), 100);
    }
}

#[cfg(test)]
mod absence {
    use super::*;
    use crate::assert_no_associated_fn;

    #[test]
    fn no_rescale_without_a_rescale_friend() {
        assert_no_associated_fn!(Level, rescale);
    }
}
