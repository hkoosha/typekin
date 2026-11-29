use crate::*;

/// The worked example of ADR 0041: dependents see `..=100`, validation
/// checks `..=63`, where `|` is closed.
#[typekin::integral(domain = ..=100, refine = ..=63)]
pub(crate) struct Pct(u8);

/// A `refine` without zero: `&` can reach zero, so its results are
/// validated, and storage is `NonZero` (enum storage, off here, would give
/// `..=100` a niche of its own).
#[typekin::integral(
    domain = ..=100,
    refine = 1..=100,
    without = enum_storage,
)]
pub(crate) struct PositivePct(u8);

/// Proven against `Pct`'s published API domain.
#[typekin::integral(domain = ..=100, friend = _(Pct) -> Within)]
pub(crate) struct Percent(u8);

/// Conversions follow the API domain, which `u8` cannot hold.
#[typekin::integral(domain = ..=1000, refine = ..=100)]
pub(crate) struct Permille(u16);

/// A fixed-profile entry point: `FIRST` and `next` follow `refine`.
#[typekin::counter(domain = ..=100, refine = 10..=50)]
pub(crate) struct Ticket(u8);

/// A bitflag value type narrows its accepted bits.
#[typekin::bitflag(integral = [domain = ..=0b111, refine = ..=0b11])]
#[repr(u8)]
pub(crate) enum Access {
    Read = 1,
    Write = 2,
}

/// `valid` callbacks belong to `domain`; every value passes them.
pub(crate) const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

#[typekin::integral(
    domain = ..=100,
    refine = ..=50,
    valid = is_even,
    without = domain_consts,
)]
pub(crate) struct EvenPct(u8);
