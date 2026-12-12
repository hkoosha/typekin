use core::time::Duration;

use typekin::rt::{
    Typekin,
    UnitDuration,
};

/// Validated counts, all four operations opted into.
#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    with = [rt, math_add, math_sub, math_mul, math_div],
)]
pub(crate) struct Timeout(Duration);

/// No operation opted into: the runtime still has every checked form.
#[typekin::duration(unit = secs, domain = ..=60, with = rt)]
pub(crate) struct Window(Duration);

/// A named error for both constructors.
#[typekin::duration(unit = hours, domain = 1..=24, error = ShiftError, with = rt)]
pub(crate) struct Shift(Duration);

/// `a + b` for any duration type, through the runtime alone.
pub(crate) fn sum<T: UnitDuration>(
    lhs: T,
    rhs: T,
) -> Option<T> {
    return lhs.checked_add(rhs);
}

/// The value message, read through the base trait.
pub(crate) fn failure_value<T: Typekin>() -> &'static str {
    return T::FAILURE_VALUE;
}
