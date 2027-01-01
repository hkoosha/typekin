use crate::*;

/// A typekin source over an even span: every odd value maps halfway
/// between two targets.
#[typekin::integral(domain = ..=200, unsafe = allow)]
pub(crate) struct Level(u8);

#[typekin::integral(
    domain = ..=100,
    friend = [
        Rescale for Level,
        Rescale for u8,
    ],
)]
pub(crate) struct HalfAway(u8);

#[typekin::integral(
    domain = ..=100,
    round = floor,
    friend = [
        Rescale for Level,
        Rescale for u8,
    ],
)]
pub(crate) struct Floor(u8);

#[typekin::integral(
    domain = ..=100,
    round = ceil,
    friend = [
        Rescale for Level,
        Rescale for u8,
    ],
)]
pub(crate) struct Ceil(u8);

/// A signed integer-backed source over an even span, so that values map halfway
/// below zero too.
#[typekin::integral(domain = -100..=100, unsafe = allow)]
pub(crate) struct Swing(i8);

#[typekin::integral(
    domain = -50..=50,
    friend = [
        Rescale for Swing,
        Rescale for i8,
    ],
)]
pub(crate) struct SignedHalfAway(i8);

#[typekin::integral(
    domain = -50..=50,
    round = floor,
    friend = [
        Rescale for Swing,
        Rescale for i8,
    ],
)]
pub(crate) struct SignedFloor(i8);

#[typekin::integral(
    domain = -50..=50,
    round = ceil,
    friend = [
        Rescale for Swing,
        Rescale for i8,
    ],
)]
pub(crate) struct SignedCeil(i8);

/// Every `u8`: the hull of a target without a domain is its raw type.
#[typekin::integral(
    friend = [
        Rescale for u64,
        Rescale for i64,
        Rescale for u128,
        Rescale for usize,
    ],
)]
pub(crate) struct Shade(u8);

/// A 128-bit target span: the map divides a 256-bit product.
#[typekin::integral(friend = Rescale for u8)]
pub(crate) struct Huge(u128);

#[typekin::integral(
    domain = -10..=10,
    friend = [
        Rescale for i128,
        Rescale for u128,
    ],
)]
pub(crate) struct Tilt(i128);

/// `Within` and `Rescale` from one source: `of` keeps the value, `rescale`
/// maps it.
#[typekin::integral(domain = ..=255, friend = Within + Rescale for Level)]
pub(crate) struct Both(u16);

pub(crate) struct In;

#[typekin::integral(domain = ..=100, friend = Rescale for u8)]
pub(crate) struct Tagged<D>(u8);

#[typekin::integral(
    domain = ..=100,
    overlay = checked,
    friend = Rescale for u8,
)]
pub(crate) struct Quiet(u8);

/// A bitflag value type takes `Rescale` in its nested configuration.
#[typekin::bitflag(repr = u8, integral = [domain = ..=0b111, friend = Rescale for u8])]
pub(crate) enum Access {
    Read = 1,
    Write = 2,
    Exec = 4,
}

/// How a reference map rounds.
#[derive(Clone, Copy)]
pub(crate) enum Mode {
    HalfAway,
    Floor,
    Ceil,
}

/// `value` mapped linearly from `source` (`lo`, `hi`) onto `target`,
/// computed in `f64`, exact for 8-bit hulls: a quotient of integers below
/// `2^16` by one below `2^8` is either exact or at least `1/512` away from
/// every half.
pub(crate) fn reference(
    value: i128,
    source: (i128, i128),
    target: (i128, i128),
    mode: Mode,
) -> i128 {
    let exact = target.0 as f64
        + (value - source.0) as f64 * (target.1 - target.0) as f64
            / (source.1 - source.0) as f64;
    let rounded = match mode {
        Mode::HalfAway => exact.round(),
        Mode::Floor => exact.floor(),
        Mode::Ceil => exact.ceil(),
    };
    return rounded as i128;
}

/// `numerator / divisor` rounded half up, in `u128`: the reference for
/// wide sources onto 8-bit targets.
pub(crate) fn nearest(
    numerator: u128,
    divisor: u128,
) -> u128 {
    return (numerator / divisor)
        + u128::from(2 * (numerator % divisor) >= divisor);
}
