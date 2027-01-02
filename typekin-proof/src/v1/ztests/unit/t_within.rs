//! Checks pieces with different steps, which may overlap, by simply trying
//! every value. All values are in `-32..32`, so a set fits into the bits of a
//! `u64`.

#[cfg(test)]
mod steps {
    use crate::v1::internal::hot::Scale;
    use crate::v1::internal::int_within::{
        Verdict,
        subset,
    };
    use crate::v1::internal::rescale::{
        Hull,
        hull,
    };
    use crate::v1::{
        IntPiece,
        IntValue,
    };

    #[test]
    fn zero_is_never_negative() {
        assert_eq!(IntValue::lte0(0), IntValue::gte0(0));
        assert_eq!(IntValue::lte0(5), IntValue::new(-5));
    }

    /// `lo, lo + step, …`, `count` steps long.
    fn piece(
        lo: i128,
        step: i128,
        count: i128,
    ) -> IntPiece {
        return IntPiece::new(lo, lo + step * count).with_step(step as u128);
    }

    fn signed(value: IntValue) -> i128 {
        let magnitude = value.magnitude as i128;
        return if value.negative {
            -magnitude
        }
        else {
            magnitude
        };
    }

    fn members(pieces: &[IntPiece]) -> u64 {
        let mut bits = 0;
        for piece in pieces {
            let (lo, hi) = (signed(piece.lo), signed(piece.hi));
            for value in (lo..=hi).step_by(piece.step as usize) {
                bits |= 1 << (value + 32);
            }
        }
        return bits;
    }

    /// Calls `check` with every pair of a range of pieces, sorted by `lo`.
    fn pairs(mut check: impl FnMut([IntPiece; 2])) {
        let shapes = || {
            return (1..=4).flat_map(|step| (0..=3).map(move |n| (step, n)));
        };
        for first in -4..=2 {
            for second in first..=4 {
                for (step, count) in shapes() {
                    let left = piece(first, step, count);
                    for (step, count) in shapes() {
                        check([
                            left,
                            piece(second, step, count),
                        ]);
                    }
                }
            }
        }
    }

    #[test]
    fn subset_checks_every_source_piece() {
        let (min, max) = (IntValue::new(-32), IntValue::new(31));
        let target = [
            piece(-12, 2, 12),
            piece(-12, 3, 8),
        ];
        let covered = members(&target);
        pairs(|source| {
            let missing = members(&source) & !covered;
            let expected =
                (missing != 0).then(|| missing.trailing_zeros() as i128 - 32);
            let actual = match subset(&source, &target, min, max) {
                Verdict::Proven => None,
                Verdict::Domain(it) => Some(signed(it)),
                _ => panic!("{source:?}"),
            };
            assert_eq!(actual, expected, "{source:?}");
        });
    }

    #[test]
    fn overlapping_pieces_do_not_hide_a_hole() {
        pairs(|pieces| {
            let bits = members(&pieces);
            let span = bits.ilog2() - bits.trailing_zeros();
            let holes = bits.count_ones() != span + 1;
            let least = bits.trailing_zeros() as i128 - 32;
            let agrees = match hull(&pieces) {
                Hull::Interval(scale) => {
                    !holes
                        && scale.least == least as u128
                        && scale.span == span as u128
                }
                Hull::Holes => holes,
                Hull::Point => span == 0,
                Hull::Unknown => false,
            };
            assert!(agrees && (span != 0 || !holes), "{pieces:?}");
        });
    }

    #[test]
    fn membership_follows_the_step() {
        pairs(|pieces| {
            let bits = members(&pieces);
            for value in -32..32 {
                let expected = bits & (1 << (value + 32)) != 0;
                let value = IntValue::new(value);
                let actual = pieces.iter().any(|it| it.contains(value));
                assert_eq!(actual, expected, "{value:?} in {pieces:?}");
            }
            assert!(!pieces[1].lo.is_below(pieces[0].lo));
        });
    }

    #[test]
    fn full_residue_system_is_one_interval() {
        let pieces = core::array::from_fn::<_, 256, _>(|residue| {
            let lo = residue as i128;
            return IntPiece::new(lo, lo + 256 * 255).with_step(256);
        });
        assert!(matches!(
            hull(&pieces),
            Hull::Interval(Scale {
                least: 0,
                span: 65535
            })
        ));
        assert!(matches!(hull(&pieces[..255]), Hull::Holes));
    }

