use crate::*;

/// The worked example of ADR 0006: dependents see `..=100`, validation
/// checks `..=63`, where `|` is closed.
#[typekin::integral(domain = ..=100, refine = ..=63)]
pub(crate) struct Pct(u8);

/// A `refine` without zero: `&` can reach zero, so its results are
/// validated, and storage is `NonZero` (enum storage, off here, would give
/// `..=100` a niche of its own).
#[typekin::integral(
    domain = ..=100,
    refine = 1..=100,
    storage = default,
)]
pub(crate) struct PositivePct(u8);

/// Proven against `Pct`'s published API domain.
#[typekin::integral(domain = ..=100, friend = _(Pct) -> Within)]
pub(crate) struct Percent(u8);

/// Conversions follow the API domain, which `u8` cannot hold.
#[typekin::integral(domain = ..=1000, refine = ..=100)]
pub(crate) struct Permille(u16);

/// A fixed-overlay entry point: `FIRST` and `next` follow `refine`.
#[typekin::counter(domain = ..=100, refine = 10..=50)]
pub(crate) struct Ticket(u8);

/// A bitflag value type narrows its accepted bits.
#[typekin::bitflag(repr = u8, integral = [domain = ..=0b111, refine = ..=0b11])]
pub(crate) enum Access {
    Read = 1,
    Write = 2,
}

/// Functions beside the set of `domain`; every value passes them.
pub(crate) const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

#[typekin::integral(
    domain = ..=100 & self::is_even(_),
    refine = ..=50,
)]
pub(crate) struct EvenPct(u8);

// -------------------------------------------------------------------------
// `refine = SET & self::check(_)`

pub(crate) const fn is_prime(raw: u8) -> bool {
    let mut divisor = 2;
    while divisor <= raw / divisor {
        if raw.is_multiple_of(divisor) {
            return false;
        }
        divisor += 1;
    }
    return raw >= 2;
}

/// A callback only the accepted domain runs: `Prime` still publishes
/// `2..=100`, which `Factor` proves against.
#[typekin::integral(
    domain = 2..=100,
    refine = self::is_prime(_),
)]
pub(crate) struct Prime(u8);

/// The set reaches outside `domain` at 0 and 1, which `is_prime` rejects:
/// `cargo check` evaluates the proof.
#[typekin::integral(
    domain = 2..=100,
    refine = ..=50 & self::is_prime(_),
)]
pub(crate) struct SmallPrime(u8);

/// Proven against the published `2..=100` of both: a function there would
/// publish no form.
#[typekin::integral(
    domain = 2..=100,
    friend = [_(Prime) -> Within, _(SmallPrime) -> Within],
)]
pub(crate) struct Factor(u8);

pub(crate) const fn below_ten(raw: u8) -> bool {
    return raw < 10;
}

/// `|` is closed over `..=63`, but the callback blocks the proof.
#[typekin::integral(
    domain = ..=63,
    refine = self::below_ten(_),
)]
pub(crate) struct Digit(u8);

/// Storage follows the `refine` set, which excludes zero; enum storage,
/// off here, would give `..=100` a niche of its own.
#[typekin::integral(
    domain = ..=100,
    refine = 1..=100 & self::is_prime(_),
    storage = default,
)]
pub(crate) struct NonZeroPrime(u8);

pub(crate) const fn is_natural(raw: i16) -> bool {
    return raw >= 0;
}

/// Negative values outside `domain`, which the proof walks.
#[typekin::integral(
    domain = 0..=100,
    refine = -300..=50 & self::is_natural(_),
)]
pub(crate) struct Natural(i16);

pub(crate) const fn is_small(raw: u32) -> bool {
    return raw <= 100;
}

/// At the limit: the set admits 65536 values outside `domain`.
#[typekin::integral(
    domain = ..=100,
    refine = ..=65_636 & self::is_small(_),
)]
pub(crate) struct Bounded(u32);

/// A generic type proves where a constructor is instantiated.
#[typekin::integral(
    domain = 2..=100,
    refine = ..=50 & self::is_prime(_),
)]
pub(crate) struct TaggedPrime<T>(u8);

pub(crate) fn is_even_at_runtime(raw: u8) -> bool {
    return raw % 2 == 0;
}

/// Without values outside `domain` there is no proof, so the callback
/// need not be `const`.
#[typekin::integral(
    konst = none,
    domain = ..=100,
    refine = ..=50 & self::is_even_at_runtime(_),
)]
pub(crate) struct RuntimeEven(u8);

pub(crate) const fn at_most_one_bit(raw: u8) -> bool {
    return raw.count_ones() <= 1;
}

/// A bitflag value type narrows its accepted bits by a callback.
#[typekin::bitflag(repr = u8, integral = [
    domain = ..=0b111,
    refine = self::at_most_one_bit(_),
])]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
}

pub(crate) const fn at_most_fifty(raw: u8) -> bool {
    return raw <= 50;
}

/// The root's callback rejects every value the `refine` set admits outside
/// `domain` (`101..=200`), though `refine`'s accepts half of them: the
/// proof runs the root's callbacks first, as validation does.
#[typekin::integral(
    domain = ..=100 & self::at_most_fifty(_),
    refine = ..=200 & self::is_even(_),
)]
pub(crate) struct EvenFifty(u8);
