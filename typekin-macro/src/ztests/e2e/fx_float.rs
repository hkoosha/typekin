use core::cmp::Ordering;
use core::marker::PhantomData;
use std::collections::BTreeSet;
use std::hash::{
    DefaultHasher,
    Hash,
    Hasher,
};

use crate::*;

#[typekin::float(konst = none, with = primitive_left)]
pub struct Meters(f64);

pub(crate) const METERS_TWO: Meters = Meters::make(2.0);

#[typekin::float(konst = none)]
pub struct Small(f32);

#[typekin::total_float]
pub(crate) struct Key64(f64);

#[typekin::total_float(konst = nightly, without = [external, core_float])]
pub(crate) struct Key32(pub f32);

#[typekin::total_float(domain = !is_nan, without = ord)]
pub(crate) struct NonNanKey<T>(f64);

#[typekin::float(konst = none, domain = 0.0..=1.0)]
pub struct Unit(f64);

#[typekin::normalized_float(konst = none, domain = 0.0..=1.0)]
pub struct NormalizedUnit(f64);

/// Symmetric: `Neg` skips validation, and its `-0.0` is still normalized.
#[typekin::normalized_float(konst = none, domain = -1.0..=1.0)]
pub struct NormalizedSigned(f64);

#[typekin::normalized_float(konst = none, overlay = point, produce = f64)]
pub struct NormalizedPosition(f64);

#[typekin::float(konst = none, domain = 1.0..)]
pub struct AtLeastOne(f64);

/// `+0.0` but not `-0.0`: an empty sum must be `+0.0`.
#[typekin::float(konst = none, domain = is_sign_positive & 0.0..)]
pub struct Tare(f64);

#[typekin::float(konst = none, domain = !{0.5})]
pub struct NotHalf(f64);

#[typekin::normalized_float(konst = stable_1_97)]
pub struct Stable(f64);

#[typekin::float(konst = none, domain = 0.0..=1.0, with = [display, serde])]
pub struct SerdeUnit(f64);

#[typekin::float(
    konst = none,
    friend = [
        _(f32) -> Rel,
        _(u32) -> Make,
        _(u64) -> Make,
    ],
)]
pub struct Friendly(f64);

#[typekin::point(
    konst = none,
    produce = f64,
)]
pub struct Instant(f64);

/// A finite point: the difference of two may overflow to infinity.
#[typekin::point(
    konst = none,
    domain = f64::MIN..=f64::MAX,
    produce = Self::into_difference(_) -> f64,
)]
pub struct FiniteReading(f64);

impl FiniteReading {
    fn into_difference(raw: f64) -> f64 {
        return raw;
    }
}

/// A finite point whose differences are its raw primitive.
#[typekin::point(
    domain = f64::MIN..=f64::MAX,
    error = SensorValueError,
    produce = f64,
    friend = _(f64) -> Rel,
    with = [serde, display],
)]
pub struct SensorValue(f64);

#[derive(Clone, Copy)]
pub struct Offset(pub(crate) f64);

pub(crate) fn offset_raw(offset: Offset) -> f64 {
    return offset.0;
}

#[typekin::point(
    konst = none,
    produce = f64,
    friend = offset_raw(Offset) -> Math,
)]
pub struct Position(f64);

#[typekin::float(
    konst = none,
    tree = FloatDirection {
        FloatIn,
    },
)]
pub struct TreeFloat(f64);

#[typekin::float(konst = none, domain = 0.0..)]
pub struct Tagged<T>(f64);

#[typekin::integral(konst = none)]
pub struct Steps(u32);

#[typekin::float(konst = none, friend = _(Steps) -> Make)]
pub struct Distance(f64);

pub struct Feet(pub(crate) f64);

pub(crate) const fn feet_to_meters(feet: Feet) -> f64 {
    return feet.0 * 0.3048;
}

#[typekin::float(konst = none, friend = feet_to_meters(Feet) -> Make)]
pub struct Converted(f64);

#[typekin::float(konst = none, math = std)]
pub struct StdMath(f64);

#[typekin::float(konst = none, domain = -1.0..0.5)]
pub struct Lopsided(f64);

#[typekin::float(konst = none, domain = 0.0..)]
pub struct NonNegative(f64);

#[typekin::float(konst = none, domain = -1.0..=1.0)]
pub struct Signed(f64);

pub(crate) const fn is_not_one(value: f64) -> bool {
    return value != 1.0;
}