    #[test]
    fn pieces_beyond_the_cached_residues_count() {
        // Every third value, one odd and one even piece per block of 60.
        let pieces = core::array::from_fn::<_, 300, _>(|index| {
            let lo = 60 * (index as i128 / 2) + 3 * (index as i128 % 2);
            return IntPiece::new(lo, lo + 54).with_step(6);
        });
        let (min, max) = (IntValue::new(0), IntValue::new(1 << 20));
        let all = [IntPiece::new(0, 60 * 149 + 57).with_step(3)];
        assert!(matches!(subset(&all, &pieces, min, max), Verdict::Proven));
        // The last piece starts at 8943.
        assert!(matches!(
            subset(&all, &pieces[..299], min, max),
            Verdict::Domain(it) if it == IntValue::new(8943)
        ));
    }

    #[test]
    fn too_many_steps_prove_nothing() {
        let pieces = [
            IntPiece::new(0, 1 << 40).with_step(1 << 20),
            IntPiece::new(0, 3 << 40).with_step(3),
        ];
        assert!(matches!(hull(&pieces), Hull::Unknown));
    }

    mod slow {
        use super::*;

        #[test]
        fn subset_names_the_least_uncovered_member() {
            let (min, max) = (IntValue::new(-32), IntValue::new(31));
            pairs(|target| {
                let covered = members(&target);
                for lo in -3..=3 {
                    for step in 1..=5 {
                        for count in [
                            0,
                            1,
                            4,
                        ] {
                            let source = [piece(lo, step, count)];
                            let missing = members(&source) & !covered;
                            let expected = match missing {
                                0 => None,
                                _ => {
                                    Some(missing.trailing_zeros() as i128 - 32)
                                }
                            };
                            let actual =
                                match subset(&source, &target, min, max) {
                                    Verdict::Proven => None,
                                    Verdict::Domain(it) => Some(signed(it)),
                                    _ => {
                                        panic!("{source:?} against {target:?}")
                                    }
                                };
                            assert_eq!(
                                actual, expected,
                                "{source:?} against {target:?}"
                            );
                        }
                    }
                }
            });
        }
    }
}

/// The search relies on sorted pieces, so unsorted ones are rejected.
#[cfg(test)]
mod forms {
    use crate::v1::{
        IntForm,
        IntPiece,
    };

    #[test]
    #[should_panic(expected = "typekin piece order violated")]
    fn unsorted_pieces_are_rejected() {
        let _ = IntForm::new(
            const {
                &[
                    IntPiece::new(5, 9),
                    IntPiece::new(0, 3),
                ]
            },
        );
    }

    #[test]
    #[should_panic(expected = "typekin piece step violated")]
    fn step_past_the_end_is_rejected() {
        let _ = IntForm::new(const { &[IntPiece::new(0, 9).with_step(2)] });
    }

    #[test]
    #[should_panic(expected = "typekin zero step")]
    fn zero_step_is_rejected() {
        let _ = IntForm::new(const { &[IntPiece::new(0, 9).with_step(0)] });
    }
}

#[cfg(test)]
mod missing_form {
    use crate::v1::IntDomain;
    use crate::v1::internal::rescale::source_hull;

    #[test]
    #[should_panic(expected = "cannot rescale: custom validation")]
    fn rescale_reports_why_the_source_has_no_form() {
        let source =
            IntDomain::<()>::of_unsigned(8).without_form("custom validation");
        let _ = source_hull(&source, "cannot rescale: ", "holes", "point");
    }
}

/// The smallest and the largest value of an integer type.
#[cfg(test)]
mod bounds {
    use crate::v1::internal::int_within::RawInt;
    use crate::v1::{
        IntPiece,
        IntValue,
    };

    #[test]
    fn agree_with_the_full_range_of_primitives() {
        for bits in [
            8,
            16,
            32,
            64,
            128,
        ] {
            let signed = IntPiece::full(true, bits)[0];
            let unsigned = IntPiece::full(false, bits)[0];

            assert_eq!(
                RawInt::of_signed(bits).bounds(),
                (signed.lo, signed.hi)
            );
            assert_eq!(
                RawInt::of_unsigned(bits).bounds(),
                (unsigned.lo, unsigned.hi)
            );
        }
    }

    /// A packed record can give a field any number of bits.
    #[test]
    fn exist_for_other_widths() {
        let value = IntValue::new;

        assert_eq!(RawInt::of_signed(1).bounds(), (value(-1), value(0)));
        assert_eq!(RawInt::of_unsigned(1).bounds(), (value(0), value(1)));
        assert_eq!(RawInt::of_signed(7).bounds(), (value(-64), value(63)));
        assert_eq!(RawInt::of_unsigned(7).bounds(), (value(0), value(127)));
    }
}
