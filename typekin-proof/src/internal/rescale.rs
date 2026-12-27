//! Where the scale of a `Rescale` friend starts, and how long it is.
//! [`hot::rescale`](crate::internal::hot::rescale) does the calculation.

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

/// The scale of a type, if it has one.
// FIXME: `pub(crate)` only because `hull` returns it. Make both private
// together.
pub(crate) enum Hull {
    /// Every number from the smallest to the largest is there.
    Interval(Scale),
    /// A number in between is missing.
    Holes,
    /// There is only one number, or none, so there is no scale.
    Point,
    /// It would take too long to check whether a number is missing.
    Unknown,
}

/// The same bits as `value as u128`.
#[must_use]
const fn bits(value: IntValue) -> u128 {
    if value.negative {
        return 0u128.wrapping_sub(value.magnitude);
    }
    return value.magnitude;
}

/// Finds the scale, and checks that no number in between is missing. The
/// numbers can't just be counted, because pieces may overlap. `pieces` must be
/// sorted by `lo`.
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
    // The largest form that typekin publishes needs slightly more than one
    // budget.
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

/// The scale of `source`. If it has none, this stops the build with the
/// matching message. It covers every value the type can hold, not only `min` to
/// `max`.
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
