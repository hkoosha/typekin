use core::time::Duration;

/// An integer read through `rt::serde::deserialize_raw`.
#[typekin::integral(domain = 1..=1023, with = [rt, serde])]
pub(crate) struct Port(u16);

/// A float, the same.
#[typekin::float(domain = 0.0..=1.0, with = [rt, serde])]
pub(crate) struct Ratio(f64);

/// A count through `rt::serde::deserialize_count`.
#[typekin::duration(unit = secs, domain = 1..=60, with = [rt, serde])]
pub(crate) struct Window(Duration);

/// A text written through `rt::serde::serialize_text`.
#[typekin::text(len = 1..=4, with = [rt, serde])]
pub(crate) struct Code(String);

/// Validated bytes through `rt::serde::*_hex`.
pub(crate) const fn not_zero(bytes: &[u8; 2]) -> bool {
    return bytes[0] != 0 || bytes[1] != 0;
}

#[typekin::bytes(valid = not_zero, with = [rt, serde])]
pub(crate) struct Tag([u8; 2]);

/// A bitflag written as its value always.
#[typekin::bitflag(with = [rt, serde_with_value], integral = [domain = 0..=3])]
#[repr(u8)]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
}

/// A record through the integral core's `rt::serde::deserialize_raw`.
#[typekin::packed(repr = u8, with = [rt, serde])]
pub(crate) struct Pair {
    #[bit(0)]
    pub(crate) left: bool,
    #[bit(1)]
    pub(crate) right: bool,
}
