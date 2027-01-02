//! The only functions here that run in your finished program, so the only ones
//! that have to be fast. Everything else runs while compiling, unless you call
//! something on a `DOMAIN` yourself. `test_hot_slow` checks this.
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
//! scale, by its upper half once its highest bit is set, or by 2, and none of
//! these is ever 0.

/// Whether two texts are equal. Constants can't compare them with `==` yet.
///
/// ref: xscript/benchmarks/hot_same/README.md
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

/// `left * right / divisor` and the remainder, exact even if the product needs
/// 256 bits.
///
/// Requires `left <= divisor` and `divisor > 0`.
///
/// Always inlined: `right` and `divisor` are usually constants, and LLVM then
/// replaces the divisions by faster multiplications.
///
/// ref: xscript/benchmarks/hot_map/README.md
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

/// The integers from `least` to `least + span`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Scale {
    /// The smallest number, as `value as u128`.
    pub least: u128,
    /// The distance to the largest number.
    pub span: u128,
}

/// Whether `value` is on `scale`: the same as `value - least <= span`.
///
/// Comparisons with constants, because LLVM turns those into comparisons in the
/// type that `value` had before the cast. It keeps the subtraction in `u128`.
#[inline(always)]
#[must_use]
pub const fn holds(
    scale: Scale,
    value: u128,
) -> bool {
    let least = scale.least;
    let greatest = least.wrapping_add(scale.span);
    if least <= greatest {
        return least <= value && value <= greatest;
    }
    // From a negative number to a positive one: as `u128`, the negative ones are
    // the largest.
    return least <= value || value <= greatest;
}

/// How far `value` is from the start of `scale`, calculated in the smallest type
/// that holds the span.
///
/// Requires that `value` is on the scale.
///
/// ref: xscript/benchmarks/hot_map_exact/README.md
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

/// `left * right / divisor`, rounded.
///
/// Adds a part of the divisor before it divides: a half, to round to the nearest
/// number. So it needs no remainder and no comparison with it. It calculates in
/// the smallest of `u32`, `u64` and `u128` that holds the sum.
///
/// The first `negative` results are below zero, so there a half is rounded down.
///
/// Requires `left <= divisor` and `divisor > 0`, and that `right` and `divisor`
/// fit a `u64`.
///
/// ref: xscript/benchmarks/hot_map_exact/README.md
#[inline(always)]
#[must_use]
const fn muldiv(
    left: u128,
    right: u128,
    divisor: u128,
    negative: u128,
    round: Round,
) -> u128 {
    // Everything up to the first product is constant. Below `zero`, 1 less is
    // added. Only an even divisor has a half that this rounds down.
    let (added, zero) = match round {
        Round::Floor => (0, 0),
        Round::Ceil => (divisor.wrapping_sub(1), 0),
        Round::HalfAway if divisor % 2 == 0 => {
            let negative = if negative < right { negative } else { right };
            (divisor / 2, negative.wrapping_mul(divisor))
        }
        Round::HalfAway => (divisor / 2, 0),
    };
    // `left <= divisor`, so no sum is larger.
    let greatest = divisor.wrapping_mul(right).wrapping_add(divisor);
    if greatest <= u32::MAX as u128 {
        let product = (left as u32).wrapping_mul(right as u32);
        let less = (product < zero as u32) as u32;
        let sum = product.wrapping_add((added as u32).wrapping_sub(less));
        return (sum / divisor as u32) as u128;
    }
    if greatest <= u64::MAX as u128 {
        let product = (left as u64).wrapping_mul(right as u64);
        let less = (product < zero as u64) as u64;
        let sum = product.wrapping_add((added as u64).wrapping_sub(less));
        return (sum / divisor as u64) as u128;
    }
    let product = left.wrapping_mul(right);
    let less = (product < zero) as u128;
    return product.wrapping_add(added.wrapping_sub(less)) / divisor;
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
/// ref: xscript/benchmarks/hot_map/README.md
/// ref: xscript/benchmarks/hot_map_exact/README.md
#[inline(always)]
#[must_use]
pub const fn rescale(
    value: u128,
    source: Scale,
    target: Scale,
    signed: bool,
    round: Round,
) -> u128 {
    let left = offset(value, source);
    let (right, divisor) = (target.span, source.span);
    // How many numbers of the target type are negative, from its start on.
    let negative = match signed && (target.least as i128) < 0 {
        true => target.least.wrapping_neg(),
        false => 0,
    };
    if right <= u64::MAX as u128 && divisor <= u64::MAX as u128 {
        let steps = muldiv(left, right, divisor, negative, round);
        return target.least.wrapping_add(steps);
    }
    let (quotient, remainder) = muldiv_wide(left, right, divisor);
    let rest = divisor.wrapping_sub(remainder);
    let up = match round {
        Round::Floor => false,
        Round::Ceil => remainder != 0,
        Round::HalfAway => {
            // Exactly in the middle: round up, unless the number below is
            // negative.
            (remainder > rest) | ((remainder == rest) & (quotient >= negative))
        }
    };
    let steps = quotient.wrapping_add(up as u128);
    return target.least.wrapping_add(steps);
}
