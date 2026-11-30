use typekin::rt::{
    Limit,
    Nominal,
};

#[typekin::nominal(with = rt)]
pub(crate) struct EchoId(u16);

#[typekin::version(supported = 1..=2, current = 2, with = rt)]
pub(crate) struct FormatVersion(u16);

#[typekin::limit(domain = 1..=10, with = rt)]
pub(crate) struct Retries(u8);

#[typekin::limit(domain = 1..=10, error = AttemptsError, with = rt)]
pub(crate) struct Attempts(u8);

/// `map` validates only with debug assertions: it stays inline.
#[typekin::limit(domain = 1..=10, enforcement = lax, with = rt)]
pub(crate) struct LaxRetries(u8);

/// Failures are results: there is no panicking `map`.
#[typekin::limit(domain = 1..=10, panic_at = arithmetic, with = rt)]
pub(crate) struct CheckedRetries(u8);

/// The same as `Retries` without the runtime.
#[typekin::limit(domain = 1..=10)]
pub(crate) struct InlineRetries(u8);

pub(crate) fn is_nominal<T: Nominal>() {}

pub(crate) fn is_limit<T: Limit>() {}
