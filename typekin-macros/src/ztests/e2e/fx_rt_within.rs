/// An inline source.
#[typekin::integral(domain = ..=100)]
pub(crate) struct Percent(u8);

/// An `rt` source: it publishes the same constants.
#[typekin::integral(domain = ..=100, with = rt)]
pub(crate) struct RtPercent(u8);

/// An `rt` target, whose proofs run the runtime's check.
#[typekin::integral(
    domain = ..=255,
    with = rt,
    friend = [
        _(Percent) -> Within,
        _(RtPercent) -> Within,
        _(u8) -> Within,
    ],
)]
pub(crate) struct RtByte(u16);

/// An inline target of the `rt` source.
#[typekin::integral(domain = ..=255, friend = _(RtPercent) -> Within)]
pub(crate) struct Byte(u16);

/// A generic `rt` target, proven where instantiated.
#[typekin::integral(
    domain = ..=1000,
    with = rt,
    friend = _(RtPercent) -> Within,
)]
pub(crate) struct Carried<D>(u32);

pub(crate) struct In;

/// An inline `Rescale` source over an even span.
#[typekin::integral(domain = ..=200)]
pub(crate) struct Level(u8);

/// The same as an `rt` source.
#[typekin::integral(domain = ..=200, with = rt)]
pub(crate) struct RtLevel(u8);

/// An `rt` target, whose map is the runtime's.
#[typekin::integral(
    domain = ..=100,
    with = rt,
    friend = [
        _(Level) -> Rescale,
        _(RtLevel) -> Rescale,
        _(u8) -> Rescale,
    ],
)]
pub(crate) struct RtHalf(u8);

/// An inline target of the `rt` source.
#[typekin::integral(domain = ..=100, friend = _(RtLevel) -> Rescale)]
pub(crate) struct Half(u8);

/// `raw` of 0 to 200 onto 0 to 100, a tie away from zero.
pub(crate) fn halved(raw: u8) -> u8 {
    return raw / 2 + raw % 2;
}

/// An `rt` target of a source that does not vouch for its domain.
#[typekin::integral(
    domain = 1..=100,
    with = rt,
    friend = _(crate::fx_within::LookAlike) -> Within,
)]
pub(crate) struct RtPresent(u8);
