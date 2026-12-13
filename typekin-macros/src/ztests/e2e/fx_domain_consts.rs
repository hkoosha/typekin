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

#[typekin::integral(domain = 1..=9)]
pub(crate) struct Tagged<T: ?Sized>(u8);

#[typekin::integral(domain = 1..=9, unsafe_code = deny)]
pub(crate) struct DeniedDigit(u8);

#[typekin::integral(domain = 2..=7 | {0})]
pub struct Visible(pub u8);

#[typekin::counter(domain = 5..)]
pub(crate) struct Ticket(u64);

/// `nominal` publishes no domain constants unless asked to.
#[typekin::nominal(domain = 1..=1023, with = domain_consts)]
pub(crate) struct Port(u16);

#[typekin::nominal(domain = 1..=1023)]
pub(crate) struct Socket(u16);

#[typekin::integral(domain = 1..=10, without = domain_consts)]
pub(crate) struct Quiet(u8);

/// No domain: `MIN` and `MAX` are the raw type's, and there is no `DOMAIN`.
#[typekin::integral]
pub(crate) struct Plain(u8);

#[typekin::integral]
pub(crate) struct PlainSigned(i16);

#[typekin::integral]
pub(crate) struct PlainSize(usize);

#[typekin::float]
pub(crate) struct PlainFloat(f64);

#[typekin::integral(without = domain_consts)]
pub(crate) struct PlainQuiet(u8);

pub(crate) const fn is_odd(raw: u8) -> bool {
    return raw % 2 == 1;
}

/// A `valid` callback hides `MIN` and `MAX`: the constants are left out.
#[typekin::integral(domain = 1..=9, valid = is_odd)]
pub(crate) struct Odd(u8);

/// A callback without a domain hides them too.
#[typekin::integral(valid = is_odd)]
pub(crate) struct PlainOdd(u8);

/// A domain without a form: the constants are left out.
#[typekin::integral(domain = count_ones in {3})]
pub(crate) struct Sparse(u16);

/// A float lens: the constants are left out.
#[typekin::float(domain = abs in ..=1.0)]
pub(crate) struct Magnitude(f64);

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

#[typekin::bitflag(repr = u8, integral = [domain = 0..=3])]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}

#[typekin::bitflag(repr = u8, integral = [domain = 0..=3, with = domain_consts])]
pub(crate) enum Mode {
    Fast = 0b01,
    Safe = 0b10,
}
