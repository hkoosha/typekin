//! The published domain’s accepted extremes.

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

#[typekin::nominal(domain = 1..=1023)]
pub(crate) struct Port(u16);

/// No domain: the raw extremes, without written text.
#[typekin::integral]
pub(crate) struct Plain(u8);

#[typekin::integral]
pub(crate) struct PlainSigned(i16);

#[typekin::integral]
pub(crate) struct PlainSize(usize);

#[typekin::ieee_float]
pub(crate) struct PlainFloat(f64);

pub(crate) const fn is_odd(raw: u8) -> bool {
    return raw % 2 == 1;
}

/// A function hides the extremes.
#[typekin::integral(domain = 1..=9 & self::is_odd(_))]
pub(crate) struct Odd(u8);

/// A function without a set hides them too.
#[typekin::integral(domain = self::is_odd(_))]
pub(crate) struct PlainOdd(u8);

/// A domain without a form: the extremes are absent.
#[typekin::integral(domain = count_ones in {3})]
pub(crate) struct Sparse(u16);

/// A float lens: the extremes are absent.
#[typekin::ieee_float(domain = abs in ..=1.0)]
pub(crate) struct Magnitude(f64);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub(crate) struct Ratio(f64);

#[typekin::ieee_float(domain = 0.0..1.0)]
pub(crate) struct Fraction(f64);

#[typekin::ieee_float(domain = -1.0..1.0)]
pub(crate) struct Signal(f32);

/// Exclusive at zero: `MIN` is the least positive subnormal.
#[typekin::ieee_float(domain = 0.0..=1.0 & !{0.0})]
pub(crate) struct Positive(f64);

/// Unbounded above: `MAX` is infinity, a member.
#[typekin::ieee_float(domain = 0.0..)]
pub(crate) struct Distance(f64);

/// NaN passes, and so does every number.
#[typekin::ieee_float(domain = !{0.5})]
pub(crate) struct NotHalf(f64);

/// An `f32` subnormal is not normal, though its `f64` widening is.
#[typekin::ieee_float(domain = is_normal & 0.0..)]
pub(crate) struct NormalPositive(f32);

#[typekin::ieee_float(domain = is_sign_negative & -1.0..=0.0)]
pub(crate) struct NegativeZeroToMinusOne(f64);

#[typekin::ieee_float(domain = mul(0.5) & 0.0..=4.0)]
pub(crate) struct HalfSteps(f64);

#[typekin::ieee_float(domain = is_nan)]
pub(crate) struct Missing(f32);

#[typekin::bitflag(repr = u8, integral = [domain = 0..=7])]
#[expect(
    clippy::upper_case_acronyms,
    reason = "these exact variant names exercise inherent constant collisions"
)]
pub(crate) enum Mode {
    MIN = 1,
    MAX = 2,
    DOMAIN = 4,
}

pub(crate) const fn is_odd_u32(raw: u32) -> bool {
    return raw % 2 == 1;
}

/// Functions by every kind of path.
pub(crate) mod paths {
    const fn small(raw: u32) -> bool {
        return raw < 9;
    }

    #[typekin::integral(
        domain = 1..=9
            & super::is_odd_u32(_)
            & self::small(_)
            & crate::fx_domain_consts::is_odd_u32(_)
            & Self::not_seven(_),
    )]
    pub(crate) struct Digit(u32);

    impl Digit {
        const fn not_seven(raw: u32) -> bool {
            return raw != 7;
        }
    }
}
