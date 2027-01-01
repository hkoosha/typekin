use typekin::facet::{
    Construct,
    Typekin,
};

/// Unvalidated: `make` exists, and with it `Construct`.
#[typekin::integral]
pub(crate) struct Plain(u32);

#[typekin::integral(domain = 1..=1023)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = 1..=10, error = RetryError)]
pub(crate) struct Retry(u8);

#[typekin::integral(domain = 1..=10, noun = "retry limit")]
pub(crate) struct RetryLimit(u8);

/// Enum storage: `raw` decodes.
#[typekin::integral(domain = ..=100, storage = enum, unsafe = allow)]
pub(crate) struct Percent(u8);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub(crate) struct Ratio(f64);

#[typekin::nominal]
pub(crate) struct EchoId(u16);

#[typekin::integral]
pub(crate) struct Tagged<T>(u32);

#[typekin::integral(domain = 1..=1023, without = external)]
pub(crate) struct WithoutFacet(u16);

/// A percentage can be zero, but a count stored in `NonZeroU32` cannot.
#[typekin::integral(domain = 1.., with = external, friend = Make for Percent)]
pub(crate) struct Count(u32);

/// What generic code reaches through the facet crate alone.
pub(crate) fn rebuild<T: Typekin>(raw: T::Raw) -> Result<T, T::Error> {
    return T::try_construct(raw);
}

pub(crate) fn raw_of<T: Typekin>(it: T) -> T::Raw {
    return it.raw();
}

pub(crate) fn construct<T: Construct>(raw: T::Raw) -> T {
    return T::construct(raw);
}

/// The value message, read through the base trait.
pub(crate) fn failure_value<T: Typekin>() -> &'static str {
    return T::FAILURE_VALUE;
}

/// The operation result message, read through the base trait.
pub(crate) fn failure_result<T: Typekin>() -> &'static str {
    return T::FAILURE_RESULT;
}

/// The `map` message, read through the base trait.
pub(crate) fn failure_map<T: Typekin>() -> &'static str {
    return T::FAILURE_MAP;
}

/// The overflow message, read through the base trait.
pub(crate) fn failure_overflow<T: Typekin>() -> &'static str {
    return T::FAILURE_OVERFLOW;
}
