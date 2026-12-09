// The arithmetic of `Rescale` friends (`integral::rescale`): the hull of a
// source's published form, and the linear map of a source value onto the
// target's hull.
//
// Typekin compiles this file as a module, deciding at expansion whether a
// form is one interval, and emits its text, every item private, into the
// generated scope of every target with a `Rescale` friend, where rustc's
// const evaluator reads the forms wrapper sources publish and the map runs
// on every call; `typekin-rt` holds it as `rt::rescale`, which `rt` targets
// import (`rt::engines`). One implementation serves all, which shapes the
// file: `//` comments only (those above items become the runtime's docs),
// `::core` paths, no `use`, no edition-specific syntax, `__typekin`-prefixed
// items (the generated scope is the caller's module when
// unhidden, `HideIn::Off`), `pub(crate)` for typekin's own use of the module (the
// emitted copy drops it), and stable `const fn` throughout.
//
// Values are two's-complement bits in a `u128` (`value as u128` for every
// primitive integer), so one implementation covers every integer type up
// to `u128` and `i128`: the distance between two values of one type is
// their bits' `wrapping_sub`, exact below `2^128`. Nothing here can panic
// at run time: the map uses wrapping operations only, and its divisor, the
// source hull's span, is a constant the proof shows nonzero.

// What a published form gives a `Rescale` target to scale from.
pub(crate) enum __TypekinRescaleHull {
    // Every value from the least member to the greatest is a member: the
    // least member's bits and the span to the greatest.
    Interval(u128, u128),
    // The source publishes no form, and its reason instead.
    Opaque,
    // A value between the least and the greatest member is missing.
    Holes,
    // Fewer than two members: there is no scale.
    Point,
}

// How a rescaled value between two integers rounds.
pub(crate) enum __TypekinRescaleRound {
    // To the nearer integer, a tie away from zero.
    HalfAway,
    // Down, toward negative infinity.
    Floor,
    // Up, toward positive infinity.
    Ceil,
}

// The two's-complement bits of a sign-magnitude value.
pub(crate) const fn __typekin_rescale_bits(value: (bool, u128)) -> u128 {
    if value.0 {
        return 0u128.wrapping_sub(value.1);
    }
    return value.1;
}

// `left < right` for sign-magnitude values; zero is never negative.
const fn __typekin_rescale_less(
    left: (bool, u128),
    right: (bool, u128),
) -> bool {
    return match (left.0, right.0) {
        (true, false) => true,
        (false, true) => false,
        (false, false) => left.1 < right.1,
        (true, true) => left.1 > right.1,
    };
}

// A piece of a published form: `(residue, lo_negative, lo, hi_negative,
// hi)`.
pub(crate) type __TypekinRescalePiece = (u128, bool, u128, bool, u128);

// The hull of a form (`(modulus, pieces)`, its pieces disjoint and ending
// in members) when its members are one interval: the pieces then hold
// exactly `span + 1` members.
pub(crate) const fn __typekin_rescale_hull(
    form: ::core::option::Option<(u128, &[__TypekinRescalePiece])>
) -> __TypekinRescaleHull {
    let (modulus, pieces) = match form {
        ::core::option::Option::Some(it) => it,
        ::core::option::Option::None => {
            return __TypekinRescaleHull::Opaque;
        }
    };
    if pieces.is_empty() {
        return __TypekinRescaleHull::Point;
    }
    let mut least = (pieces[0].1, pieces[0].2);
    let mut greatest = (pieces[0].3, pieces[0].4);
    // The members counted so far, less one.
    let mut steps = 0u128;
    let mut index = 0;
    while index < pieces.len() {
        let lo = (pieces[index].1, pieces[index].2);
        let hi = (pieces[index].3, pieces[index].4);
        if __typekin_rescale_less(lo, least) {
            least = lo;
        }
        if __typekin_rescale_less(greatest, hi) {
            greatest = hi;
        }
        let gap =
            __typekin_rescale_bits(hi).wrapping_sub(__typekin_rescale_bits(lo));
        let piece = match index {
            0 => gap / modulus,
            _ => gap / modulus + 1,
        };
        steps = match steps.checked_add(piece) {
            ::core::option::Option::Some(it) => it,
            ::core::option::Option::None => return __TypekinRescaleHull::Holes,
        };
        index += 1;
    }
    let least = __typekin_rescale_bits(least);
    let span = __typekin_rescale_bits(greatest).wrapping_sub(least);
    if span == 0 {
        return __TypekinRescaleHull::Point;
    }
    if steps != span {
        return __TypekinRescaleHull::Holes;
    }
    return __TypekinRescaleHull::Interval(least, span);
}

// `left * right` as 256 bits: `(high, low)`.
const fn __typekin_rescale_wide(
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

// `left * right / divisor` and its remainder, exact, for `left <= divisor`
// and `divisor > 0`: the quotient is at most `right`. Both operands below
// `2^64` multiply in a `u128`; otherwise the 256-bit product is divided bit
// by bit. A caller passes `divisor` and `right` as constants, so only one
// branch remains.
pub(crate) const fn __typekin_rescale_muldiv(
    left: u128,
    right: u128,
    divisor: u128,
) -> (u128, u128) {
    if divisor <= u64::MAX as u128 && right <= u64::MAX as u128 {
        let product = left.wrapping_mul(right);
        return (product / divisor, product % divisor);
    }
    // `left <= divisor` puts `high` below `divisor`: the remainder stays
    // below it, so each step's subtraction is exact.
    let (high, low) = __typekin_rescale_wide(left, right);
    let mut remainder = high;
    let mut quotient = 0u128;
    let mut bit = 128;
    while bit > 0 {
        bit -= 1;
        let carry = remainder >> 127;
        remainder = (remainder << 1) | ((low >> bit) & 1);
        quotient <<= 1;
        if carry != 0 || remainder >= divisor {
            remainder = remainder.wrapping_sub(divisor);
            quotient |= 1;
        }
    }
    return (quotient, remainder);
}

// `value`, a member of the source hull `(least bits, span)`, mapped
// linearly onto the target hull, rounded as `round` says: the target
// value's bits. `signed`: the target type is signed, so a tie below zero
// rounds down, away from zero.
#[inline(always)]
pub(crate) const fn __typekin_rescale(
    value: u128,
    source: (u128, u128),
    target: (u128, u128),
    signed: bool,
    round: __TypekinRescaleRound,
) -> u128 {
    let offset = value.wrapping_sub(source.0);
    let (quotient, remainder) =
        __typekin_rescale_muldiv(offset, target.1, source.1);
    let rest = source.1.wrapping_sub(remainder);
    let up = match round {
        __TypekinRescaleRound::Floor => false,
        __TypekinRescaleRound::Ceil => remainder != 0,
        __TypekinRescaleRound::HalfAway => {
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
