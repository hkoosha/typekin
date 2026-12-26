//! The only functions here that run in your finished program, so the only ones
//! that have to be fast. Everything else runs while compiling, unless you call
//! something on a `DOMAIN` yourself. `test_hot` checks this.
//!
//! Every integer is passed as `value as u128`, so one function works for all
//! types. A negative number then looks very large, but `wrapping_sub` still
//! gives the right distance between two numbers.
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

/// [`muldiv`] for a product that can need 256 bits.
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

/// `left * right / divisor` and the rest, exact even if the product doesn't fit
/// a `u128`.
///
/// Requires `left <= divisor` and `divisor > 0`.
///
/// Always inlined: `right` and `divisor` are constants, so only one branch is
/// left.
///
/// ref: xscript/hot_map/README.md
#[inline(always)]
#[must_use]
const fn muldiv(
    left: u128,
    right: u128,
    divisor: u128,
) -> (u128, u128) {
    if divisor <= u64::MAX as u128 && right <= u64::MAX as u128 {
        let product = left.wrapping_mul(right);
        return (product / divisor, product % divisor);
    }
    return muldiv_wide(left, right, divisor);
}

/// The integers from `least` to `least + span`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scale {
    /// The smallest number, as `value as u128`.
    pub least: u128,
    /// The distance to the largest number.
    pub span: u128,
}

/// Moves `value` to the same place on another scale. From `1..=100` to
/// `0..=10`, 50 becomes 5.
///
/// `signed` says whether the target type is signed. A half is rounded away from
/// zero, so for negative numbers it is rounded down.
///
/// ref: xscript/hot_map/README.md
#[inline(always)]
#[must_use]
pub const fn map(
    value: u128,
    source: Scale,
    target: Scale,
    signed: bool,
    round: Round,
) -> u128 {
    let offset = value.wrapping_sub(source.least);
    let (quotient, remainder) = muldiv(offset, target.span, source.span);
    let rest = source.span.wrapping_sub(remainder);
    let up = match round {
        Round::Floor => false,
        Round::Ceil => remainder != 0,
        Round::HalfAway => {
            if remainder != rest {
                remainder > rest
            }
            else {
                // Exactly in the middle: round up, unless the number below is
                // negative.
                let below = target.least.wrapping_add(quotient);
                !signed || (below as i128) >= 0
            }
        }
    };
    let steps = match up {
        true => quotient.wrapping_add(1),
        false => quotient,
    };
    return target.least.wrapping_add(steps);
}

// An exception: tests belong in `ztests`, but these are here for easier access
// to the code and for benchmarking.
#[cfg(test)]
mod arithmetic {
    use super::muldiv;

    // Tests the calculation with numbers too large for the tests that try every
    // 8-bit value.

    /// `left * right`, calculated differently than in `map`, to have something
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
            let (quotient, remainder) = muldiv(left, right, divisor);

            assert!(remainder < divisor, "{left} {right} {divisor}");
            assert_eq!(
                recombined(quotient, divisor, remainder),
                product(left, right),
                "{left} {right} {divisor}"
            );
        }
    }

    #[test]
    fn wide_division_at_the_extremes() {
        let max = u128::MAX;
        let (quotient, remainder) = muldiv(max, max, max);

        assert_eq!((quotient, remainder), (max, 0));
        assert_eq!(muldiv(max - 1, max, max), (max - 1, 0));
        assert_eq!(muldiv(0, max, max), (0, 0));
        assert_eq!(muldiv(1, max, max), (1, 0));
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
                    let (quotient, remainder) = muldiv(left, right, divisor);

                    assert!(remainder < divisor, "{left} {right} {divisor}");
                    assert_eq!(
                        recombined(quotient, divisor, remainder),
                        product(left, right),
                        "{left} {right} {divisor}"
                    );
                }
            }
        }
    }
}
