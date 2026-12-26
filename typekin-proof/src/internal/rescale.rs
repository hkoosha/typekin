//! What a `Rescale` friend scales from: the hull of a source's published form.
//! The map onto the target's hull is [`map`](crate::internal::hot::map).
//!
//! Values are two's-complement bits in a `u128`, as `map` takes them.

use crate::internal::hot::Scale;
use crate::internal::int_within::{
    Verdict,
    WITHIN_BUDGET,
    covered,
};
use crate::internal::message::fail_with_reason;
use crate::{
    IntDomain,
    IntPiece,
    IntValue,
};

/// What a published form gives a `Rescale` target to scale from.
// FIXME: `pub(crate)` only because `hull` returns it. Make both private
// together.
pub(crate) enum Hull {
    /// Every value from the least member to the greatest is a member.
    Interval(Scale),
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
// FIXME: `pub(crate)` only for the tests in `t_rescale`. Make it private once
// they check it through `source_hull`.
#[must_use]
pub(crate) const fn hull(pieces: &[IntPiece]) -> Hull {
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
            let least = bits(least);
            Hull::Interval(Scale {
                least,
                span: bits(greatest).wrapping_sub(least),
            })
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
) -> Scale {
    let form = match source.form() {
        Ok(form) => form,
        Err(reason) => fail_with_reason(cannot, reason),
    };
    return match hull(form.pieces()) {
        Hull::Interval(scale) => scale,
        Hull::Holes => fail_with_reason(cannot, holes),
        Hull::Point => fail_with_reason(cannot, point),
        Hull::Unknown => fail_with_reason(
            cannot,
            "its form takes too many steps to check for holes",
        ),
    };
}
