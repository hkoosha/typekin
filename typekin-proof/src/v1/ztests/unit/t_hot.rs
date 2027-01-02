//! The calculation of `Rescale` friends, with numbers too large for the tests
//! that try every 8-bit value.

/// Numbers where the calculation changes its type.
#[cfg(test)]
mod limits {
    /// Numbers around the largest of every type, and a few small ones.
    pub(super) fn around_type_limits() -> impl Iterator<Item = u128> + Clone {
        let limits = [
            8,
            16,
            32,
            64,
            127,
        ];
        return limits
            .into_iter()
            .flat_map(|bits| (1u128 << bits) - 3..=(1 << bits) + 2)
            .chain(1..=5)
            .chain([
                u128::MAX - 1,
                u128::MAX,
            ]);
    }
}

#[cfg(test)]
mod scale {
    use super::limits::around_type_limits;
    use crate::v1::internal::hot::{
        Round,
        Scale,
        holds,
        rescale,
    };

    /// Also for scales that start below zero, and for the full `u128`.
    #[test]
    fn scale_holds_its_numbers_only() {
        for span in around_type_limits() {
            for least in [
                0,
                7,
                (-7i128) as u128,
                i128::MIN as u128,
                u128::MAX - span,
            ] {
                let scale = Scale { least, span };
                for offset in around_type_limits().chain([
                    0,
                    span,
                    span.wrapping_add(1),
                ]) {
                    let value = least.wrapping_add(offset);

                    assert_eq!(
                        holds(scale, value),
                        offset <= span,
                        "{scale:?} {value}"
                    );
                }
            }
        }
    }

