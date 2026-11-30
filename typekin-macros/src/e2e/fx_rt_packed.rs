use typekin::rt::Typekin;

/// A validated field: three bits hold more than its domain admits.
#[typekin::integral(domain = 1..=5)]
pub(crate) struct Gauge(u8);

/// A record under `rt`, with unclaimed bits (3..7).
#[typekin::packed(repr = u8, with = rt)]
pub(crate) struct Frame {
    #[bits(0..3)]
    pub(crate) gauge: Gauge,
    #[bit(7)]
    pub(crate) flag: bool,
}

/// A named error.
#[typekin::packed(repr = u8, error = PacketError, with = rt)]
pub(crate) struct Packet {
    #[bits(0..3)]
    pub(crate) gauge: Gauge,
}

/// `raw` through `try_construct`, for any runtime type.
pub(crate) fn rebuilt<T: Typekin>(it: T) -> Result<T, T::Error> {
    return T::try_construct(Typekin::raw(it));
}
