#[cfg(test)]
mod floats {
    use crate::FloatKind::{
        F32,
        F64,
    };
    use crate::internal::implied::{
        FloatSet,
        FloatVerdict,
        Source,
        float_from_float,
    };
    use crate::{
        FloatDomain,
        FloatFlags,
        FloatInterval,
        FloatKin,
        FloatKind,
    };

    // Every run of six consecutive nonzero values as the source against
    // every subset of them. The oracle just visits the values
    // in order; no rank arithmetic or interval walk.
    fn sweep(
        kind: FloatKind,
        points: [u64; 6],
    ) {
        for mask in 0..1 << points.len() {
            let mut intervals = [FloatInterval { lo: 0, hi: 0 }; 6];
            let mut len = 0;
            for (index, &bits) in points.iter().enumerate() {
                if mask & (1 << index) != 0 {
                    intervals[len] = FloatInterval { lo: bits, hi: bits };
                    len += 1;
                }
            }
            let target =
                FloatSet::new(kind, &intervals[..len], FloatFlags::NONE);
            for lo in 0..points.len() {
                for hi in lo..points.len() {
                    let run = [
                        FloatInterval {
                            lo: points[lo],
                            hi: points[hi],
                        },
                    ];
                    let source = FloatSet::new(kind, &run, FloatFlags::NONE);
                    let mut expected = FloatVerdict::Proven;
                    for (i, &bits) in points[lo..=hi].iter().enumerate() {
                        if mask & (1 << (lo + i)) == 0 {
                            expected = FloatVerdict::OutsideFloat(kind, bits);
                            break;
                        }
                    }
                    let result = float_from_float(source, target);
                    assert_eq!(result, expected, "{run:?} against {mask:b}");
                }
            }
        }
    }

    fn sweep_f32(mut start: f32) {
        let points = core::array::from_fn(|_| {
            let value = start;
            start = start.next_up();
            return value.to_bits() as u64;
        });
        sweep(F32, points);
    }

    #[test]
    fn f32_subnormal_transition() {
        sweep_f32(f32::from_bits(f32::MIN_POSITIVE.to_bits() - 3));
        sweep_f32(-f32::from_bits(f32::MIN_POSITIVE.to_bits() + 2));
    }

    #[test]
    fn f32_infinite_endpoints() {
        sweep_f32(f32::NEG_INFINITY);
        sweep_f32(f32::from_bits(f32::INFINITY.to_bits() - 5));
    }

    #[test]
    fn sampled_f64_exponents() {
        for exponent in (1..2047u64).step_by(97) {
            let mut start = f64::from_bits((exponent << 52) - 3);
            if exponent % 2 == 0 {
                start = -start;
            }
            let points = core::array::from_fn(|_| {
                let value = start;
                start = start.next_up();
                return value.to_bits();
            });
            sweep(F64, points);
        }
    }

    #[test]
    fn widening_gaps_count_only_if_they_contain_a_source_value() {
        let source = FloatSet::full(F32);
        let first = -1.0_f32;
        let second = first.next_up();
        let left = (first as f64).next_up();
        let right = second as f64;
        let mut intervals = [
            FloatInterval::f64(f64::NEG_INFINITY, left),
            FloatInterval::f64(right, f64::INFINITY),
        ];
        let target = FloatSet::new(F64, &intervals, FloatFlags::ALL);
        assert_eq!(float_from_float(source, target), FloatVerdict::Proven);
        intervals[1] = FloatInterval::f64(right.next_up(), f64::INFINITY);
        let target = FloatSet::new(F64, &intervals, FloatFlags::ALL);
        assert_eq!(
            float_from_float(source, target),
            FloatVerdict::OutsideFloat(F32, second.to_bits() as u64),
        );
    }

    #[test]
    fn zero_flags_are_independent_of_numeric_intervals() {
        let run = [FloatInterval::f64(-1.0, 1.0)];
        let no_zeros = FloatSet::new(F64, &run, FloatFlags::NONE);
        let split = [
            FloatInterval::f64(-1.0, (-0.0_f64).next_down()),
            FloatInterval::f64(0.0_f64.next_up(), 1.0),
        ];
        let both = FloatSet::new(F64, &split, FloatFlags::ZEROS);
        assert_eq!(float_from_float(no_zeros, both), FloatVerdict::Proven);
        assert_eq!(
            float_from_float(both, no_zeros),
            FloatVerdict::OutsideFloat(F64, (-0.0_f64).to_bits()),
        );
        let negative = FloatSet::new(
            F64,
            &run,
            FloatFlags {
                neg_zero: true,
                ..FloatFlags::NONE
            },
        );
        assert_eq!(
            float_from_float(both, negative),
            FloatVerdict::OutsideFloat(F64, 0),
        );
    }

