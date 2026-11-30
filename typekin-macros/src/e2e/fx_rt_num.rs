//! Generic code over the runtime's primitive layer: inside these functions,
//! a method can only be the layer's, never the primitive's own.

use core::cmp::Ordering;
use core::num::FpCategory;

use typekin::rt::num::{
    Ascii,
    AsciiNonConst,
    Float,
    FloatNonConst,
    Int,
    SignedInt,
    TryIntoPrim,
    UnsignedInt,
    UnsignedIntNonConst,
};

pub(crate) fn count_ones<T: Int>(it: T) -> u32 {
    return it.count_ones();
}

pub(crate) fn wrapping_add<T: Int>(
    it: T,
    rhs: T,
) -> T {
    return it.wrapping_add(rhs);
}

pub(crate) fn checked_add<T: Int>(
    it: T,
    rhs: T,
) -> Option<T> {
    return it.checked_add(rhs);
}

pub(crate) fn successor<T: Int>(it: T) -> Option<T> {
    return it.checked_add(T::ONE);
}

pub(crate) fn bounds<T: Int>() -> (T, T) {
    return (T::MIN, T::MAX);
}

pub(crate) fn from_be_bytes<T: Int>(bytes: T::Bytes) -> T {
    return T::from_be_bytes(bytes);
}

pub(crate) fn unsigned_abs<T: SignedInt>(it: T) -> T::Unsigned {
    return it.unsigned_abs();
}

pub(crate) fn is_power_of_two<T: UnsignedInt>(it: T) -> bool {
    return it.is_power_of_two();
}

pub(crate) fn carrying_add<T: UnsignedIntNonConst>(
    it: T,
    rhs: T,
    carry: bool,
) -> (T, bool) {
    return it.carrying_add(rhs, carry);
}

pub(crate) fn classify<T: Float>(it: T) -> FpCategory {
    return it.classify();
}

pub(crate) fn total_cmp<T: FloatNonConst>(
    it: T,
    that: T,
) -> Ordering {
    return it.total_cmp(&that);
}

pub(crate) fn mantissa_digits<T: Float>() -> u32 {
    return T::MANTISSA_DIGITS;
}

pub(crate) fn uppercase<T: Ascii>(it: T) -> T {
    return it.to_ascii_uppercase();
}

pub(crate) fn same_ignoring_case<T: Ascii>(
    it: T,
    other: T,
) -> bool {
    return it.eq_ignore_ascii_case(&other);
}

pub(crate) fn escaped_len<T: AsciiNonConst>(it: T) -> usize {
    return it.escape_ascii().count();
}

pub(crate) fn as_u8<T: TryIntoPrim>(it: T) -> Result<u8, ()> {
    return it.try_into_u8();
}

pub(crate) fn as_u32<T: TryIntoPrim>(it: T) -> Result<u32, ()> {
    return it.try_into_u32();
}

pub(crate) fn as_f64<T: TryIntoPrim>(it: T) -> Result<f64, ()> {
    return it.try_into_f64();
}

pub(crate) fn as_f32<T: TryIntoPrim>(it: T) -> Result<f32, ()> {
    return it.try_into_f32();
}
