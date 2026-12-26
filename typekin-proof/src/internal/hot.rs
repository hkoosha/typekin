//! The functions that generated code can run in a finished program, so the only
//! ones here whose speed matters. All others run while compiling, apart from
//! what a caller asks of a `DOMAIN`. `test_hot` checks both.
//!
//! Numbers are two's-complement bits in a `u128` (`value as u128` for every
//! primitive integer), so one implementation covers every integer type up to
//! `u128` and `i128`: the distance between two values of one type is their bits'
//! `wrapping_sub`, exact below `2^128`. Nothing here can panic: the map's
//! arithmetic wraps or stays in range, and it divides only by its divisor, the
//! source hull's span, a constant the proof shows nonzero, and by that divisor's
//! high half once its top bit is set.

/// `lhs == rhs`, which stable Rust does not allow in constants.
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

/// How a rescaled value between two integers rounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Round {
    /// To the nearer integer, a tie away from zero.
    HalfAway = 0,

    /// Down, toward negative infinity.
    Floor = 1,

    /// Up, toward positive infinity.
    Ceil = 2,
}

/// One digit of the division in `muldiv_wide`: `(top * 2^64 + next) /
/// divisor` and its remainder, for `top < divisor`, `next < 2^64`,
/// and the divisor's top bit set. The estimate from the divisor's high half
/// is at most two above the digit, and the test against its low half takes
/// it down to the digit (Knuth's algorithm D, two-digit divisor).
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
    // The remainder is below `divisor`: its low 128 bits are exact.
    let remainder =
        ((top << 64) | next).wrapping_sub(digit.wrapping_mul(divisor));
    return (digit, remainder);
}

/// `muldiv` for operands of any size: divides the 256-bit product in 64-bit
/// digits.
///
/// Always inlined: with constants, LLVM turns the divisions into
/// multiplications.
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
    // The product as `high * 2^128 + low`, from the operands' 64-bit halves.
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

    // Long division in two 64-bit digits, the operands shifted so that the
    // divisor's top bit is set. `left <= divisor` puts `high` below `divisor`,
    // so the quotient fits a `u128`.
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

/// `left * right / divisor` and its remainder, exact, for
/// `left <= divisor` and `divisor > 0`: the quotient is at most
/// `right`.
///
/// Always inlined: the callers pass `right` and `divisor` as constants, so
/// only one branch remains.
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

/// Every integer from `least` to `least + span`, as `map` counts along them.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scale {
    /// The least value, as two's-complement bits.
    pub least: u128,
    /// The distance from there to the greatest.
    pub span: u128,
}

/// `value`, which lies on the scale `source`, mapped linearly onto the scale
/// `target`, rounded as `round` says: the target value's bits. `signed`: the target type is signed, so a tie below zero
/// rounds down, away from zero.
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
                // Halfway between the target value below and the one
                // above: up where the one below is not negative.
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

    // The map's arithmetic, typekin's own code, on operands no 8-bit sweep
    // reaches.

    /// `left * right` as four 64-bit limbs, low first, by schoolbook
    /// multiplication: a reference independent of the map's own.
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

    /// `quotient * divisor + remainder` as four limbs.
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
            // Divisors of every width; a wide product either way.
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

    /// Divisors at the 64-bit digit boundaries, and with all-ones low
    /// halves, where the estimate of a quotient digit from the divisor's
    /// high half overshoots most.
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
