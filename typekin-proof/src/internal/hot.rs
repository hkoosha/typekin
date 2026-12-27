//! The only functions here that run in your finished program, so the only ones
//! that have to be fast. Everything else runs while compiling, unless you call
//! something on a `DOMAIN` yourself. `test_hot` checks this.
//!
//! Every integer is passed as `value as u128`, so one function works for all
//! types. A negative number then looks very large, but `wrapping_sub` still
//! gives the right distance between two numbers.
//!
//! [`rescale`] still calculates in the smallest types that are large enough. It
//! selects them by the two scales. Those are constants, so only one way is left
//! in your program. LLVM removes the casts from and to `u128`, but it often
//! keeps calculations in `u128`, and then can't convert several numbers at once.
//!
//! The types can't be const generics: the scale of a generic friend, such as
//! `Rescale for Celsius<T>`, depends on `T`, and stable Rust does not allow that
//! in a const generic argument.
//!
//! Nothing here can panic. The only divisions are by the length of the source
//! scale, or by its upper half once its highest bit is set, and neither is ever
//! 0.

/// Whether two texts are equal. Constants can't compare them with `==` yet.
///
/// ref: xscript/hot_same/README.md
// FIXME: drop once `str` can be compared with `==` in constants.
#[must_use]
#[inline(always)]
pub const fn same(
    lhs: &str,
    rhs: &str,
) -> bool {
    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
    if lhs.len() != rhs.len() {
        return false;
    }

    // No early exit, so LLVM can do loop unrolling and/or auto-vectorization.
    let mut difference = 0;
    let mut index = 0;
    while index < rhs.len() {
        difference |= lhs[index] ^ rhs[index];
        index += 1;
    }

    return difference == 0;
}

/// How to round if the result is not a whole number.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Round {
    /// To the nearest integer. A half is rounded away from zero.
    HalfAway = 0,

    /// Down.
    Floor = 1,

    /// Up.
    Ceil = 2,
}

/// One step of the long division in [`muldiv_wide`]: `(top * 2^64 + next) /
/// divisor`, and the rest.
///
/// The upper half of the divisor gives a first guess. It can be too high by up
/// to 2, so it is corrected afterwards (Knuth's algorithm D).
///
/// Requires `top < divisor`, `next < 2^64`, and that the highest bit of
/// `divisor` is set.
#[inline(always)]
#[must_use]
const fn digit(
    top: u128,
    next: u128,
    divisor: u128,
) -> (u128, u128) {
    let base = 1u128 << 64;
    let divisor_high = divisor >> 64;
    let divisor_low = divisor & (base - 1);
    let mut digit = top / divisor_high;
    let mut rest = top.wrapping_sub(digit.wrapping_mul(divisor_high));
    if digit >= base || digit.wrapping_mul(divisor_low) > ((rest << 64) | next)
    {
        digit = digit.wrapping_sub(1);
        rest = rest.wrapping_add(divisor_high);
        if rest < base
            && (digit >= base
                || digit.wrapping_mul(divisor_low) > ((rest << 64) | next))
        {
            digit = digit.wrapping_sub(1);
        }
    }
    // The rest is smaller than `divisor`, so it fits into 128 bits.
    let remainder =
        ((top << 64) | next).wrapping_sub(digit.wrapping_mul(divisor));
    return (digit, remainder);
}

