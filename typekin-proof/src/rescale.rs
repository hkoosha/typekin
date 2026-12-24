//! The arithmetic of `Rescale` friends: the hull of a source's published
//! form, and the linear map of a source value onto the target's hull.
//!
//! Values are two's-complement bits in a `u128` (`value as u128` for every
//! primitive integer), so one implementation covers every integer type up
//! to `u128` and `i128`: the distance between two values of one type is
//! their bits' `wrapping_sub`, exact below `2^128`. Nothing here can panic
//! at run time: the map's arithmetic wraps or stays in range, and it divides
//! only by its divisor, the source hull's span, a constant the proof shows
//! nonzero, and by that divisor's high half once its top bit is set.

use crate::message::fail_with_reason;
use crate::within::{
    Verdict,
    WITHIN_BUDGET,
    covered,
};
use crate::{
    IntDomain,
    IntPiece,
    IntValue,
};

// -----------------------------------------------------------------------------
// Hull

/// What a published form gives a `Rescale` target to scale from.
pub enum Hull {
    /// Every value from the least member to the greatest is a member: the
    /// least member's bits and the span to the greatest.
    Interval(u128, u128),
    /// The source publishes no form, and its reason instead.
    Opaque,
    /// A value between the least and the greatest member is missing.
    Holes,
    /// Fewer than two members: there is no scale.
    Point,
    /// Looking for a missing value would take too many steps.
    Unknown,
}

/// The two's-complement bits of a sign-magnitude value.
#[must_use]
const fn bits(value: IntValue) -> u128 {
    if value.negative {
        return 0u128.wrapping_sub(value.magnitude);
    }
    return value.magnitude;
}

/// The hull of a form, its pieces sorted by `lo`: whether they cover every
/// value from the least member to the greatest. Counting members would not
/// do, since pieces may overlap.
#[must_use]
pub const fn hull(form: Option<&[IntPiece]>) -> Hull {
    let Some(pieces) = form
    else {
        return Hull::Opaque;
    };
    let Some(first) = pieces.first()
    else {
        return Hull::Point;
    };
    let least = first.lo;
    let mut greatest = first.hi;
    let mut index = 1;
    while index < pieces.len() {
        if greatest.is_below(pieces[index].hi) {
            greatest = pieces[index].hi;
        }
        index += 1;
    }
    if !least.is_below(greatest) {
        return Hull::Point;
    }
    let range = [
        IntPiece {
            lo: least,
            hi: greatest,
            step: 1,
        },
    ];
    // The largest form typekin publishes, 256 pieces of step 256, takes just
    // over one budget.
    return match covered(&range, pieces, 2 * WITHIN_BUDGET) {
        Verdict::Proven => {
            let span = bits(greatest).wrapping_sub(bits(least));
            Hull::Interval(bits(least), span)
        }
        Verdict::Range(_) | Verdict::Domain(_) => Hull::Holes,
        Verdict::Budget(_) => Hull::Unknown,
    };
}

/// A typekin type's source hull, with the friend's explanation if it cannot
/// be rescaled. Only the published form, never the accepted extremes, counts.
#[must_use]
pub const fn source_hull<T>(
    source: &IntDomain<T>,
    cannot: &str,
    holes: &str,
    point: &str,
) -> (u128, u128) {
    let form = match source.form() {
        Some(it) => Some(it.pieces()),
        None => None,
    };
    return match hull(form) {
        Hull::Interval(lo, span) => (lo, span),
        Hull::Opaque => fail_with_reason(cannot, source.no_form()),
        Hull::Holes => fail_with_reason(cannot, holes),
        Hull::Point => fail_with_reason(cannot, point),
        Hull::Unknown => fail_with_reason(
            cannot,
            "its form takes too many steps to check for holes",
        ),
    };
}

// -----------------------------------------------------------------------------
// Map

/// How a rescaled value between two integers rounds.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Round {
    /// To the nearer integer, a tie away from zero.
    #[default]
    HalfAway,
    /// Down, toward negative infinity.
    Floor,
    /// Up, toward positive infinity.
    Ceil,
}

/// `left * right` as 256 bits: `(high, low)`.
#[inline(always)]
#[must_use]
const fn wide(
    left: u128,
    right: u128,
) -> (u128, u128) {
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
    return (high, (middle << 64) | (low & half));
}

/// One digit of `divide`: `(top * 2^64 + next) /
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

/// `(high * 2^128 + low) / divisor` and its remainder, exact, for
/// `high < divisor`: the quotient fits a `u128`. Long division in two
/// 64-bit digits, the operands shifted so that the divisor's top bit is set.
#[inline(always)]
#[must_use]
const fn divide(
    high: u128,
    low: u128,
    divisor: u128,
) -> (u128, u128) {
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
/// `right`. Both operands below `2^64` multiply in a `u128`; otherwise the
/// 256-bit product is divided in 64-bit digits. It is always inlined, into
/// the target's callers, which pass `divisor` and `right` as
/// constants, so only one branch remains.
#[inline(always)]
#[must_use]
pub const fn muldiv(
    left: u128,
    right: u128,
    divisor: u128,
) -> (u128, u128) {
    if divisor <= u64::MAX as u128 && right <= u64::MAX as u128 {
        let product = left.wrapping_mul(right);
        return (product / divisor, product % divisor);
    }
    // `left <= divisor` puts `high` below `divisor`.
    let (high, low) = wide(left, right);
    return divide(high, low, divisor);
}

/// `value`, a member of the source hull `(least bits, span)`, mapped
/// linearly onto the target hull, rounded as `round` says: the target
/// value's bits. `signed`: the target type is signed, so a tie below zero
/// rounds down, away from zero.
#[inline(always)]
#[must_use]
pub const fn map(
    value: u128,
    source: (u128, u128),
    target: (u128, u128),
    signed: bool,
    round: Round,
) -> u128 {
    let offset = value.wrapping_sub(source.0);
    let (quotient, remainder) = muldiv(offset, target.1, source.1);
    let rest = source.1.wrapping_sub(remainder);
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
                let below = target.0.wrapping_add(quotient);
                !signed || (below as i128) >= 0
            }
        }
    };
    let steps = match up {
        true => quotient.wrapping_add(1),
        false => quotient,
    };
    return target.0.wrapping_add(steps);
}
