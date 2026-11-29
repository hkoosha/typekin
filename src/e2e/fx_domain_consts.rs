//! Wrappers publishing their domain as `MIN`, `MAX`, and `DOMAIN`.

use crate::*;

#[typekin::integral(domain = 1..=10)]
pub(crate) struct Retries(u8);

#[typekin::integral(domain = 2..=4 | 8..10)]
pub(crate) struct Gear(u16);

/// Holes at both ends of the hull and inside it: `0`, `100`, and every
/// multiple of 7 (`98` among them).
#[typekin::integral(domain = 0..=100 & !{0} & !{100} & !mul(7))]
pub(crate) struct Holey(u32);

#[typekin::integral(domain = -40..=125)]
pub(crate) struct Celsius(i16);

/// Unbounded below: `MIN` is the raw type's.
#[typekin::integral(domain = ..0)]
pub(crate) struct Negative(i8);

/// `2^32` folds to `usize::MAX` below 64 bits.
#[typekin::integral(domain = 1..=4_294_967_296)]
pub(crate) struct Capacity(usize);

#[typekin::integral(domain = 1..=9, hide_in = none)]
pub(crate) struct Tagged<T: ?Sized>(u8);

#[typekin::integral(domain = 1..=9, unsafe_code = deny)]
pub(crate) struct DeniedDigit(u8);

#[typekin::integral(domain = 2..=7 | {0})]
pub struct Visible(pub u8);

#[typekin::counter(domain = 5..)]
pub(crate) struct Ticket(u64);

#[typekin::nominal(domain = 1..=1023)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = 1..=10, without = domain_consts)]
pub(crate) struct Quiet(u8);

pub(crate) const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

/// Callbacks hide `MIN` and `MAX`, not `DOMAIN`.
#[typekin::integral(domain = 1..=10, valid = is_even)]
pub(crate) struct EvenRetries(u8);

/// A lens without a form hides `MIN` and `MAX` too.
#[typekin::integral(domain = count_ones in {3})]
pub(crate) struct ThreeBits(u16);

#[typekin::integral]
pub(crate) struct Plain(u8);

#[typekin::integral(with = non_zero)]
pub(crate) struct NonZeroOnly(u8);

#[typekin::float(domain = 0.0..=1.0)]
pub(crate) struct Ratio(f64);

#[typekin::float(domain = 0.0..1.0)]
pub(crate) struct Fraction(f64);

#[typekin::float(domain = -1.0..1.0)]
pub(crate) struct Signal(f32);

/// Exclusive at zero: `MIN` is the least positive subnormal.
#[typekin::float(domain = 0.0..=1.0 & !{0.0})]
pub(crate) struct Positive(f64);

/// Unbounded above: `MAX` is infinity, a member.
#[typekin::float(domain = 0.0..)]
pub(crate) struct Distance(f64);

/// NaN passes, and so does every number.
#[typekin::float(domain = !{0.5})]
pub(crate) struct NotHalf(f64);

/// An `f32` subnormal is not normal, though its `f64` widening is.
#[typekin::float(domain = is_normal & 0.0..)]
pub(crate) struct NormalPositive(f32);

#[typekin::float(domain = is_sign_negative & -1.0..=0.0)]
pub(crate) struct NegativeZeroToMinusOne(f64);

/// Only NaN: no number to publish.
#[typekin::float(domain = is_nan)]
pub(crate) struct OnlyNan(f64);

#[typekin::float(domain = abs in ..=1.0)]
pub(crate) struct SmallMagnitude(f64);

#[typekin::bitflag(integral = [domain = 0..=3])]
#[repr(u8)]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}

#[typekin::bitflag(integral = [domain = 0..=3, with = domain_consts])]
#[repr(u8)]
pub(crate) enum Mode {
    Fast = 0b01,
    Safe = 0b10,
}
