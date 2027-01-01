use crate::*;

/// Enum storage over the hull `10..=20`, where `15` is a hole.
#[typekin::integral(domain = 10..=20 & !{15}, unsafe = allow)]
pub(crate) struct Hulled(u8);

/// `Hulled` on primitive storage.
#[typekin::integral(
    domain = 10..=20 & !{15},
    without = non_zero,
    storage = default,
    unsafe = allow,
)]
pub(crate) struct Unhulled(u8);

/// A signed hull around zero.
#[typekin::integral(domain = -3..=3, unsafe = allow)]
pub(crate) struct Around(i16);

/// A generic typekin type on enum storage.
#[typekin::integral(domain = 1..=100, unsafe = allow)]
pub(crate) struct Tagged<T>(u32);

/// A visible field keeps the default storage primitive.
#[typekin::integral(domain = ..=100, unsafe = allow)]
pub(crate) struct Visible(pub(crate) u8);

/// `storage = default` keeps the primitive where enum storage would be
/// chosen, and lends it as `AsRef<u8>`.
#[typekin::integral(domain = ..=100, storage = default, unsafe = allow)]
pub(crate) struct Lent(u8);

/// Beside a domain without zero, `storage = default` keeps `NonZero`
/// storage, which lends the raw value too.
#[typekin::integral(domain = 1..=100, storage = default, unsafe = allow)]
pub(crate) struct LentNonZero(u8);

/// Past the limit of 256 values, the primitive.
#[typekin::integral(domain = ..=1000, unsafe = allow)]
pub(crate) struct Thousand(u16);

/// `Hulled` with every ingress path: a primitive friend, a `mapped`
/// type, and Serde.
#[typekin::integral(
    domain = 10..=20 & !{15},
    friend = Make for u8,
    mapped = Make for Narrow::raw(Narrow),
    with = serde,
    unsafe = allow,
)]
pub(crate) struct Entry(u8);

/// A `mapped` source of `Entry`, on primitive storage without `unsafe`
/// code, so that a test can build a value outside `Entry`'s hull.
#[typekin::integral(
    domain = 11..=13,
    without = non_zero,
    unsafe = deny,
)]
pub(crate) struct Narrow(u8);

/// A `Narrow` value outside its domain, as `unsafe` code may build one.
pub(crate) fn narrow_outside(raw: u8) -> Narrow {
    // SAFETY: `Narrow` is a transparent `u8` on primitive storage; the
    // value breaks only its domain, which the test probes.
    return unsafe { ::core::mem::transmute::<u8, Narrow>(raw) };
}

/// A bitflag value type keeps primitive storage without the opt-in.
#[typekin::bitflag(repr = u8, integral = [domain = ..=3], unsafe = allow)]
pub(crate) enum Pair {
    Left = 0b01,
    Right = 0b10,
}

/// A bitflag value type on enum storage, by the opt-in.
#[typekin::bitflag(
    repr = u8,
    integral = [domain = ..=3, storage = enum],
    unsafe = allow,
)]
pub(crate) enum Duo {
    First = 0b01,
    Second = 0b10,
}

/// Narrow storage: a `u32` domain held in a `u16`.
#[typekin::integral(domain = ..=60_000, storage = narrow, unsafe = allow)]
pub(crate) struct Meters(u32);

/// Narrow storage of a signed domain, in safe code: the primitive, never
/// an enum.
#[typekin::integral(
    domain = -100..=100,
    storage = narrow,
    unsafe = deny,
)]
pub(crate) struct Offset(i64);

/// Narrow storage of a hull of at most 256 values: an enum over `u8`.
#[typekin::integral(domain = ..=200, storage = narrow, unsafe = allow)]
pub(crate) struct Percent(u32);

/// Narrow storage of a signed hull of at most 256 values: an enum over `i8`.
#[typekin::integral(domain = -100..=100, storage = narrow, unsafe = allow)]
pub(crate) struct Tilt(i64);

/// Narrow storage of a hull of at most 256 values away from zero: an enum
/// over `u16`, whose discriminants are the raw values.
#[typekin::integral(
    domain = 1000..=1100,
    storage = narrow,
    unsafe = allow,
)]
pub(crate) struct Altitude(u32);

/// A float takes `storage = default`, the primitive it always holds.
#[typekin::ieee_float(domain = 0.0..=1.0, storage = default)]
pub(crate) struct Share(f64);