    /// The type of the offset changes with the span of the source.
    #[test]
    fn ends_stay_ends_around_type_limits() {
        for source_span in around_type_limits() {
            for target_span in around_type_limits() {
                for least in [
                    0,
                    7,
                    (-7i128) as u128,
                    i128::MIN as u128,
                ] {
                    let source = Scale {
                        least,
                        span: source_span,
                    };
                    let target = Scale {
                        least: least.wrapping_neg(),
                        span: target_span,
                    };
                    let onto = |offset: u128| {
                        let value = least.wrapping_add(offset);
                        let round = Round::HalfAway;
                        return rescale(value, source, target, true, round)
                            .wrapping_sub(target.least);
                    };

                    assert_eq!(onto(0), 0, "{source:?} {target:?}");
                    assert_eq!(
                        onto(source_span),
                        target_span,
                        "{source:?} {target:?}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod division {
    use super::limits::around_type_limits;
    use crate::v1::internal::hot::{
        Round,
        Scale,
        rescale,
    };

    /// `left * right`, calculated differently than in `rescale`, to have something
    /// to compare with: digit by digit, as on paper. The four `u64` start with
    /// the lowest.
    fn product(
        left: u128,
        right: u128,
    ) -> [u64; 4] {
        let left = [
            left as u64,
            (left >> 64) as u64,
        ];
        let right = [
            right as u64,
            (right >> 64) as u64,
        ];
        let mut limbs = [0u64; 4];
        for (i, l) in left.into_iter().enumerate() {
            let mut carry = 0u128;
            for (j, r) in right.into_iter().enumerate() {
                let sum = u128::from(l) * u128::from(r)
                    + u128::from(limbs[i + j])
                    + carry;
                limbs[i + j] = sum as u64;
                carry = sum >> 64;
            }
            limbs[i + 2] = carry as u64;
        }
        return limbs;
    }

    /// `quotient * divisor + remainder`, in the same form.
    fn recombined(
        quotient: u128,
        divisor: u128,
        remainder: u128,
    ) -> [u64; 4] {
        let mut limbs = product(quotient, divisor);
        let mut carry = remainder;
        for limb in &mut limbs {
            let sum = u128::from(*limb) + (carry & u128::from(u64::MAX));
            *limb = sum as u64;
            carry = (carry >> 64) + (sum >> 64);
        }
        return limbs;
    }

    /// `left * right / divisor`, plus `least`, as `rescale` calculates it.
    fn rescaled(
        (left, right, divisor): (u128, u128, u128),
        least: u128,
        signed: bool,
        round: Round,
    ) -> u128 {
        let source = Scale {
            least: 0,
            span: divisor,
        };
        let target = Scale { least, span: right };
        return rescale(left, source, target, signed, round);
    }

    /// `left * right / divisor` is exact in every rounding mode, also where the
    /// result changes its sign.
    fn assert_exact(
        left: u128,
        right: u128,
        divisor: u128,
    ) {
        let it = (left, right, divisor);
        let quotient = rescaled(it, 0, false, Round::Floor);
        // The remainder is smaller than `divisor`, so 128 bits are enough.
        let remainder = left
            .wrapping_mul(right)
            .wrapping_sub(quotient.wrapping_mul(divisor));

        assert!(remainder < divisor, "{it:?}");
        assert_eq!(
            recombined(quotient, divisor, remainder),
            product(left, right),
            "{it:?}"
        );

        let ceil = quotient + u128::from(remainder != 0);
        let rest = divisor - remainder;
        let nearest = quotient + u128::from(remainder >= rest);

        assert_eq!(rescaled(it, 0, false, Round::Ceil), ceil, "{it:?}");
        assert_eq!(rescaled(it, 0, false, Round::HalfAway), nearest, "{it:?}");

        // The number below the result is 0, -1, or as small as possible.
        for below in [
            0,
            -1,
            i128::MIN + quotient.min(i128::MAX as u128) as i128,
        ] {
            let least = (below as u128).wrapping_sub(quotient);
            let last = least.wrapping_add(right);
            let is_signed_scale = (least as i128) <= below
                && below <= last as i128
                && right <= (i128::MAX as u128).wrapping_sub(least);
            if !is_signed_scale {
                continue;
            }
            let up = match below < 0 {
                true => remainder > rest,
                false => remainder >= rest,
            };
            let onto = |round| rescaled(it, least, true, round) as i128;

            assert_eq!(onto(Round::Floor), below, "{it:?}");
            assert_eq!(
                onto(Round::Ceil),
                below + i128::from(remainder != 0),
                "{it:?}"
            );
            assert_eq!(
                onto(Round::HalfAway),
                below + i128::from(up),
                "{it:?} {below}"
            );
        }
    }

    /// The type of the calculation changes with the size of the product.
    #[test]
    fn is_exact_around_type_limits() {
        for divisor in around_type_limits() {
            // Around the largest `right` that is still calculated in `u32` or
            // `u64`.
            let fits = [
                u32::MAX.into(),
                u64::MAX.into(),
            ]
            .into_iter()
            .flat_map(|it: u128| {
                let right = it / divisor;
                return right.saturating_sub(2)..=right + 1;
            });
            for right in around_type_limits().chain(fits).chain([0]) {
                for left in [
                    0,
                    1,
                    divisor / 2,
                    divisor - 1,
                    divisor,
                ] {
                    assert_exact(left, right, divisor);
                }
            }
        }
    }

    /// Small enough to try all, so every half is there.
    #[test]
    fn is_exact_for_small_numbers() {
        for divisor in 1..=24 {
            for right in 0..=24 {
                for left in 0..=divisor {
                    assert_exact(left, right, divisor);
                }
            }
        }
    }

    #[test]
    fn is_exact_for_large_numbers() {
        let mut state = 0x9e37_79b9_7f4a_7c15_u128;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            return state;
        };
        for _ in 0..10_000 {
            // Divisors of every length.
            let divisor = (next() >> (next() % 128)) | 1;
            let left = next() % divisor;
            let right = next();

            assert_exact(left, right, divisor);
        }
    }

    #[test]
    fn is_exact_at_the_extremes() {
        let max = u128::MAX;

        assert_exact(max, max, max);
        assert_exact(max - 1, max, max);
        assert_exact(0, max, max);
        assert_exact(1, max, max);
    }

    /// Every power of two, alone and with some or all of the lower bits set.
    /// With many lower bits set, the first guess of `digit` is off by the most.
    #[test]
    fn is_exact_at_digit_boundaries() {
        let divisors = (0..128).flat_map(|shift| {
            let power = 1u128 << shift;
            return [
                power,
                power | (power - 1),
                power | 1,
                power | u128::from(u64::MAX),
            ];
        });
        let rights = [
            u128::MAX,
            u128::MAX - 1,
            1 << 64,
            (1 << 64) + 1,
            u128::from(u64::MAX) << 64,
        ];
        for divisor in divisors {
            for right in rights {
                for left in [
                    divisor,
                    divisor - 1,
                    divisor / 2,
                    1,
                ] {
                    assert_exact(left, right, divisor);
                }
            }
        }
    }
}
