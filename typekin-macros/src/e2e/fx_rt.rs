use typekin::rt::{
    Construct,
    Messages,
    Typekin,
};

/// Unvalidated: `make` exists, and with it `Construct`.
#[typekin::integral(with = rt)]
pub(crate) struct Plain(u32);

#[typekin::integral(domain = 1..=1023, with = rt)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = 1..=10, error = RetryError, with = rt)]
pub(crate) struct Retry(u8);

#[typekin::integral(domain = 1..=10, noun = "retry limit", with = rt)]
pub(crate) struct RetryLimit(u8);

/// Enum storage: `raw` decodes.
#[typekin::integral(domain = ..=100, with = rt, storage = enum)]
pub(crate) struct Percent(u8);

#[typekin::float(domain = 0.0..=1.0, with = rt)]
pub(crate) struct Ratio(f64);

#[typekin::nominal(with = rt)]
pub(crate) struct EchoId(u16);

#[typekin::integral(with = rt)]
pub(crate) struct Tagged<T>(u32);

#[typekin::integral(domain = 1..=1023)]
pub(crate) struct WithoutRt(u16);

/// The runtime under another path.
pub(crate) mod kin {
    pub(crate) use typekin::rt::*;
}

#[typekin::integral(domain = 1.., with = rt, rt_path = crate::fx_rt::kin)]
pub(crate) struct Elsewhere(u8);

/// `self::` is this module's, as written, although `hide_in` moves the
/// generated code one level down.
#[typekin::integral(domain = 1.., with = rt, rt_path = self::kin)]
pub(crate) struct Nearby(u8);

/// What generic code reaches through the runtime alone.
pub(crate) fn rebuild<T: Typekin>(raw: T::Raw) -> Result<T, T::Error> {
    return T::try_construct(raw);
}

pub(crate) fn raw_of<T: Typekin>(it: T) -> T::Raw {
    return it.raw();
}

pub(crate) fn construct<T: Construct>(raw: T::Raw) -> T {
    return T::construct(raw);
}

pub(crate) fn messages<T: Typekin>() -> Messages {
    return T::MESSAGES;
}
