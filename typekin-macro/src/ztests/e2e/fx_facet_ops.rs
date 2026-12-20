use core::marker::PhantomData;

/// A friend that can hold values outside `Level`'s domain.
pub(crate) struct Big(pub(crate) u16);

impl From<Big> for u16 {
    fn from(it: Big) -> u16 {
        return it.0;
    }
}

/// Primitive arithmetic over a domain, with a primitive friend: every
/// operator dispatches through the facet crate's `{Op}Rhs`.
#[typekin::integral(
    domain = ..=1000,
    with = external,
    friend = [_(u8) -> Math, _(Big) -> Make],
)]
pub(crate) struct Level(u16);

/// Signed: `Neg` and the shifts through the facet crate's `Unary` and `Shift`.
#[typekin::integral(domain = -100..=100, with = external)]
pub(crate) struct Offset(i16);

/// The `wrapping` overlay: the facet crate's `Wrapping` arithmetic.
#[typekin::wrapping(with = external)]
pub(crate) struct Ring(u8);

/// Checked arithmetic: overflow panics with the overflow message.
#[typekin::sequential(domain = 1..=200, with = external)]
pub(crate) struct Seq(u8);

/// Signed checked arithmetic: `MIN / -1` overflows.
#[typekin::sequential(with = external)]
pub(crate) struct SignedSeq(i8);

/// Saturating at the domain's bounds, not the raw type's.
#[typekin::saturating(domain = 10..=90, with = external)]
pub(crate) struct Clamp(u8);

/// Float arithmetic.
#[typekin::float(domain = 0.0..=1.0, with = external)]
pub(crate) struct Share(f64);

/// Under `checked`, operators report through the facet crate's `Reports`.
#[typekin::integral(domain = 1..=100, overlay = checked, with = external)]
pub(crate) struct Gauge(u8);

/// The same with a named error.
#[typekin::integral(
    domain = 1..=100,
    overlay = checked,
    error = MeterError,
    with = external,
)]
pub(crate) struct Meter(u8);

/// The raw result, unvalidated: `produce = P`.
#[typekin::integral(domain = 1..=100, produce = u8, with = external)]
pub(crate) struct Mark(u8);

/// A callback's output: `produce = callback(_) -> Type`.
#[typekin::integral(
    domain = 1..=100,
    produce = Self::is_large(_) -> bool,
    with = external,
)]
pub(crate) struct Score(u8);

impl Score {
    pub(crate) fn is_large(value: u8) -> bool {
        return value > 50;
    }
}

/// A `Within` friend: `of` builds without validation.
#[typekin::integral(domain = ..=2000, with = external, friend = _(Level) -> Within)]
pub(crate) struct Wide(u16);

/// A `typekin` friend: `Make` skips what `Level`'s domain implies.
#[typekin::integral(
    domain = ..=500,
    with = external,
    friend = typekin _(Level) -> Make,
)]
pub(crate) struct Half(u16);

pub(crate) struct Source(pub(crate) String);

impl Source {
    pub(crate) fn into_string(self) -> String {
        return self.0;
    }
}

/// A text friend through the facet crate's `Make` and `TryMake`.
#[typekin::text(
    domain = {"draft", "published"},
    with = external,
    friend = Source::into_string(Source) -> Make,
)]
pub(crate) struct Status(String);

/// A text whose `typekin` friend is implied by its source's domain.
#[typekin::text(
    domain = {"draft", "published", "archived"},
    with = external,
    friend = typekin _(Status) -> Make,
)]
pub(crate) struct AnyStatus(String);

/// A bitflag root whose `|` dispatches through the facet crate's `Bit`.
#[typekin::bitflag(repr = u8, with = external, friend = self(u8) -> Bit)]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}

pub(crate) trait Direction {}
pub(crate) struct Inbound;
impl Direction for Inbound {}

pub(crate) struct Step(pub(crate) Box<u32>);

fn step_raw(step: Step) -> u32 {
    return *step.0;
}

#[typekin::integral(with = external, friend = step_raw(Step) -> Math)]
pub(crate) struct SeqPoint<D: Direction>(u32);

pub(crate) struct Other<D: Direction>(
    pub(crate) u32,
    pub(crate) PhantomData<D>,
);

impl<D: Direction> core::ops::Sub<Other<D>> for SeqPoint<D> {
    type Output = i64;

    fn sub(
        self,
        rhs: Other<D>,
    ) -> i64 {
        return i64::from(self.raw()) - i64::from(rhs.0);
    }
}

impl<D: Direction> core::ops::SubAssign<Other<D>> for SeqPoint<D> {
    fn sub_assign(
        &mut self,
        rhs: Other<D>,
    ) {
        *self -= rhs.0;
    }
}

impl<D: Direction> core::ops::Add<Other<D>> for SeqPoint<D> {
    type Output = Self;

    fn add(
        self,
        rhs: Other<D>,
    ) -> Self {
        return self + rhs.0;
    }
}

#[typekin::integral(
    with = external,
    without = [self_math, assign],
    friend = _(Big) -> Bit,
)]
pub(crate) struct Selective(u16);

/// A checked sum stays a multiple of three; a wrapping sum need not.
#[typekin::integral(domain = mul(3), with = external)]
pub(crate) struct Triple(u8);
