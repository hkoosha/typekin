//! Failure messages: one type per verdict shape and failure kind.

use core::sync::atomic::{
    AtomicU32,
    Ordering,
};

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

pub(crate) const fn is_name(value: &str) -> bool {
    return !value.is_empty()
        && every_byte(value, const |it| it.is_ascii_lowercase());
}

/// A domain verdict.
#[typekin::integral(domain = 200..=60000, with = core_saturating)]
pub(crate) struct IntervalMs(u32);

/// A callback verdict, each callback by its last segment.
#[typekin::integral(domain = crate::fx_messages::is_even(_) & self::is_small(_))]
pub(crate) struct EvenSmall(u8);

/// A domain and a callback.
#[typekin::integral(domain = ..=50 & self::is_even(_))]
pub(crate) struct EvenUpTo50(u8);

/// `sequential`'s checked arithmetic.
#[typekin::sequential]
pub(crate) struct Ticket(u8);

/// A default that validation rejects.
#[typekin::integral(domain = self::is_odd(_), with = default_or_panic)]
pub(crate) struct Odd(u8);

pub(crate) struct NameSource(pub(crate) String);

impl NameSource {
    pub(crate) const fn into_string(self) -> String {
        return self.0;
    }
}

/// Text with a callback and an untrusted friend.
#[typekin::text(
    domain = self::is_name(_),
    mapped = Make for NameSource::into_string(NameSource),
)]
pub(crate) struct Name(String);

/// Text with a literal set.
#[typekin::text(domain = {"tcp", "udp"})]
pub(crate) struct Proto(String);

/// A text default that validation rejects.
#[typekin::text(domain = self::is_name(_), with = default_or_panic)]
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
    friend = u8,
)]
pub(crate) struct RetryLimit(u8);

/// `message` replaces the ingress message; `noun` words the others.
#[typekin::integral(
    domain = 1..=10,
    noun = "retry limit",
    message = "retries must be 1 to 10",
    error = RetriesError,
    with = [serde, core_saturating],
    friend = u8,
)]
pub(crate) struct Retries(u8);

/// `message` alone: the other messages keep the type.
#[typekin::integral(
    domain = 1..=10,
    message = "attempts must be 1 to 10",
    friend = u8,
    with = core_saturating,
)]
pub(crate) struct Attempts(u8);

/// A float error's `Display`.
#[typekin::ieee_float(domain = 0.0..=1.0, noun = "share", error = ShareError)]
pub(crate) struct Share(f64);

pub(crate) const fn is_quiet(raw: u8) -> bool {
    return raw < 50;
}

/// A domain and a callback, for the Serde rejection's wording.
#[typekin::integral(
    domain = 1..=100 & self::is_quiet(_),
    with = serde,
)]
pub(crate) struct Volume(u8);

pub(crate) const fn user_name(value: &str) -> bool {
    return every_byte(value, const |it| it.is_ascii_alphanumeric());
}

pub(crate) const fn is_short(value: &str) -> bool {
    return value.len() <= 8;
}

pub(crate) struct UserSource(pub(crate) String);

impl UserSource {
    pub(crate) const fn into_string(self) -> String {
        return self.0;
    }
}

/// One function, with a generated error.
#[typekin::text(
    domain = self::user_name(_),
    error = UsernameError,
    mapped = Make for UserSource::into_string(UserSource),
    with = serde,
)]
pub(crate) struct Username(String);

/// Two functions, which the error tells apart.
#[typekin::text(
    domain = self::is_short(_) & self::user_name(_),
    error = ShortNameError,
)]
pub(crate) struct ShortName(String);

/// Two functions with `error = ()`.
#[typekin::text(domain = self::is_short(_) & self::user_name(_), with = serde)]
pub(crate) struct Login(String);

/// A function beside a constraint, under `noun`.
#[typekin::text(
    len = 1..,
    domain = self::user_name(_),
    noun = "user name",
    error = HandleError,
)]
pub(crate) struct Handle(String);

pub(crate) const fn has_prefix(raw: u32) -> bool {
    return raw / 100 == 3;
}

/// A set, a function of the module, and one of the type.
#[typekin::integral(
    domain = (100..=199 | 300..=399) & self::has_prefix(_) & Self::is_known(_),
    error = PhoneError,
)]
pub(crate) struct Phone(u32);

impl Phone {
    const fn is_known(raw: u32) -> bool {
        return raw != 333;
    }
}

/// The same rejections under `checked`, which adds a variant.
#[typekin::integral(
    overlay = checked,
    domain = ..=100 & self::is_quiet(_),
    noun = "level",
    error = LevelError,
)]
pub(crate) struct Level(u8);

static REFUSALS: AtomicU32 = AtomicU32::new(0);

/// Rejects 7 once, then never again.
pub(crate) fn refuses_once(raw: u32) -> bool {
    return raw != 7 || REFUSALS.fetch_add(1, Ordering::Relaxed) != 0;
}

#[typekin::integral(
    konst = false,
    domain = ..=9 & self::refuses_once(_),
    error = FickleError,
)]
pub(crate) struct Fickle(u32);

static PAIR_REFUSALS: AtomicU32 = AtomicU32::new(0);

/// Rejects 7 once, then never again.
pub(crate) fn refuses_first(raw: u32) -> bool {
    return raw != 7 || PAIR_REFUSALS.fetch_add(1, Ordering::Relaxed) != 0;
}

/// Always rejects 7, but never sees it while `refuses_first` does.
pub(crate) fn is_not_seven(raw: u32) -> bool {
    return raw != 7;
}

/// Two functions, the first of which changes its answer.
#[typekin::integral(
    konst = false,
    domain = ..=9 & self::refuses_first(_) & self::is_not_seven(_),
    error = FicklePairError,
)]
pub(crate) struct FicklePair(u32);

/// `Self` with a parameter, which the error does not have.
#[typekin::integral(domain = 1..=100 & Self::fits(_), error = SlotError)]
pub(crate) struct Slot<const LIMIT: u32>(u32);

impl<const LIMIT: u32> Slot<LIMIT> {
    const fn fits(raw: u32) -> bool {
        return raw < LIMIT;
    }
}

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

/// A fixed-overlay entry point takes `noun` too.
#[typekin::limit(domain = 1..=10, noun = "batch size", error = BatchSizeError)]
pub(crate) struct BatchSize(u8);