    #[test]
    fn widening_preserves_nan_membership() {
        let nan = FloatSet::new(
            F32,
            &[],
            FloatFlags {
                nan: true,
                ..FloatFlags::NONE
            },
        );
        let not_nan = FloatSet::new(F64, &[], FloatFlags::ZEROS);
        let verdict = float_from_float(nan, not_nan);
        assert_eq!(
            verdict,
            FloatVerdict::OutsideFloat(F32, f32::NAN.to_bits() as u64),
        );
        assert_eq!(
            verdict.message("").as_str(),
            "value outside the target domain: NaN"
        );
    }

    #[test]
    fn opaque_sources_still_decide_conversion() {
        #[derive(Clone, Copy)]
        struct Opaque;
        impl FloatKin for Opaque {
            const DOMAIN: FloatDomain<Self> =
                FloatDomain::new(F64).without_form("custom validation");
        }
        const SOURCE: crate::internal::implied::SourceDomain<Opaque> =
            <Opaque as Source<_>>::DOMAIN;
        const _: () = SOURCE.prove(FloatSet::full(F64)).require("identity: ");
        assert_eq!(SOURCE.prove(FloatSet::full(F32)), FloatVerdict::Narrowing);
        let empty = FloatSet::new(F64, &[], FloatFlags::NONE);
        assert_eq!(
            SOURCE.prove(empty),
            FloatVerdict::NoForm("custom validation")
        );
    }
}

#[cfg(test)]
mod integers {
    use crate::FloatKind::{
        F32,
        F64,
    };
    use crate::internal::implied::{
        FloatSet,
        FloatVerdict,
        Source,
        float_from_int,
    };
    use crate::{
        FloatFlags,
        FloatInterval,
        FloatKind,
        IntDomain,
        IntKin,
        IntPiece,
        IntValue,
    };

