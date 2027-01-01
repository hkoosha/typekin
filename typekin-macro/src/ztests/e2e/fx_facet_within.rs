/// A source.
#[typekin::integral(domain = ..=100)]
pub(crate) struct Percent(u8);

#[typekin::integral(
    domain = ..=255,
    friend = [
        Within for Percent,
        Within for u8,
    ],
)]
pub(crate) struct Byte(u16);

/// A generic target, proven where instantiated.
#[typekin::integral(
    domain = ..=1000,
    friend = Within for Percent,
)]
pub(crate) struct Carried<D>(u32);

pub(crate) struct In;

/// A `Rescale` source over an even span.
#[typekin::integral(domain = ..=200)]
pub(crate) struct Level(u8);

#[typekin::integral(
    domain = ..=100,
    friend = [
        Rescale for Level,
        Rescale for u8,
    ],
)]
pub(crate) struct Half(u8);

/// `raw` of 0 to 200 onto 0 to 100, a tie away from zero.
pub(crate) fn halved(raw: u8) -> u8 {
    return raw / 2 + raw % 2;
}

/// A target of a source that does not vouch for its domain.
#[typekin::integral(
    domain = 1..=100,
    friend = Within for crate::fx_within::LookAlike,
)]
pub(crate) struct Present(u8);
