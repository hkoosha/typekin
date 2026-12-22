use typekin::proof::{
    IntKin,
    Piece,
    Value,
};

use crate::fx_within::*;
use crate::*;

/// The domain available to a target in any crate.
#[cfg(test)]
mod publication {
    use super::*;

    #[test]
    fn refine_changes_extremes_but_not_the_published_set() {
        let domain = Refined::DOMAIN;
        let form = domain.form().unwrap();
        let table = domain.table().unwrap();

        assert_eq!(form.modulus(), 1);
        assert_eq!(
            form.pieces(),
            &[
                Piece {
                    residue: 0,
                    lo: Value::non_negative(1),
                    hi: Value::non_negative(100),
                }
            ]
        );
        for raw in u8::MIN..=u8::MAX {
            assert_eq!(
                table[usize::from(raw)],
                (1..=100).contains(&raw),
                "{raw}"
            );
        }
        assert_eq!(domain.min().unwrap().raw(), 10);
        assert_eq!(domain.max().unwrap().raw(), 20);
    }

    #[test]
    fn visible_field_publishes_every_raw_value() {
        let domain = Open::DOMAIN;

        assert_eq!(
            domain.form().unwrap().pieces(),
            &[
                Piece {
                    residue: 0,
                    lo: Value::non_negative(0),
                    hi: Value::non_negative(255),
                }
            ]
        );
        assert_eq!(domain.table().unwrap(), &[true; 256]);
    }

