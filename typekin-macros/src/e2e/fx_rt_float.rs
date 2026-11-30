use typekin::rt::{
    CoreFloat,
    CoreFloatUnordered,
    FloatMathStd,
};

/// NaN-free with a private field, so `Ord`: `min`, `max`, and `clamp` are
/// `Ord`'s, and the domain decides `is_nan`.
#[typekin::float(domain = 0.0..=1.0, with = rt)]
pub(crate) struct Ratio(f64);

/// Admits NaN, so no `Ord`: the runtime's `min`, `max`, and `clamp`.
#[typekin::float(with = rt)]
pub(crate) struct Reading(f64);

/// `math = std`: the runtime's float math, `std`'s functions included.
#[typekin::float(domain = 0.0..=1.0, math = std, with = rt)]
pub(crate) struct Fraction(f64);

#[typekin::float(domain = -1.0..=1.0, with = rt)]
pub(crate) struct Unit(f32);

/// `strict` prechecks with its own messages: the forwards stay inline.
#[typekin::float(
    domain = 0.0..=1.0,
    enforcement = strict,
    math = std,
    with = rt,
)]
pub(crate) struct StrictFraction(f64);

pub(crate) fn is_core_float<T: CoreFloat>() {}

pub(crate) fn is_unordered<T: CoreFloatUnordered>() {}

pub(crate) fn is_float_math_std<T: FloatMathStd>() {}

/// `RADIX` through the runtime alone.
pub(crate) fn radix<T: CoreFloat>() -> u32 {
    return T::RADIX;
}
