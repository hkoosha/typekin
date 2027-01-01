use crate::*;

/// The hull `10..=20`, where `15` is a hole, stored in an enum.
#[typekin::integral(domain = 10..=20 & !{15}, overlay = unsafe)]
pub(crate) struct Hulled(u8);

/// `Hulled` on primitive storage.
#[typekin::integral(
    domain = 10..=20 & !{15},
    without = non_zero,
    overlay = [plain_storage, unsafe],
)]
pub(crate) struct Unhulled(u8);

/// A signed hull around zero, stored in an enum.
#[typekin::integral(domain = -3..=3, overlay = unsafe)]
pub(crate) struct Around(i16);

/// `Hulled`, but generic.
#[typekin::integral(domain = 1..=100, overlay = unsafe)]
pub(crate) struct Tagged<T>(u32);

/// A visible field keeps the primitive.
#[typekin::integral(domain = ..=100, overlay = unsafe)]
pub(crate) struct Visible(pub(crate) u8);

/// `plain_storage` keeps the primitive where enum storage would be chosen, and
/// lends it as `AsRef<u8>`.
#[typekin::integral(domain = ..=100, overlay = [plain_storage, unsafe])]
pub(crate) struct Lent(u8);

/// On a domain without zero, `plain_storage` keeps `NonZero` storage, which
/// lends the raw value too.
#[typekin::integral(domain = 1..=100, overlay = [plain_storage, unsafe])]
pub(crate) struct LentNonZero(u8);

/// Past the limit of 256 values, the primitive.
#[typekin::integral(domain = ..=1000, overlay = unsafe)]
pub(crate) struct Thousand(u16);

/// `Hulled` with every ingress path: a primitive friend, a `mapped`
/// type, and Serde.
#[typekin::integral(
    domain = 10..=20 & !{15},
    friend = Make for u8,
    mapped = Make for Loose::raw(Loose),
    with = serde,
    overlay = unsafe,
)]
pub(crate) struct Entry(u8);

/// A source of `Entry` that can hold anything.
pub(crate) struct Loose(pub(crate) u8);

impl Loose {
    pub(crate) const fn raw(self) -> u8 {
        return self.0;
    }
}

/// A bitflag value type keeps primitive storage without the opt-in.
#[typekin::bitflag(repr = u8, integral = [domain = ..=3], overlay = unsafe)]
pub(crate) enum Pair {
    Left = 0b01,
    Right = 0b10,
}

/// A bitflag value type on enum storage, by the opt-in.
#[typekin::bitflag(
    repr = u8,
    integral = [domain = ..=3, overlay = enum_storage],
    overlay = unsafe,
)]
pub(crate) enum Duo {
    First = 0b01,
    Second = 0b10,
}

/// Narrow storage: a `u32` domain held in a `u16`.
#[typekin::integral(domain = ..=60_000, overlay = narrow_storage)]
pub(crate) struct Meters(u32);

/// Narrow storage of a hull of at most 256 values: an enum over `u8`.
#[typekin::integral(domain = ..=200, overlay = [narrow_storage, unsafe])]
pub(crate) struct Percent(u32);

/// Like `Percent` with a signed hull, over `i8`.
#[typekin::integral(domain = -100..=100, overlay = [narrow_storage, unsafe])]
pub(crate) struct Tilt(i64);

/// Like `Percent` with a hull away from zero, over `u16`: an enum's
/// discriminants are the raw values.
#[typekin::integral(
    domain = 1000..=1100,
    overlay = [narrow_storage, unsafe],
)]
pub(crate) struct Altitude(u32);