/// The quotient and the remainder for [`muldiv`], for a product that can need 256
/// bits.
///
/// Always inlined: `right` and `divisor` are usually constants, and LLVM then
/// replaces the divisions by faster multiplications.
///
/// ref: xscript/hot_map/README.md
// FIXME: multiply with `u128::carrying_mul` once it is stable in constants.
#[inline(always)]
#[must_use]
const fn muldiv_wide(
    left: u128,
    right: u128,
    divisor: u128,
) -> (u128, u128) {
    // The product is `high * 2^128 + low`, calculated from 64-bit halves.
    let half = u64::MAX as u128;
    let (left_high, left_low) = (left >> 64, left & half);
    let (right_high, right_low) = (right >> 64, right & half);
    let low = left_low.wrapping_mul(right_low);
    let cross = left_low.wrapping_mul(right_high);
    let other = left_high.wrapping_mul(right_low);
    let high = left_high.wrapping_mul(right_high);
    let middle = (low >> 64)
        .wrapping_add(cross & half)
        .wrapping_add(other & half);
    let high = high
        .wrapping_add(cross >> 64)
        .wrapping_add(other >> 64)
        .wrapping_add(middle >> 64);
    let low = (middle << 64) | (low & half);

    // Divide in two steps of 64 bits. First shift both sides, so that the
    // highest bit of the divisor is set. `left <= divisor`, so the result fits
    // a `u128`.
    let shift = divisor.leading_zeros();
    let divisor = divisor << shift;
    let top = match shift {
        0 => high,
        _ => (high << shift) | (low >> (128 - shift)),
    };
    let low = low << shift;
    let (first, top) = digit(top, low >> 64, divisor);
    let (second, rest) = digit(top, low & (u64::MAX as u128), divisor);
    return ((first << 64) | second, rest >> shift);
}

/// The result of [`muldiv`].
#[derive(Clone, Copy)]
struct Division {
    quotient: u128,
    remainder: u128,
    /// Whether the exact result is closer to the next quotient.
    above_middle: bool,
    /// Whether it is exactly in the middle between the two.
    middle: bool,
}

/// `left * right / divisor`, exact even if the product doesn't fit a `u128`.
///
/// Calculates in the smallest of `u32`, `u64` and `u128` that holds the product.
/// The remainder is compared here too, so that this happens in the same type.
///
/// Requires `left <= divisor` and `divisor > 0`.
///
/// Always inlined: `right` and `divisor` are constants, so only one branch is
/// left.
///
/// ref: xscript/hot_map/README.md
/// ref: xscript/hot_map_exact/README.md
#[inline(always)]
#[must_use]
const fn muldiv(
    left: u128,
    right: u128,
    divisor: u128,
) -> Division {
    if divisor > u64::MAX as u128 || right > u64::MAX as u128 {
        let (quotient, remainder) = muldiv_wide(left, right, divisor);
        let rest = divisor.wrapping_sub(remainder);
        return Division {
            quotient,
            remainder,
            above_middle: remainder > rest,
            middle: remainder == rest,
        };
    }
    // `left <= divisor`, so no product is larger.
    let greatest = divisor.wrapping_mul(right);
    if greatest <= u32::MAX as u128 && divisor <= u32::MAX as u128 {
        let divisor = divisor as u32;
        let product = (left as u32).wrapping_mul(right as u32);
        let (quotient, remainder) = (product / divisor, product % divisor);
        let rest = divisor.wrapping_sub(remainder);
        return Division {
            quotient: quotient as u128,
            remainder: remainder as u128,
            above_middle: remainder > rest,
            middle: remainder == rest,
        };
    }
    if greatest <= u64::MAX as u128 {
        let divisor = divisor as u64;
        let product = (left as u64).wrapping_mul(right as u64);
        let (quotient, remainder) = (product / divisor, product % divisor);
        let rest = divisor.wrapping_sub(remainder);
        return Division {
            quotient: quotient as u128,
            remainder: remainder as u128,
            above_middle: remainder > rest,
            middle: remainder == rest,
        };
    }
    let product = left.wrapping_mul(right);
    let (quotient, remainder) = (product / divisor, product % divisor);
    let rest = divisor.wrapping_sub(remainder);
    return Division {
        quotient,
        remainder,
        above_middle: remainder > rest,
        middle: remainder == rest,
    };
}

/// The integers from `least` to `least + span`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scale {
    /// The smallest number, as `value as u128`.
    pub least: u128,
    /// The distance to the largest number.
    pub span: u128,
}

