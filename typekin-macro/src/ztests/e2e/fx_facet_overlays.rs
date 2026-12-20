use typekin::facet::{
    Limit,
    Nominal,
};

#[typekin::nominal]
pub(crate) struct EchoId(u16);

#[typekin::limit(domain = 1..=10)]
pub(crate) struct Retries(u8);

#[typekin::limit(domain = 1..=10, error = AttemptsError)]
pub(crate) struct Attempts(u8);

/// Failures are results: there is no panicking `map`.
#[typekin::integral(overlay = [limit, checked], domain = 1..=10)]
pub(crate) struct CheckedRetries(u8);

/// The same as `Retries` without the facet crate.
#[typekin::limit(domain = 1..=10, without = external)]
pub(crate) struct InlineRetries(u8);

pub(crate) fn is_nominal<T: Nominal>() {}

pub(crate) fn is_limit<T: Limit>() {}
