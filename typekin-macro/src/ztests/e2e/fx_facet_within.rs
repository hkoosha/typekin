/// An inline source.
#[typekin::integral(domain = ..=100, without = external, unsafe = allow)]
pub(crate) struct Percent(u8);

/// A default-mode source publishes the same domain.
#[typekin::integral(domain = ..=100, unsafe = allow)]
pub(crate) struct FacetPercent(u8);

/// A default-mode target proving from sources in both modes.
#[typekin::integral(
    domain = ..=255,
    friend = [
        Within for Percent,
        Within for FacetPercent,
        Within for u8,
    ],
)]
pub(crate) struct FacetByte(u16);

/// An inline target of the `facet` source.
#[typekin::integral(
    domain = ..=255,
    without = external,
    friend = Within for FacetPercent,
)]
pub(crate) struct Byte(u16);

/// A generic `facet` target, proven where instantiated.
#[typekin::integral(
    domain = ..=1000,
    friend = Within for FacetPercent,
)]
pub(crate) struct Carried<D>(u32);

pub(crate) struct In;

/// An inline `Rescale` source over an even span.
#[typekin::integral(domain = ..=200, without = external, unsafe = allow)]
pub(crate) struct Level(u8);

/// The same as a `facet` source.
#[typekin::integral(domain = ..=200, unsafe = allow)]
pub(crate) struct FacetLevel(u8);

/// A default-mode target mapping sources in both modes.
#[typekin::integral(
    domain = ..=100,
    friend = [
        Rescale for Level,
        Rescale for FacetLevel,
        Rescale for u8,
    ],
)]
pub(crate) struct FacetHalf(u8);

/// An inline target of the `facet` source.
#[typekin::integral(
    domain = ..=100,
    without = external,
    friend = Rescale for FacetLevel,
)]
pub(crate) struct Half(u8);

/// `raw` of 0 to 200 onto 0 to 100, a tie away from zero.
pub(crate) fn halved(raw: u8) -> u8 {
    return raw / 2 + raw % 2;
}

/// A `facet` target of a source that does not vouch for its domain.
#[typekin::integral(
    domain = 1..=100,
    friend = Within for crate::fx_within::LookAlike,
)]
pub(crate) struct FacetPresent(u8);