#[typekin::float(
    konst = none,
    domain = 0.0..=2.0 & self::is_not_one(_),
)]
pub struct Checked(f64);

#[typekin::float(konst = none, domain = 1.0e-40..=1.0)]
pub struct Tiny(f32);

#[typekin::float(konst = none, domain = 0.0..=1.0)]
pub struct ExposedUnit(pub f64);

/// A symmetric domain, so `-x` of a valid value is valid.
#[typekin::float(konst = none, domain = -1.0..=1.0)]
pub struct ExposedSigned(pub f64);

#[typekin::float(konst = none, domain = 0.0..1.0)]
pub struct HalfOpen(f64);

#[typekin::float(konst = none, domain = ..1.5)]
pub struct BelowOneAndAHalf(f64);

#[typekin::float(konst = none, domain = ..=1.5)]
pub struct UpToOneAndAHalf(f64);

#[typekin::float(konst = none, domain = 0.0..1.0 | 10.0..)]
pub struct SplitRange(f64);

#[typekin::float(konst = none, domain = (0.0..1.0 | 10.0..) & !{0.5})]
pub struct Grouped(f64);

#[typekin::float(konst = none, domain = ..f64::MAX)]
pub struct BelowMax(f64);

#[typekin::float(konst = none, domain = 0.0..=f64::INFINITY)]
pub struct UpToInfinity(f64);

#[typekin::float(konst = none, domain = 0.0..std::f64::consts::TAU)]
pub struct Angle(f64);

#[typekin::float(konst = none, domain = is_finite)]
pub struct Finite(f64);

#[typekin::float(konst = none, domain = ..=0.1)]
pub struct TenthOrLess(f32);

#[typekin::float(konst = none, domain = mul(0.25))]
pub struct Quarters(f64);

#[typekin::float(
    konst = none,
    math = std,
    domain = sqrt in ..=2.0,
)]
pub struct RootAtMostTwo(f64);

#[typekin::float(konst = none, domain = ..0.0 | 1.0..)]
pub struct OutsideUnit(f64);

#[typekin::float(konst = none, domain = !(..5.0))]
pub struct NotBelowFive(f64);

pub(crate) fn is_not_two(value: f64) -> bool {
    return value != 2.0;
}

#[typekin::float(konst = none, domain = self::is_not_two(_))]
pub struct CallbackOnly(f64);

#[typekin::normalized_float(konst = none, without = ord)]
pub struct Unordered(f64);

#[typekin::float(konst = none, without = bit_access)]
pub struct WithoutBitAccess(f64);

#[typekin::float(konst = none, math = core)]
pub struct CoreMath(f64);

#[typekin::float(konst = none, math = std, without = float_math)]
pub struct StdWithoutFloatMath(f64);

#[typekin::point(with = nightly)]
pub struct NightlyPoint(f64);

#[typekin::float(konst = none, without = core_float)]
pub struct ZeroSignum(f64);

impl ZeroSignum {
    /// `0.0` for either zero, unlike `f64::signum`.
    pub fn signum(self) -> Self {
        let raw = self.raw();
        return match raw == 0.0 {
            true => Self::make(0.0),
            false => Self::make(raw.signum()),
        };
    }
}

#[typekin::float(konst = none, overlay = int)]
pub struct IntOverlay(f64);

#[typekin::float(konst = none, overlay = point)]
pub struct PointOverlay(f64);

#[derive(Clone, Copy)]
pub struct Boost(pub(crate) f64);

pub(crate) fn boost_raw(boost: Boost) -> f64 {
    return boost.0;
}

#[typekin::float(konst = none, friend = boost_raw(Boost) -> Math)]
pub struct Boosted(f64);

pub struct Reading(pub(crate) f64);

pub(crate) fn reading_raw(reading: Reading) -> f64 {
    return reading.0;
}

#[typekin::friends(
    relation = f64,
    scope = gauge_protocol,
    friend = reading_raw(Reading) -> Make,
)]
pub struct Gauge {
    level: f64,
}

impl Gauge {
    pub fn of_parts(level: f64) -> Self {
        return Self { level };
    }

    pub(crate) fn level(&self) -> f64 {
        return self.level;
    }
}

#[typekin::integral(konst = none)]
pub struct Short(u16);

#[typekin::integral(konst = none)]
pub struct SignedShort(i16);

#[typekin::integral(konst = none)]
pub struct SignedCount(i32);

#[typekin::integral(konst = none)]
pub struct Large(u64);

#[typekin::integral(konst = none)]
pub struct SignedLarge(i64);