/// How far `value` is from the start of `scale`, calculated in the smallest type
/// that holds the span.
///
/// Requires that `value` is on the scale.
///
/// ref: xscript/hot_map_exact/README.md
#[inline(always)]
#[must_use]
const fn offset(
    value: u128,
    scale: Scale,
) -> u128 {
    let Scale { least, span } = scale;
    if span <= u8::MAX as u128 {
        return (value as u8).wrapping_sub(least as u8) as u128;
    }
    if span <= u16::MAX as u128 {
        return (value as u16).wrapping_sub(least as u16) as u128;
    }
    if span <= u32::MAX as u128 {
        return (value as u32).wrapping_sub(least as u32) as u128;
    }
    if span <= u64::MAX as u128 {
        return (value as u64).wrapping_sub(least as u64) as u128;
    }
    return value.wrapping_sub(least);
}

/// Moves `value` to the same place on another scale. From `1..=100` to
/// `0..=10`, 50 becomes 5.
///
/// Requires that `value` is on the source scale, and that this scale has at
/// least two numbers.
///
/// `signed` says whether the target type is signed. A half is rounded away from
/// zero, so for negative numbers it is rounded down.
///
/// ref: xscript/hot_map/README.md
/// ref: xscript/hot_map_exact/README.md
#[inline(always)]
#[must_use]
pub const fn rescale(
    value: u128,
    source: Scale,
    target: Scale,
    signed: bool,
    round: Round,
) -> u128 {
    let Division {
        quotient,
        remainder,
        above_middle,
        middle,
    } = muldiv(offset(value, source), target.span, source.span);
    let up = match round {
        Round::Floor => false,
        Round::Ceil => remainder != 0,
        Round::HalfAway => {
            // Exactly in the middle: round up, unless the number below is
            // negative.
            let below = target.least.wrapping_add(quotient);
            let middle_up = !signed || (below as i128) >= 0;
            // No `if`, so LLVM can convert several numbers at once.
            above_middle | (middle & middle_up)
        }
    };
    let steps = quotient.wrapping_add(up as u128);
    return target.least.wrapping_add(steps);
}

// An exception: tests belong in `ztests`, but these are here for easier access
// to the code and for benchmarking.
#[cfg(test)]
mod arithmetic {
    use super::{
        Division,
        Round,
        Scale,
        muldiv,
        rescale,
    };

    // Tests the calculation with numbers too large for the tests that try every
    // 8-bit value.

    /// `left * right`, calculated differently than in `muldiv`, to have something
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

    /// `left * right / divisor` has the right quotient and remainder, and the
    /// right place between two quotients.
    fn assert_exact(
        left: u128,
        right: u128,
        divisor: u128,
    ) {
        let Division {
            quotient,
            remainder,
            above_middle,
            middle,
        } = muldiv(left, right, divisor);

        assert!(remainder < divisor, "{left} {right} {divisor}");
        let rest = divisor - remainder;
        assert_eq!(above_middle, remainder > rest, "{left} {right} {divisor}");
        assert_eq!(middle, remainder == rest, "{left} {right} {divisor}");
        assert_eq!(
            recombined(quotient, divisor, remainder),
            product(left, right),
            "{left} {right} {divisor}"
        );
    }

    /// Numbers around the largest of every type, and a few small ones.
    fn around_type_limits() -> impl Iterator<Item = u128> + Clone {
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

    /// The type of the calculation changes with the size of the product.
    #[test]
    fn division_is_exact_around_type_limits() {
        for divisor in around_type_limits() {
            // The largest `right` whose product fits `u32` or `u64`, and the
            // next one.
            let fits = [
                u32::MAX.into(),
                u64::MAX.into(),
            ]
            .into_iter()
            .flat_map(|it: u128| {
                [
                    it / divisor,
                    it / divisor + 1,
                ]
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

    #[test]
    fn wide_division_is_exact() {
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
    fn wide_division_at_the_extremes() {
        let max = u128::MAX;

        assert_exact(max, max, max);
        assert_exact(max - 1, max, max);
        assert_exact(0, max, max);
        assert_exact(1, max, max);
    }

    /// Every power of two, alone and with some or all of the lower bits set.
    /// With many lower bits set, the first guess of `digit` is off by the most.
    #[test]
    fn wide_division_at_digit_boundaries() {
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
