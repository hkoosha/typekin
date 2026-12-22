#[cfg(test)]
mod floats {
    use crate::FloatKind::{
        F32,
        F64,
    };
    use crate::implied::{
        FloatSet,
        FloatVerdict,
        Source,
        float_from_float,
    };
    use crate::{
        FloatDomain,
        FloatKin,
        FloatKind,
    };

    // Every choice of open/closed source ends against every subset of
    // six consecutive nonzero values. The oracle just visits the values
    // in order; no rank arithmetic or interval walk.
    fn sweep(
        kind: FloatKind,
        points: [u64; 6],
    ) {
        for mask in 0..1 << points.len() {
            let mut intervals = [(0, true, 0, true); 6];
            let mut len = 0;
            for (index, &bits) in points.iter().enumerate() {
                if mask & (1 << index) != 0 {
                    intervals[len] = (bits, true, bits, true);
                    len += 1;
                }
            }
            let target =
                FloatSet::new(kind, &intervals[..len], false, false, false);
            for lo in 0..points.len() {
                for hi in lo + 1..points.len() {
                    for ends in 0..4 {
                        let left = ends & 1 != 0;
                        let right = ends & 2 != 0;
                        let run = [(points[lo], left, points[hi], right)];
                        let source =
                            FloatSet::new(kind, &run, false, false, false);
                        let mut expected = FloatVerdict::Proven;
                        let start = lo + !left as usize;
                        let end = hi + right as usize;
                        for (i, &bits) in points[start..end].iter().enumerate()
                        {
                            if mask & (1 << (start + i)) == 0 {
                                expected =
                                    FloatVerdict::OutsideFloat(kind, bits);
                                break;
                            }
                        }
                        let result = float_from_float(source, target);
                        assert_eq!(
                            result, expected,
                            "{run:?} against {mask:b}"
                        );
                    }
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
            (f64::NEG_INFINITY.to_bits(), true, left.to_bits(), true),
            (right.to_bits(), true, f64::INFINITY.to_bits(), true),
        ];
        let target = FloatSet::new(F64, &intervals, true, true, true);
        assert_eq!(float_from_float(source, target), FloatVerdict::Proven);
        intervals[1].1 = false;
        let target = FloatSet::new(F64, &intervals, true, true, true);
        assert_eq!(
            float_from_float(source, target),
            FloatVerdict::OutsideFloat(F32, second.to_bits() as u64),
        );
    }

    #[test]
    fn zero_flags_are_independent_of_numeric_intervals() {
        let run = [((-1.0_f64).to_bits(), true, 1.0_f64.to_bits(), true)];
        let no_zeros = FloatSet::new(F64, &run, false, false, false);
        let split = [
            ((-1.0_f64).to_bits(), true, 0, false),
            (0, false, 1.0_f64.to_bits(), true),
        ];
        let both = FloatSet::new(F64, &split, false, true, true);
        assert_eq!(float_from_float(no_zeros, both), FloatVerdict::Proven);
        assert_eq!(
            float_from_float(both, no_zeros),
            FloatVerdict::OutsideFloat(F64, (-0.0_f64).to_bits()),
        );
        let negative = FloatSet::new(F64, &run, false, true, false);
        assert_eq!(
            float_from_float(both, negative),
            FloatVerdict::OutsideFloat(F64, 0),
        );
    }

    #[test]
    fn widening_preserves_nan_membership() {
        let nan = FloatSet::new(F32, &[], true, false, false);
        let not_nan = FloatSet::new(F64, &[], false, true, true);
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
                FloatDomain::new(F64).with_no_form("custom validation");
        }
        const SOURCE: crate::implied::SourceDomain<Opaque> =
            <Opaque as Source<_>>::DOMAIN;
        const _: () = SOURCE.prove(FloatSet::full(F64)).require("identity: ");
        assert_eq!(SOURCE.prove(FloatSet::full(F32)), FloatVerdict::Narrowing);
        let empty = FloatSet::new(F64, &[], false, false, false);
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
    use crate::implied::{
        FloatSet,
        FloatVerdict,
        Source,
        float_from_int,
    };
    use crate::within::{
        Form,
        Piece,
        Value,
    };
    use crate::{
        FloatKind,
        IntDomain,
        IntKin,
    };

    fn value(value: i128) -> Value {
        return Value {
            negative: value < 0,
            magnitude: value.unsigned_abs(),
        };
    }

    fn piece(
        first: i128,
        last: i128,
        step: i128,
    ) -> Piece {
        return Piece {
            residue: first.rem_euclid(step) as u128,
            lo: value(first),
            hi: value(last),
        };
    }

    fn unsigned_piece(
        lo: u128,
        hi: u128,
    ) -> Piece {
        return Piece {
            residue: 0,
            lo: Value::non_negative(lo),
            hi: Value::non_negative(hi),
        };
    }

    fn form(
        modulus: u128,
        pieces: &[Piece],
    ) -> Form<'_> {
        return Form { modulus, pieces };
    }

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
                        let input = [piece(lo, hi, step)];
                        let mut expected = FloatVerdict::Proven;
                        for value in (lo..=hi).step_by(step as usize) {
                            let back = match kind {
                                F32 => value as f32 as i128,
                                F64 => value as f64 as i128,
                            };
                            if back != value {
                                expected =
                                    FloatVerdict::Inexact(self::value(value));
                                break;
                            }
                        }
                        let result =
                            float_from_int(form(step as u128, &input), target);
                        assert_eq!(result, expected, "{step}, {input:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn f32_exactness_at_stride_boundaries() {
        exactness(F32, f32::MANTISSA_DIGITS);
    }

    #[test]
    fn f64_exactness_at_stride_boundaries() {
        exactness(F64, f64::MANTISSA_DIGITS);
    }

    #[test]
    fn first_inexact_precedes_target_rejection_in_value_order() {
        let target = FloatSet::new(F32, &[], false, false, false);
        let pieces = [
            piece(0, 1 << 28, 2),
            piece(-(1 << 24) - 1, -1, 2),
        ];
        let verdict = float_from_int(form(2, &pieces), target);
        assert_eq!(verdict, FloatVerdict::Inexact(value(-(1 << 24) - 1)));
        assert_eq!(
            verdict.message("within: ").as_str(),
            "within: value not exactly representable: -16777217",
        );
    }

    #[test]
    fn u128_at_the_f32_ceiling() {
        let target = FloatSet::full(F32);
        let stride = 1u128 << 104;
        let last = u128::MAX - (stride - 1);
        let exact = [unsigned_piece(0, last)];
        assert_eq!(
            float_from_int(form(stride, &exact), target),
            FloatVerdict::Proven
        );
        let too_wide = [unsigned_piece(last, u128::MAX)];
        assert_eq!(
            float_from_int(form(1, &too_wide), target),
            FloatVerdict::Inexact(Value::non_negative(last + 1)),
        );
    }

    #[test]
    fn first_inexact_after_the_signed_minimum() {
        let source = IntDomain::<()>::new(true, 128).form().unwrap();
        let target = FloatSet::full(F64);
        assert_eq!(
            float_from_int(source.view(), target),
            FloatVerdict::Inexact(value(i128::MIN + 1)),
        );
    }

    #[test]
    fn progressions_skip_only_covered_members() {
        let intervals = [
            (
                f64::NEG_INFINITY.to_bits(),
                true,
                (-3.5_f64).to_bits(),
                true,
            ),
            ((-3.0_f64).to_bits(), false, 4.0_f64.to_bits(), false),
            (4.5_f64.to_bits(), true, 17.0_f64.to_bits(), true),
        ];
        let target = FloatSet::new(F64, &intervals, false, true, false);
        for step in 1..=19 {
            for lo in -32..=16 {
                for count in 0..=9 {
                    let hi = lo + step * count;
                    let input = [piece(lo, hi, step)];
                    let mut expected = FloatVerdict::Proven;
                    for value in (lo..=hi).step_by(step as usize) {
                        if matches!(value, -3 | 0 | 4 | 18..) {
                            expected =
                                FloatVerdict::OutsideInt(self::value(value));
                            break;
                        }
                    }
                    let result =
                        float_from_int(form(step as u128, &input), target);
                    assert_eq!(result, expected, "{step}, {input:?}");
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
                .with_no_form("custom validation")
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
                &[
                    (
                        (-127.0_f32).to_bits() as u64,
                        true,
                        (-127.0_f32).to_bits() as u64,
                        true,
                    ),
                ],
                false,
                false,
                false,
            ));
        assert_eq!(RESULT, FloatVerdict::OutsideInt(value(3)));
    }
}

#[cfg(test)]
mod trust {
    use crate::FloatKind::{
        F32,
        F64,
    };
    use crate::implied::{
        FloatVerdict,
        Source,
    };
    use crate::{
        Form,
        IntDomain,
        IntKin,
        Piece,
        Value,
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
                .with_form(Form::new(
                    1,
                    &[
                        Piece {
                            residue: 0,
                            lo: Value::non_negative(0),
                            hi: Value::non_negative(65535),
                        },
                    ],
                ));
        }
        const RESULT: FloatVerdict = {
            let source = <Wide as Source<_>>::DOMAIN;
            source.check_raw(Wide::raw);
            source.prove_exact(F64).require("u32 into f64: ");
            source.prove_exact(F32)
        };
        assert_eq!(
            RESULT,
            FloatVerdict::Inexact(Value::non_negative(16777217))
        );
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
