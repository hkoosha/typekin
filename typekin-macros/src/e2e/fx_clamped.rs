use crate::*;

#[typekin::integral(domain = ..=100)]
pub(crate) struct Percent(u8);

#[typekin::integral(domain = -50..=50)]
pub(crate) struct Offset(i16);

/// Open at the top: only the lower end clamps.
#[typekin::integral(domain = 1..)]
pub(crate) struct Count(u64);

#[typekin::integral(domain = ..=100, refine = ..=63)]
pub(crate) struct Refined(u8);

#[typekin::integral(domain = ..=100, panic_at = arithmetic)]
pub(crate) struct Reporting(u8);

#[typekin::integral(domain = ..=10 | 20..=30)]
pub(crate) struct Holey(u8);

pub(crate) const fn is_small(raw: u8) -> bool {
    return raw < 10;
}

#[typekin::integral(domain = ..=100, valid = is_small, without = domain_consts)]
pub(crate) struct Called(u8);

#[typekin::integral]
pub(crate) struct Plain(u8);

#[typekin::nominal(domain = ..=100)]
pub(crate) struct Id(u8);

#[typekin::circular(domain = ..360)]
pub(crate) struct Degrees(u16);

#[typekin::integral(domain = ..=100, without = fn_make_clamped)]
pub(crate) struct Unclamped(u8);

#[typekin::bitflag(integral = [domain = ..=0b111])]
#[repr(u8)]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
    Exec = 4,
}

#[typekin::float(domain = 0.0..=1.0)]
pub(crate) struct Unit(f64);

/// Exclusive at the top: the greatest member is `1.0`'s predecessor.
#[typekin::float(domain = 0.0..1.0)]
pub(crate) struct Fraction(f64);

#[typekin::float(domain = -1.0..=1.0)]
pub(crate) struct Signal(f32);

/// Open at the top: its greatest member is infinity.
#[typekin::float(domain = 0.0..)]
pub(crate) struct Distance(f64);

#[typekin::float(domain = !{0.5})]
pub(crate) struct NotHalf(f64);

#[typekin::float(konst = none)]
pub(crate) struct Meters(f64);

#[typekin::float(domain = 0.0..=1.0, panic_at = arithmetic)]
pub(crate) struct ReportingUnit(f64);
