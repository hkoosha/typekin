use core::time::Duration;

/// A friend that can hold values outside `Level`'s domain.
pub(crate) struct Big(pub(crate) u16);

impl From<Big> for u16 {
    fn from(it: Big) -> u16 {
        return it.0;
    }
}

/// Primitive arithmetic over a domain, with a primitive friend: every
/// operator dispatches through the runtime's `{Op}Rhs`.
#[typekin::integral(
    domain = ..=1000,
    with = rt,
    friend = [_(u8) -> Math, _(Big) -> Make],
)]
pub(crate) struct Level(u16);

/// Signed: `Neg` and the shifts through the runtime's `Unary` and `Shift`.
#[typekin::integral(domain = -100..=100, with = rt)]
pub(crate) struct Offset(i16);

/// `Wrapping` storage: the runtime's `Wrapping` arithmetic.
#[typekin::wrapping(with = rt)]
pub(crate) struct Ring(u8);

/// Checked arithmetic: overflow panics with the overflow message.
#[typekin::sequential(domain = 1..=200, with = rt)]
pub(crate) struct Seq(u8);

/// Signed checked arithmetic: `MIN / -1` overflows.
#[typekin::sequential(with = rt)]
pub(crate) struct SignedSeq(i8);

/// Saturating at the domain's bounds, not the raw type's.
#[typekin::saturating(domain = 10..=90, with = rt)]
pub(crate) struct Clamp(u8);

/// Float arithmetic.
#[typekin::float(domain = 0.0..=1.0, with = rt)]
pub(crate) struct Share(f64);

/// Under `checked`, operators report through the runtime's `Reports`.
#[typekin::integral(domain = 1..=100, profile = checked, with = rt)]
pub(crate) struct Gauge(u8);

/// The same with a named error.
#[typekin::integral(
    domain = 1..=100,
    profile = checked,
    error = MeterError,
    with = rt,
)]
pub(crate) struct Meter(u8);

/// The raw result, unvalidated: `produce = P`.
#[typekin::integral(domain = 1..=100, produce = u8, with = rt)]
pub(crate) struct Mark(u8);

/// A callback's output: `produce = callback(_) -> Type`.
#[typekin::integral(
    domain = 1..=100,
    produce = Self::is_large(_) -> bool,
    with = rt,
)]
pub(crate) struct Score(u8);

impl Score {
    pub(crate) fn is_large(value: u8) -> bool {
        return value > 50;
    }
}

/// A `Within` friend: `of` builds without validation.
#[typekin::integral(domain = ..=2000, with = rt, friend = _(Level) -> Within)]
pub(crate) struct Wide(u16);

/// A `typekin` friend: `Make` skips what `Level`'s domain implies.
#[typekin::integral(
    domain = ..=500,
    with = rt,
    friend = typekin _(Level) -> Make,
)]
pub(crate) struct Half(u16);

pub(crate) struct Source(pub(crate) String);

impl Source {
    pub(crate) fn into_string(self) -> String {
        return self.0;
    }
}

/// A text friend through the runtime's `Make` and `TryMake`.
#[typekin::text(
    domain = {"draft", "published"},
    with = rt,
    friend = Source::into_string(Source) -> Make,
)]
pub(crate) struct Status(String);

/// A text whose `typekin` friend is implied by its source's domain.
#[typekin::text(
    domain = {"draft", "published", "archived"},
    with = rt,
    friend = typekin _(Status) -> Make,
)]
pub(crate) struct AnyStatus(String);

/// A duration's friends through the runtime's protocol.
#[typekin::duration(
    unit = millis,
    domain = 1..=60_000,
    with = rt,
    friend = _(Duration) -> [Make, Rel],
)]
pub(crate) struct Timeout(Duration);

/// A bitflag root whose `|` dispatches through the runtime's `Bit`.
#[typekin::bitflag(repr = u8, with = rt, friend = self(u8) -> Bit)]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}
