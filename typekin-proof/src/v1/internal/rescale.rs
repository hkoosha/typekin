//! Where the scale of a `Rescale` friend starts, and how long it is.
//! [`hot::rescale`](crate::v1::internal::hot::rescale) does the calculation.

use testable::testable;

use crate::v1::internal::hot::Scale;
use crate::v1::internal::int_within::{
    Verdict,
    WITHIN_BUDGET,
    covered,
};
use crate::v1::internal::message::{
    fail_with_reason,
    form_or_fail,
};
use crate::v1::{
    IntDomain,
    IntPiece,
};

/// The scale of a type, if it has one.
#[testable]
enum Hull {
    /// Every number from the smallest to the largest is there.
    Interval(Scale),
    /// A number in between is missing.
    Holes,
    /// There is only one number, or none, so there is no scale.
    Point,
    /// It would take too long to check whether a number is missing.
    Unknown,
}

/// Finds the scale, and checks that no number in between is missing. The
/// numbers can't just be counted, because pieces may overlap. `pieces` must be
/// sorted by `lo`.
#[must_use]
#[testable]
const fn hull(pieces: &[IntPiece]) -> Hull {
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
            let least = least.bits();
            Hull::Interval(Scale {
                least,
                span: greatest.bits().wrapping_sub(least),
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
    let form = form_or_fail(source.form(), cannot);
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
