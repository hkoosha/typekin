/// An inline source.
#[typekin::integral(domain = ..=100, without = external)]
pub(crate) struct Percent(u8);

/// A default-mode source publishes the same domain.
#[typekin::integral(domain = ..=100)]
pub(crate) struct FacetPercent(u8);

/// A default-mode target proving from sources in both modes.
#[typekin::integral(
    domain = ..=255,
    friend = [
        _(Percent) -> Within,
        _(FacetPercent) -> Within,
        _(u8) -> Within,
    ],
)]
pub(crate) struct FacetByte(u16);

/// An inline target of the `facet` source.
#[typekin::integral(
    domain = ..=255,
    without = external,
    friend = _(FacetPercent) -> Within,
)]
pub(crate) struct Byte(u16);

/// A generic `facet` target, proven where instantiated.
#[typekin::integral(
    domain = ..=1000,
    friend = _(FacetPercent) -> Within,
)]
pub(crate) struct Carried<D>(u32);

pub(crate) struct In;

/// An inline `Rescale` source over an even span.
#[typekin::integral(domain = ..=200, without = external)]
pub(crate) struct Level(u8);

/// The same as a `facet` source.
#[typekin::integral(domain = ..=200)]
pub(crate) struct FacetLevel(u8);

/// A default-mode target mapping sources in both modes.
#[typekin::integral(
    domain = ..=100,
    friend = [
        _(Level) -> Rescale,
        _(FacetLevel) -> Rescale,
        _(u8) -> Rescale,
    ],
)]
pub(crate) struct FacetHalf(u8);

/// An inline target of the `facet` source.
#[typekin::integral(
    domain = ..=100,
    without = external,
    friend = _(FacetLevel) -> Rescale,
)]
pub(crate) struct Half(u8);

/// `raw` of 0 to 200 onto 0 to 100, a tie away from zero.
pub(crate) fn halved(raw: u8) -> u8 {
    return raw / 2 + raw % 2;
}

/// A `facet` target of a source that does not vouch for its domain.
#[typekin::integral(
    domain = 1..=100,
    friend = _(crate::fx_within::LookAlike) -> Within,
)]
pub(crate) struct FacetPresent(u8);
