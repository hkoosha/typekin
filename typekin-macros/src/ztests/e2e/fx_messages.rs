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
#[typekin::integral(domain = 200..=60000, with = core_saturating)]
pub(crate) struct IntervalMs(u32);

/// A callback verdict, each callback by its last segment.
#[typekin::integral(valid = [crate::fx_messages::is_even, is_small])]
pub(crate) struct EvenSmall(u8);

/// A domain and a callback.
#[typekin::integral(domain = ..=50, valid = is_even, without = domain_consts)]
pub(crate) struct EvenUpTo50(u8);

/// `sequential`'s checked arithmetic.
#[typekin::sequential]
pub(crate) struct Ticket(u8);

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
#[typekin::bitflag(repr = u8, integral = [domain = ..=3])]
pub(crate) enum Perm {
    Read = 1,
    Write = 2,
}

/// The message `f` panicked with.
pub(crate) fn panic_message(
    f: impl FnOnce() + std::panic::UnwindSafe
) -> String {
    let panic = std::panic::catch_unwind(f).unwrap_err();
    return match panic.downcast_ref::<&str>() {
        Some(message) => message.to_string(),
        None => panic.downcast_ref::<String>().unwrap().clone(),
    };
}

/// `noun` in the consumer's words.
#[typekin::integral(
    domain = 1..=10,
    noun = "retry limit",
    error = RetryLimitError,
    with = [serde, core_saturating],
    friend = self(u8),
)]
pub(crate) struct RetryLimit(u8);

/// `message` replaces the ingress message; `noun` words the others.
#[typekin::integral(
    domain = 1..=10,
    noun = "retry limit",
    message = "retries must be 1 to 10",
    error = RetriesError,
    with = [serde, core_saturating],
    friend = self(u8),
)]
pub(crate) struct Retries(u8);

/// `message` alone: the other messages keep the type.
#[typekin::integral(
    domain = 1..=10,
    message = "attempts must be 1 to 10",
    friend = self(u8),
    with = core_saturating,
)]
pub(crate) struct Attempts(u8);

/// A float error's `Display`.
#[typekin::float(domain = 0.0..=1.0, noun = "share", error = ShareError)]
pub(crate) struct Share(f64);

pub(crate) const fn is_quiet(raw: u8) -> bool {
    return raw < 50;
}

/// A domain and a callback, for the Serde rejection's wording.
#[typekin::integral(
    domain = 1..=100,
    valid = is_quiet,
    with = serde,
    without = domain_consts,
)]
pub(crate) struct Volume(u8);

/// The rejection of `user_name`: the offending character.
#[derive(Debug, PartialEq)]
pub(crate) struct NameReason(pub(crate) char);

impl core::fmt::Display for NameReason {
    fn fmt(
        &self,
        formatter: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        return write!(formatter, "contains {}, which is not allowed", self.0);
    }
}

pub(crate) fn user_name(value: &str) -> Result<(), NameReason> {
    return match value.chars().find(|it| !it.is_ascii_alphanumeric()) {
        Some(character) => Err(NameReason(character)),
        None => Ok(()),
    };
}

pub(crate) fn is_short(value: &str) -> bool {
    return value.len() <= 8;
}

pub(crate) struct UserSource(pub(crate) String);

impl UserSource {
    pub(crate) fn into_string(self) -> String {
        return self.0;
    }
}

/// A callback that names its reason, with a generated error.
#[typekin::text(
    valid = user_name -> NameReason,
    error = UsernameError,
    friend = UserSource::into_string(UserSource) -> Make,
    with = serde,
)]
pub(crate) struct Username(String);

/// A reason callback beside a `bool` one.
#[typekin::text(
    valid = [is_short, user_name -> NameReason],
    error = ShortNameError,
)]
pub(crate) struct ShortName(String);

/// A reason callback with `error = ()`.
#[typekin::text(valid = user_name -> NameReason, with = serde)]
pub(crate) struct Login(String);

/// A reason callback under `noun`.
#[typekin::text(
    valid = user_name -> NameReason,
    noun = "user name",
    error = HandleError,
)]
pub(crate) struct Handle(String);

/// Members holding a quote, a comma, braces, and a backslash (a raw
/// string).
#[typekin::text(domain = {"say \"hi\", {x}", r"a\b"}, error = PhraseError)]
pub(crate) struct Phrase(String);

/// The bitflag root's `noun`, which the value type takes.
#[typekin::bitflag(repr = u8, noun = "access", integral = [domain = ..=3, error = AccessError])]
pub(crate) enum Access {
    Read = 1,
    Write = 2,
}

/// Packed's `noun`.
#[typekin::packed(repr = u8, noun = "header", error = TagError)]
pub(crate) struct Tag {
    #[bit(0)]
    pub(crate) flag: bool,
}

/// A fixed-profile entry point takes `noun` too.
#[typekin::limit(domain = 1..=10, noun = "batch size", error = BatchSizeError)]
pub(crate) struct BatchSize(u8);
