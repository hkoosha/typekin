use crate::*;

/// A friend operand carrying any raw value, zero included.
#[derive(Clone, Copy)]
pub(crate) struct RawOperand(pub(crate) u8);

pub(crate) fn raw_operand(it: RawOperand) -> u8 {
    return it.0;
}

/// Validated; nothing panics.
#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = 1..=100,
    friend = raw_operand(RawOperand) -> Math,
)]
pub(crate) struct Score(u8);

/// Unvalidated; nothing panics, so overflow is reported too.
#[typekin::integral(
    konst = none,
    overlay = checked,
    with = [core_wrapping, core_saturating],
)]
pub(crate) struct Tally(u8);

/// `sequential` panics on overflow itself, which `checked` reports.
#[typekin::integral(overlay = [sequential, checked], konst = none)]
pub(crate) struct Ticket(u8);

/// Wrapping arithmetic only has division by zero to report.
#[typekin::integral(overlay = [wrapping, checked], konst = none)]
pub(crate) struct Phase(u8);

/// `Phase` with `checked` named first: the order does not matter.
#[typekin::integral(overlay = [checked, wrapping], konst = none)]
pub(crate) struct Cycle(u8);

/// Signed, for `-MIN`.
#[typekin::integral(konst = none, overlay = checked)]
pub(crate) struct Lean(i8);

/// A `Within` source of `Whole`.
#[typekin::integral(konst = none, domain = 1..=50)]
pub(crate) struct Half(u8);

#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = 1..=100,
    friend = _(Half) -> Within,
)]
pub(crate) struct Whole(u8);

/// A reading that is no typekin type; it converts into a `Half`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HalfReading(pub(crate) u8);

impl From<HalfReading> for Half {
    fn from(it: HalfReading) -> Self {
        let clamped = it.0.clamp(1, 50);
        return Half::try_make(clamped).expect("clamped into 1..=50");
    }
}

/// A `via` friend keeps `of` under `checked`.
#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = 1..=100,
    friend = _(HalfReading) via Half -> Within,
)]
pub(crate) struct ViaWhole(u8);

/// The same friend without `via`: its `make` validates, so `of` becomes
/// `try_of`.
#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = 1..=100,
    friend = raw_reading(HalfReading) -> Make,
)]
pub(crate) struct CheckedWhole(u8);

pub(crate) const fn raw_reading(it: HalfReading) -> u8 {
    return it.0;
}

/// The downstream case: a sequential count whose maximum is a proven
/// `Within` friend, with `+ 1u32` reporting overflow.
#[typekin::integral(domain = 1..=32)]
pub(crate) struct MaxFailures(u32);

#[typekin::integral(
    overlay = [sequential, checked],
    friend = [_(MaxFailures) -> [Within, Rel], _(u32) -> Math],
)]
pub(crate) struct FailureCount(u32);

/// A primitive `Within` source, which typekin proves at expansion.
#[typekin::integral(overlay = checked, domain = ..=1000, friend = _(u8) -> Within)]
pub(crate) struct Widened(u32);

#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = 1..=100,
    produce = Self::doubled(_) -> u16,
)]
pub(crate) struct Produced(u8);

impl Produced {
    fn doubled(raw: u8) -> u16 {
        return u16::from(raw) * 2;
    }
}

#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = 1..=100,
    produce = u8,
)]
pub(crate) struct ProducedRaw(u8);

#[typekin::float(konst = none, overlay = checked, domain = 0.0..=1.0)]
pub(crate) struct Share(f64);

/// `+0.0` but not `-0.0`: an empty sum must be `Ok(+0.0)`.
#[typekin::float(
    konst = none,
    overlay = checked,
    domain = is_sign_positive & 0.0..=1.0,
)]
pub(crate) struct PositiveShare(f64);

/// Unvalidated: no forward returning `Self` can fail.
#[typekin::float(konst = none, overlay = checked)]
pub(crate) struct Drift(f64);

/// `signum` of every value is valid: `-1`, `0`, and `1` pass.
#[typekin::integral(konst = none, overlay = checked, domain = -1..=1)]
pub(crate) struct Sign(i8);

/// `signum` of a value may be invalid: neither `-1` nor `1` passes.
#[typekin::integral(
    konst = none,
    overlay = checked,
    domain = -10..=-2 | 2..=10,
)]
pub(crate) struct AwayFromZero(i8);

/// `signum` of every value is valid: `-1.0` and `1.0` pass.
#[typekin::float(konst = none, overlay = checked, domain = -1.0..=1.0)]
pub(crate) struct Tilt(f64);

/// No NaN passes, and without `Ord` the `min`, `max`, and `clamp` forwards
/// exist; they return an operand.
#[typekin::float(
    konst = none,
    overlay = checked,
    domain = 0.0..=1.0,
    without = ord,
)]
pub(crate) struct UnorderedShare(f64);

/// A NaN of either sign passes, so `min` and `max` of two NaNs are valid.
#[typekin::float(konst = none, overlay = checked, domain = !{0.5})]
pub(crate) struct NotHalf(f64);

/// Only `+NaN` passes: `min` and `max` of two NaNs may be `-NaN`.
#[typekin::float(konst = none, overlay = checked, domain = is_sign_positive)]
pub(crate) struct PositiveSign(f64);

#[typekin::integral(
    konst = nightly,
    without = external,
    overlay = checked,
    domain = 1..=100,
)]
pub(crate) struct ConstScore(u8);

pub(crate) const CONST_SCORE_SUM: Result<ConstScore, Option<u8>> = {
    let score = match ConstScore::try_make(40) {
        Ok(it) => it,
        Err(_) => panic!("40 is a score"),
    };
    score + score
};

/// Unvalidated: only overflow fails `next`.
#[typekin::integral(overlay = [counter, checked])]
pub(crate) struct Turn(u8);

/// Validated: `next` also fails past the domain.
#[typekin::integral(overlay = [counter, checked], domain = 1..=100)]
pub(crate) struct Lap(u8);

pub(crate) const LAP_SECOND: Result<Lap, Option<u8>> = Lap::FIRST.next();
