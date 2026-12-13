/// An integer read through `rt::serde::deserialize_raw`.
#[typekin::integral(domain = 1..=1023, with = [rt, serde])]
pub(crate) struct Port(u16);

/// A float, the same.
#[typekin::float(domain = 0.0..=1.0, with = [rt, serde])]
pub(crate) struct Ratio(f64);

/// A text written through `rt::serde::serialize_text`.
#[typekin::text(len = 1..=4, with = [rt, serde])]
pub(crate) struct Code(String);

/// A bitflag written as its value always.
#[typekin::bitflag(repr = u8, with = rt, serde = value, integral = [domain = 0..=3])]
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