    // Cast and round-trip each member independently. Stay far enough
    // inside i128 for the return cast never to saturate.
    fn exactness(
        kind: FloatKind,
        precision: u32,
    ) {
        let target = FloatSet::full(kind);
        for power in precision..precision + 6 {
            for step in 1..=24 {
                for delta in -32..=32 {
                    let start = (1i128 << power) + delta;
                    for direction in 0..2 {
                        let lo = if direction == 0 { start } else { -start };
                        let hi = lo + step * 10;
                        let input =
                            [IntPiece::new(lo, hi).with_step(step as u128)];
                        let mut expected = FloatVerdict::Proven;
                        for value in (lo..=hi).step_by(step as usize) {
                            let back = match kind {
                                F32 => value as f32 as i128,
                                F64 => value as f64 as i128,
                            };
                            if back != value {
                                expected =
                                    FloatVerdict::Inexact(IntValue::new(value));
                                break;
                            }
                        }
                        let result = float_from_int(&input, target);
                        assert_eq!(result, expected, "{input:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn f32_exactness_at_step_boundaries() {
        exactness(F32, f32::MANTISSA_DIGITS);
    }

    #[test]
    fn f64_exactness_at_step_boundaries() {
        exactness(F64, f64::MANTISSA_DIGITS);
    }

    #[test]
    fn first_inexact_precedes_target_rejection_in_value_order() {
        let target = FloatSet::new(F32, &[], FloatFlags::NONE);
        let pieces = [
            IntPiece::new(-(1 << 24) - 1, -1).with_step(2),
            IntPiece::new(0, 1 << 28).with_step(2),
        ];
        let verdict = float_from_int(&pieces, target);
        let first = IntValue::new(-(1 << 24) - 1);
        assert_eq!(verdict, FloatVerdict::Inexact(first));
        assert_eq!(
            verdict.message("within: ").as_str(),
            "within: value not exactly representable: -16777217",
        );
    }

    #[test]
    fn u128_at_the_f32_ceiling() {
        let target = FloatSet::full(F32);
        let step = 1u128 << 104;
        let last = u128::MAX - (step - 1);
        let exact = [IntPiece::gte0(0, last).with_step(step)];
        assert_eq!(float_from_int(&exact, target), FloatVerdict::Proven);
        let too_wide = [IntPiece::gte0(last, u128::MAX)];
        assert_eq!(
            float_from_int(&too_wide, target),
            FloatVerdict::Inexact(IntValue::gte0(last + 1)),
        );
    }

    #[test]
    fn first_inexact_after_the_signed_minimum() {
        let source = IntDomain::<()>::new(true, 128).form().unwrap();
        let target = FloatSet::full(F64);
        assert_eq!(
            float_from_int(source.pieces(), target),
            FloatVerdict::Inexact(IntValue::new(i128::MIN + 1)),
        );
    }

    #[test]
    fn progressions_skip_only_covered_members() {
        let intervals = [
            FloatInterval::f64(f64::NEG_INFINITY, -3.5),
            FloatInterval::f64((-3.0_f64).next_up(), 4.0_f64.next_down()),
            FloatInterval::f64(4.5, 17.0),
        ];
        let target = FloatSet::new(
            F64,
            &intervals,
            FloatFlags {
                neg_zero: true,
                ..FloatFlags::NONE
            },
        );
        for step in 1..=19 {
            for lo in -32..=16 {
                for count in 0..=9 {
                    let hi = lo + step * count;
                    let input = [IntPiece::new(lo, hi).with_step(step as u128)];
                    let mut expected = FloatVerdict::Proven;
                    for value in (lo..=hi).step_by(step as usize) {
                        if matches!(value, -3 | 0 | 4 | 18..) {
                            expected =
                                FloatVerdict::OutsideInt(IntValue::new(value));
                            break;
                        }
                    }
                    let result = float_from_int(&input, target);
                    assert_eq!(result, expected, "{input:?}");
                }
            }
        }
    }

    #[test]
    fn signed_table_uses_ascending_raw_values() {
        #[derive(Clone, Copy)]
        struct Byte;
        impl IntKin for Byte {
            const DOMAIN: IntDomain<Self> = IntDomain::new(true, 8)
                .without_form("custom validation")
                .with_table(
                    &const {
                        let mut table = [false; 256];
                        table[1] = true;
                        table[131] = true;
                        table
                    },
                );
        }
        const RESULT: FloatVerdict =
            <Byte as Source<_>>::DOMAIN.prove(FloatSet::new(
                F32,
                &[FloatInterval::f32(-127.0, -127.0)],
                FloatFlags::NONE,
            ));
        assert_eq!(RESULT, FloatVerdict::OutsideInt(IntValue::new(3)));
    }
}

#[cfg(test)]
mod trust {
    use crate::FloatKind::{
        F32,
        F64,
    };
    use crate::internal::implied::{
        FloatVerdict,
        Source,
    };
    use crate::{
        IntDomain,
        IntForm,
        IntKin,
        IntPiece,
        IntValue,
    };

    #[test]
    fn unvouched_subset_cannot_establish_exactness() {
        #[derive(Clone, Copy)]
        struct Wide(u32);
        impl Wide {
            fn raw(self) -> u32 {
                return self.0;
            }
        }
        impl IntKin for Wide {
            const DOMAIN: IntDomain<Self> = IntDomain::new(false, 32)
                .with_form(IntForm::new(&[IntPiece::new(0, 65535)]));
        }
        const RESULT: FloatVerdict = {
            let source = <Wide as Source<_>>::DOMAIN;
            source.check_raw(Wide::raw);
            source.prove_exact(F64).require("u32 into f64: ");
            source.prove_exact(F32)
        };
        assert_eq!(RESULT, FloatVerdict::Inexact(IntValue::new(16777217)));
    }

    #[test]
    #[should_panic(expected = "published domain does not match the raw type")]
    fn unvouched_raw_width_is_checked_against_the_method() {
        struct Incorrect(u64);
        impl Incorrect {
            fn raw(&self) -> u64 {
                return self.0;
            }
        }
        impl IntKin for Incorrect {
            const DOMAIN: IntDomain<Self> = IntDomain::new(false, 8);
        }
        let source = <Incorrect as Source<_>>::DOMAIN;
        source.check_raw(Incorrect::raw);
    }
}
