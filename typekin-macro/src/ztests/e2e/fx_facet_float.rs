use typekin::facet::{
    CoreFloat,
    CoreFloatUnordered,
    FloatMathStd,
};

/// Normalized with a private field, so `Ord`: `min`, `max`, and `clamp`
/// are `Ord`'s, and the domain decides `is_nan`.
#[typekin::normalized_float(domain = 0.0..=1.0)]
pub(crate) struct Ratio(f64);

/// Admits NaN, so no `Ord`: `min`, `max`, and `clamp` use float semantics.
#[typekin::ieee_float]
pub(crate) struct Reading(f64);

/// `math = std`: the facet module's float math, `std`'s functions included.
#[typekin::ieee_float(domain = 0.0..=1.0, math = std)]
pub(crate) struct Fraction(f64);

#[typekin::ieee_float(domain = -1.0..=1.0)]
pub(crate) struct Unit(f32);

pub(crate) fn is_core_float<T: CoreFloat>() {}

pub(crate) fn is_unordered<T: CoreFloatUnordered>() {}

pub(crate) fn is_float_math_std<T: FloatMathStd>() {}