#[typekin::integral(konst = none)]
pub struct Pointer(usize);

#[typekin::integral(konst = none, overlay = point)]
pub struct Tick(i32);

#[typekin::integral(konst = none, with = fmt_exp_lower)]
pub struct Scientific(u32);

pub(crate) const STABLE: Stable = match Stable::try_make(1.5) {
    Ok(it) => it,
    Err(_) => panic!("1.5 is not NaN"),
};

pub(crate) fn stable(value: f64) -> Stable {
    return Stable::try_make(value).unwrap();
}

pub(crate) fn hash_of<T: Hash>(value: T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    return hasher.finish();
}

/// `#[derive(Default)]` below the attribute: typekin generates it.
#[typekin::float(domain = 0.0..=1.0)]
#[derive(Default)]
pub(crate) struct DefaultRatio(f64);

pub(crate) const fn is_non_negative(value: f32) -> bool {
    return value >= 0.0;
}

/// A callback admitting `0.0`: `Default` validates it at runtime.
#[typekin::float(domain = self::is_non_negative(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicLength(f32);

pub(crate) const fn is_positive(value: f32) -> bool {
    return value > 0.0;
}

/// A callback rejecting `0.0`: `Default` panics.
#[typekin::float(domain = self::is_positive(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicScale(f32);

/// `konst = nightly`: a `const impl Default`.
#[typekin::float(domain = 0.0..=1.0, konst = nightly, without = external)]
#[derive(Default)]
pub(crate) struct ConstDefaultRatio(f64);

pub(crate) const CONST_DEFAULT_RATIO: ConstDefaultRatio =
    ConstDefaultRatio::default();

#[typekin::float(domain = 0.0..1.0, without = external)]
pub(crate) struct Sample(f32);

pub(crate) struct Packet(pub(crate) Sample);

impl From<Packet> for Sample {
    fn from(packet: Packet) -> Self {
        return packet.0;
    }
}

/// An unvouched, hand-written source can lie about membership, but must
/// never let either proof path construct an invalid target.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Report(pub(crate) f32);

impl Report {
    pub(crate) const fn raw(self) -> f32 {
        return self.0;
    }
}

impl typekin::proof::FloatKin for Report {
    const DOMAIN: typekin::proof::FloatDomain<Self> =
        typekin::proof::FloatDomain::new(typekin::proof::FloatKind::F32)
            .with_form(
                match <Sample as typekin::proof::FloatKin>::DOMAIN.form() {
                    Ok(form) => form,
                    Err(_) => panic!("a range has a form"),
                },
            );
}

/// Above 2^24 the even values still widen exactly through 2^25.
#[typekin::integral(
    domain = 16777216..=33554432 & mul(2),
    unsafe_code = allow,
)]
pub(crate) struct EvenTicks(u32);

#[typekin::float(
    with = external,
    domain = 0.0..=33554432.0,
    friend = [
        _(Sample) -> Within,
        _(EvenTicks) -> Within,
        _(u16) -> Within,
    ],
)]
pub(crate) struct Reading32(f32);

#[typekin::float(
    without = external,
    unsafe_code = deny,
    domain = 0.0..=1.0,
    friend = [_(Packet) via Sample -> Within, _(Report) -> Within],
)]
pub(crate) struct Reading64(f64);

#[typekin::float(
    without = external,
    konst = nightly,
    friend = [_(f32) -> Within, _(Small) -> Within, _(i32) -> Within],
)]
pub(crate) struct WideSample(f64);

#[typekin::integral(domain = 0..=10)]
pub(crate) struct Digit(i8);

#[typekin::float(
    overlay = checked,
    domain = 0.0..=255.0 & self::is_non_negative(_),
    friend = [_(u8) -> Within, _(Digit) -> Within],
)]
pub(crate) struct ByteValue(f32);

pub(crate) fn not_quarter(value: f64) -> bool {
    assert!(value != 0.5, "a rejected conjunct reached the callback");
    return value != 0.25;
}

#[typekin::float(
    konst = none,
    overlay = checked,
    with = external,
    domain = 0.0..=1.0 & !{0.5} & mul(0.125) & self::not_quarter(_),
    friend = [
        typekin _(Packet) via Sample -> Make,
        typekin _(Report) -> Make,
    ],
)]
pub(crate) struct Selected(f64);

#[typekin::float(
    domain = 0.0..=65535.0 & !{4.0},
    friend = typekin _(Short) -> Math,
)]
pub(crate) struct Measured<T>(f32);