    #[test]
    fn opaque_form_explains_the_missing_proof() {
        let domain = OpaqueBits::DOMAIN;

        assert!(domain.form().is_none());
        assert_eq!(
            domain.no_form(),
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

#[cfg(test)]
mod constness {
    use super::*;

    #[test]
    fn nightly_konst_constructs_in_a_const_item() {
        const PERCENT: Percent = percent!(42);
        const BYTE: ConstByte = ConstByte::of(PERCENT);

        assert_eq!(BYTE.raw(), 42);
    }
}

#[cfg(test)]
mod typekin_friends {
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
    fn check_the_friend_does_not_imply_runs() {
        let three = small(3);

        let _ = Sparse::of(three);
    }

    /// `Small` does not vouch for its domain (`unsafe_code = deny`), so
    /// the check its domain implies still runs.
    #[test]
    #[should_panic(expected = "Sparse: value not in 1..10 & !{3}")]
    fn check_an_unvouched_friend_implies_runs() {
        let outside = small_outside(200);

        let _ = Sparse::of(outside);
    }

    #[test]
    #[should_panic(expected = "SparseChecked: value not in 1..10 & !{3}")]
    fn friend_without_the_marker_checks_everything() {
        let outside = small_outside(200);

        let _ = SparseChecked::of(outside);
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
    fn try_of_reports_a_check_the_friend_does_not_imply() {
        let three = small(3);

        let sparse = Sparse::try_of(three);

        assert_eq!(sparse.unwrap_err(), 3, "{three:?}");
    }

    #[test]
    fn try_of_reports_a_check_an_unvouched_friend_implies() {
        let outside = small_outside(200);

        let sparse = Sparse::try_of(outside);

        assert_eq!(sparse.unwrap_err(), 200, "{outside:?}");
    }
}

/// `typekin` text friends trust the source's published literal domain.
#[cfg(test)]
mod typekin_text_friends {
    use super::*;

    #[test]
    fn implied_source_constructs_its_value() {
        let color = Color::try_make(String::from("green")).unwrap();

        let paint = Paint::of(color);

        assert_eq!(paint.as_str(), "green");
    }

    #[test]
    fn implied_source_skips_validation_only_when_vouched() {
        let outside = color_outside("purple");
        if cfg!(typekin_no_unsafe) {
            assert_panics(move || Paint::of(outside));
            return;
        }

        let paint = Paint::of(outside);

        assert_eq!(paint.as_str(), "purple");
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
    fn try_of_skips_what_the_source_implies() {
        let outside = color_outside("purple");

        let paint = Paint::try_of(outside);

        assert_eq!(paint.is_ok(), !cfg!(typekin_no_unsafe));
        if let Ok(value) = paint {
            assert_eq!(value.as_str(), "purple");
        }
    }

    #[test]
    fn try_of_reports_an_invalid_value() {
        let shade = Shade::try_make(String::from("black")).unwrap();

        let pigment = Pigment::try_of(shade);

        assert!(pigment.is_err());
    }
}

/// `via` friends: a type that is no typekin type converts into a typekin
/// type (or a primitive) whose domain stands for its own.
#[cfg(test)]
mod via_friends {
    use super::*;

    #[test]
    fn friend_converts_through_its_via_type() {
        let reading = Reading(40);

        let gauge: Gauge = Gauge::of(reading);

        assert_eq!(gauge.raw(), 40, "{reading:?}");
    }

    #[test]
    fn conversion_into_the_via_type_decides_the_value() {
        let reading = Reading(180);

        let gauge = Gauge::of(reading);

        assert_eq!(gauge.raw(), 100, "{reading:?}");
    }

    #[test]
    fn friend_compares_through_its_via_type() {
        let reading = Reading(40);
        let gauge = Gauge::try_make(40).unwrap();

        assert!(gauge == reading, "{reading:?}");
        assert!(gauge < Reading(41), "{reading:?}");
    }

    #[test]
    fn friend_math_result_is_still_validated() {
        let reading = Reading(60);
        let gauge = Gauge::try_make(150).unwrap();

        assert_eq!((Gauge::of(reading) + reading).raw(), 120);
        assert_panics(move || gauge + reading);
    }

    #[test]
    fn generic_target_converts_through_its_via_type() {
        let reading = Reading(70);

        let gauge = GaugeOf::<In>::of(reading);

        assert_eq!(gauge.raw(), 70, "{reading:?}");
    }

    #[test]
    fn primitive_via_type_converts() {
        let level = Level(u8::MAX);

        let wide = Level16::of(level);

        assert_eq!(wide.raw(), 255, "{level:?}");
    }

    #[test]
    fn bitflag_value_converts_through_its_via_type() {
        let reading = Reading(0b1_0011);

        let wire = WireValue::of(reading);

        assert_eq!(wire.bits(), 0b0011, "{reading:?}");
    }

    #[test]
    fn typekin_friend_constructs_through_its_via_type() {
        let tally = Tally(2);

        let sparse = SparseTally::of(tally);

        assert_eq!(sparse.raw(), 2, "{tally:?}");
    }

    /// `Small` does not vouch for its domain, so `via` it runs every
    /// check.
    #[test]
    #[should_panic(expected = "SparseTally: value not in 1..10 & !{3}")]
    fn typekin_friend_runs_what_an_unvouched_via_type_implies() {
        let tally = Tally(200);

        let _ = SparseTally::of(tally);
    }

    #[test]
    #[should_panic(expected = "SparseTally: value not in 1..10 & !{3}")]
    fn typekin_friend_runs_what_its_via_type_does_not_imply() {
        let tally = Tally(3);

        let _ = SparseTally::of(tally);
    }
}

/// `typekin` friends convert through the source's raw value, never through
/// `Into`, and a value the target's raw type cannot hold is never
/// truncated into it.
#[cfg(test)]
mod typekin_raw_values {
    use super::*;

    #[test]
    fn friend_reads_the_raw_value_not_into() {
        let offset = Offset::try_make(7).unwrap();

        let tiny = Tiny::of(offset);

        assert_eq!(tiny.raw(), 7, "{offset:?}");
    }

    #[test]
    fn via_friend_reads_the_raw_value_not_into() {
        let dial = Dial(7);

        let tiny = TinyDial::of(dial);

        assert_eq!(tiny.raw(), 7, "{dial:?}");
    }

    #[test]
    fn wider_source_value_that_fits_constructs() {
        let wide = Wide::try_make(50).unwrap();

        let narrowed = Narrowed::of(wide);

        assert_eq!(narrowed.raw(), 50, "{wide:?}");
    }

    #[test]
    #[should_panic(expected = "Narrowed: value not in ..=100")]
    fn wider_source_value_is_not_truncated() {
        let wide = Wide::try_make(300).unwrap();

        let _ = Narrowed::of(wide);
    }

    #[test]
    fn try_of_rejects_a_wider_source_value() {
        let wide = Wide::try_make(300).unwrap();

        let narrowed = Narrowed::try_of(wide);

        assert!(narrowed.is_err(), "{wide:?}");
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

    #[test]
    #[should_panic(expected = "HugeSparse: value not in 1..10")]
    fn typekin_friend_into_a_128_bit_target_runs_what_an_unvouched_source_implies()
     {
        let outside = small_outside(200);

        let _ = HugeSparse::of(outside);
    }

    #[test]
    fn callback_indexing_a_table_constructs() {
        let reach = Reach::try_make(5).unwrap();

        let indexed = Indexed::of(reach);

        assert_eq!(indexed.raw(), 5, "{reach:?}");
    }

    #[test]
    fn callback_indexing_a_table_leaves_the_domain_checked() {
        let reach = Reach::try_make(9).unwrap();

        let indexed = Indexed::try_of(reach);

        assert_eq!(indexed.unwrap_err(), 9, "{reach:?}");
    }
}

/// Sources that do not vouch for their published domain
/// (`typekin::proof`): a hand-written look-alike and a genuine type under
/// `unsafe_code = deny`. Targets validate their values instead of trusting
/// the published domain.
#[cfg(test)]
mod unvouched {
    use super::*;

    #[test]
    fn ordinary_source_vouches_unless_unsafe_is_disabled() {
        let domain = Centile::DOMAIN;

        assert_eq!(domain.is_vouched(), !cfg!(typekin_no_unsafe));
    }

    #[test]
    fn a_generated_type_under_deny_does_not_vouch() {
        let domain = DeniedLevel::DOMAIN;

        assert!(!domain.is_vouched());
    }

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
    fn typekin_friend_rejects_a_lying_look_alike() {
        let lying = LookAlike(200);

        let share = Share::try_of(lying);

        assert_eq!(share.unwrap_err(), 200, "{lying:?}");
    }

    #[test]
    fn rescale_clamps_a_lying_look_alike_into_the_domain() {
        let lying = LookAlike(250);

        let decile = Decile::rescale(lying);

        assert_eq!(decile.raw(), 10, "{lying:?}");
    }

    #[test]
    fn within_converts_a_denied_source() {
        let level = DeniedLevel::try_make(50).unwrap();

        let level100 = Level100::of(level);

        assert_eq!(level100.raw(), 50, "{level:?}");
    }
}
