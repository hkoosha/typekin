//! Failure messages: one type per verdict shape and failure kind.

use crate::*;

pub(crate) const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

pub(crate) const fn is_small(raw: u8) -> bool {
    return raw < 100;
}

pub(crate) const fn is_odd(raw: u8) -> bool {
    return raw % 2 == 1;
}

pub(crate) fn is_name(value: &str) -> bool {
    return !value.is_empty()
        && value.bytes().all(|it| it.is_ascii_lowercase());
}

/// A domain verdict.
#[typekin::integral(domain = 200..=60000)]
pub(crate) struct IntervalMs(u32);

/// A callback verdict, each callback by its last segment.
#[typekin::integral(valid = [crate::fx_messages::is_even, is_small])]
pub(crate) struct EvenSmall(u8);

/// A domain and a callback.
#[typekin::integral(domain = ..=50, valid = is_even)]
pub(crate) struct EvenUpTo50(u8);

/// `sequential`'s checked arithmetic.
#[typekin::sequential]
pub(crate) struct Ticket(u8);

/// `NonZero` storage, reachable with zero only without validation.
#[typekin::integral(domain = 1..=100, with = with_blind_trust)]
pub(crate) struct Percent(u8);

pub(crate) fn percent_blind_trust(raw: u8) -> Percent {
    return Percent::_blind_trust(raw);
}

/// A default that validation rejects.
#[typekin::integral(valid = is_odd, with = default_or_panic)]
pub(crate) struct Odd(u8);

pub(crate) struct NameSource(pub(crate) String);

impl NameSource {
    pub(crate) fn into_string(self) -> String {
        return self.0;
    }
}

/// Text with a callback and an untrusted friend.
#[typekin::text(
    valid = is_name,
    friend = NameSource::into_string(NameSource) -> Make,
)]
pub(crate) struct Name(String);

/// Text with a literal set.
#[typekin::text(domain = {"tcp", "udp"})]
pub(crate) struct Proto(String);

/// A text default that validation rejects.
#[typekin::text(valid = is_name, with = default_or_panic)]
pub(crate) struct Word(String);

/// A bitflag value type with a nested domain.
#[typekin::bitflag(integral = [domain = ..=3])]
#[repr(u8)]
pub(crate) enum Perm {
    Read = 1,
    Write = 2,
}
