use core::time::Duration;

/// The documented shape: millis in a domain, Serde, text, every operation,
/// and friends.
#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    with = [serde, from_str, display, math_add, math_sub, math_mul, math_div],
    friend = [_(Duration) -> [Make, Rel], _(Secs) -> Make],
)]
pub(crate) struct Timeout(Duration);

/// Every count, in nanoseconds.
#[typekin::duration(unit = nanos)]
pub(crate) struct Nanos(Duration);

/// Every count, in microseconds.
#[typekin::duration(unit = micros)]
pub(crate) struct Micros(Duration);

/// Every count, in milliseconds.
#[typekin::duration(unit = millis)]
pub(crate) struct Millis(Duration);

/// Every count, in seconds.
#[typekin::duration(unit = secs)]
pub(crate) struct Secs(core::time::Duration);

/// Every count a `Duration` holds, in minutes.
#[typekin::duration(unit = mins)]
pub(crate) struct Mins(std::time::Duration);

/// Every count a `Duration` holds, in hours.
#[typekin::duration(unit = hours)]
pub(crate) struct Hours(Duration);

/// Hours bounded by a domain below what a `Duration` holds.
#[typekin::duration(unit = hours, domain = 1..=24)]
pub(crate) struct Shift(Duration);

/// `error = Name`, with `FromStr`.
#[typekin::duration(
    unit = millis,
    domain = 1..=300_000,
    error = DeadlineError,
    with = from_str,
)]
pub(crate) struct Deadline(Duration);

/// `error = Name` where only a fraction can be rejected.
#[typekin::duration(unit = secs, error = WholeSecsError)]
pub(crate) struct WholeSecs(Duration);

/// `error = Name` where only a count beyond `u64::MAX` can be rejected.
#[typekin::duration(unit = nanos, error = ExactError)]
pub(crate) struct Exact(Duration);

/// `noun` in the consumer's words.
#[typekin::duration(
    unit = secs,
    domain = 1..=86_400,
    noun = "expiry",
    error = ExpiryError,
    friend = _(Duration) -> Make,
)]
pub(crate) struct Expiry(Duration);

/// `message` in the consumer's words.
#[typekin::duration(
    unit = secs,
    domain = 1..=60,
    message = "a pause must be 1 to 60 seconds",
    error = PauseError,
)]
pub(crate) struct Pause(Duration);

/// Unbounded seconds with every operation, for overflow and division.
#[typekin::duration(
    unit = secs,
    with = [math_add, math_sub, math_mul, math_div],
)]
pub(crate) struct Elapsed(Duration);

/// Nothing is `const`.
#[typekin::duration(unit = secs, konst = none, domain = 1..)]
pub(crate) struct Lazy(Duration);

/// Const operators, `From`, and friend protocol.
#[typekin::duration(
    unit = millis,
    konst = nightly,
    domain = 1..=1000,
    with = math_add,
    friend = _(Duration) -> Make,
)]
pub(crate) struct Tick(Duration);

/// In place, without `hide_in`, with Serde: its module is declared beside
/// it.
#[typekin::duration(unit = secs, hide_in = none, with = serde)]
pub(crate) struct Visible(Duration);

/// The literal macro under another name; it publishes no domain
/// constants.
#[typekin::duration(
    unit = secs,
    domain = 1..=9,
    lit_name = digit_secs,
    without = domain_consts,
)]
pub(crate) struct DigitSecs(Duration);

/// A domain with a hole: `MIN` and `MAX` are its outer ends, and nothing
/// clamps into it.
#[typekin::duration(unit = secs, domain = 1..=10 | 20..=30)]
pub(crate) struct Gapped(Duration);

/// A plain `Duration` field in `Timeout`'s format, as
/// `#[serde(with = "timeout_serde")]` writes it.
#[derive(Debug, PartialEq)]
pub(crate) struct PlainTimeout(pub(crate) Duration);

impl serde::Serialize for PlainTimeout {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        return timeout_serde::serialize(&self.0, serializer);
    }
}

impl<'de> serde::Deserialize<'de> for PlainTimeout {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        return timeout_serde::deserialize(deserializer).map(Self);
    }
}

/// An `Option<Duration>` field in `Timeout`'s format, as
/// `#[serde(with = "timeout_serde::option")]` writes it.
#[derive(Debug, PartialEq)]
pub(crate) struct MaybeTimeout(pub(crate) Option<Duration>);

impl serde::Serialize for MaybeTimeout {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        return timeout_serde::option::serialize(&self.0, serializer);
    }
}

impl<'de> serde::Deserialize<'de> for MaybeTimeout {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        return timeout_serde::option::deserialize(deserializer).map(Self);
    }
}

/// A plain `Duration` field in `Visible`'s format.
#[derive(Debug, PartialEq)]
pub(crate) struct PlainVisible(pub(crate) Duration);

impl serde::Serialize for PlainVisible {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        return visible_serde::serialize(&self.0, serializer);
    }
}
