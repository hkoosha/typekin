use core::cmp::Ordering;
use core::marker::PhantomData;
use std::collections::BTreeSet;
use std::hash::{
    DefaultHasher,
    Hash,
    Hasher,
};

use crate::*;

#[typekin::ieee_float(konst = false, with = primitive_left)]
pub struct Meters(f64);

pub(crate) const METERS_TWO: Meters = Meters::make(2.0);

#[typekin::ieee_float(konst = false)]
pub struct Small(f32);

#[typekin::total_float]
pub(crate) struct Key64(f64);

#[typekin::total_float(without = [external, core_float])]
pub(crate) struct Key32(pub f32);

#[typekin::total_float(domain = !is_nan, without = ord)]
pub(crate) struct NonNanKey<T>(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..=1.0)]
pub struct Unit(f64);

#[typekin::normalized_float(konst = false, domain = 0.0..=1.0)]
pub struct NormalizedUnit(f64);

/// Symmetric: `Neg` skips validation, and its `-0.0` is still normalized.
#[typekin::normalized_float(konst = false, domain = -1.0..=1.0)]
pub struct NormalizedSigned(f64);

#[typekin::normalized_float(konst = false, overlay = point, produce = f64)]
pub struct NormalizedPosition(f64);

#[typekin::ieee_float(konst = false, domain = 1.0..)]
pub struct AtLeastOne(f64);

/// `+0.0` but not `-0.0`: an empty sum must be `+0.0`.
#[typekin::ieee_float(
    konst = false,
    domain = is_sign_positive & 0.0..,
    friend = Within for NormalizedUnit,
)]
pub struct Tare(f64);

#[typekin::ieee_float(konst = false, domain = !{0.5})]
pub struct NotHalf(f64);

#[typekin::normalized_float]
pub struct Normalized(f64);

pub(crate) const fn has_negative_sign(value: f64) -> bool {
    return value.is_sign_negative();
}

pub(crate) const fn has_positive_sign(value: f64) -> bool {
    return value.is_sign_positive();
}

/// A function that would accept only the zero that is never stored.
#[typekin::normalized_float(
    domain = self::has_negative_sign(_),
    error = NegativeSignError,
)]
pub(crate) struct NegativeSign(f64);

/// A function that accepts only the zero that is stored.
#[typekin::normalized_float(domain = self::has_positive_sign(_))]
pub(crate) struct PositiveSign(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..=1.0, with = [display, serde])]
pub struct SerdeUnit(f64);

#[typekin::ieee_float(
    konst = false,
    friend = [
        Rel for f32,
        Make for u32,
        Make for u64,
    ],
)]
pub struct Friendly(f64);

#[typekin::point(
    konst = false,
    produce = f64,
)]
pub struct Instant(f64);

/// A finite point: the difference of two may overflow to infinity.
#[typekin::point(
    konst = false,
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
    friend = Rel for f64,
    with = [serde, display],
)]
pub struct SensorValue(f64);

#[derive(Clone, Copy)]
pub struct Offset(pub(crate) f64);

pub(crate) fn offset_raw(offset: Offset) -> f64 {
    return offset.0;
}

#[typekin::point(
    konst = false,
    produce = f64,
    mapped = Math for offset_raw(Offset),
)]
pub struct Position(f64);

#[typekin::ieee_float(
    konst = false,
    tree = FloatDirection {
        FloatIn,
    },
)]
pub struct TreeFloat(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..)]
pub struct Tagged<T>(f64);

#[typekin::integral(konst = false)]
pub struct Steps(u32);

#[typekin::ieee_float(konst = false, friend = Make for Steps)]
pub struct Distance(f64);

pub struct Feet(pub(crate) f64);

pub(crate) const fn feet_to_meters(feet: Feet) -> f64 {
    return feet.0 * 0.3048;
}

#[typekin::ieee_float(konst = false, mapped = Make for feet_to_meters(Feet))]
pub struct Converted(f64);

#[typekin::ieee_float(konst = false, math = std)]
pub struct StdMath(f64);

#[typekin::ieee_float(konst = false, domain = -1.0..0.5)]
pub struct Lopsided(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..)]
pub struct NonNegative(f64);

#[typekin::ieee_float(konst = false, domain = -1.0..=1.0)]
pub struct Signed(f64);

pub(crate) const fn is_not_one(value: f64) -> bool {
    return value != 1.0;
}

#[typekin::ieee_float(
    konst = false,
    domain = 0.0..=2.0 & self::is_not_one(_),
)]
pub struct Checked(f64);

#[typekin::ieee_float(konst = false, domain = 1.0e-40..=1.0)]
pub struct Tiny(f32);

#[typekin::ieee_float(konst = false, domain = 0.0..=1.0)]
pub struct ExposedUnit(pub f64);

/// A symmetric domain, so `-x` of a valid value is valid.
#[typekin::ieee_float(konst = false, domain = -1.0..=1.0)]
pub struct ExposedSigned(pub f64);

#[typekin::ieee_float(konst = false, domain = 0.0..1.0)]
pub struct HalfOpen(f64);

#[typekin::ieee_float(konst = false, domain = ..1.5)]
pub struct BelowOneAndAHalf(f64);

#[typekin::ieee_float(konst = false, domain = ..=1.5)]
pub struct UpToOneAndAHalf(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..1.0 | 10.0..)]
pub struct SplitRange(f64);

#[typekin::ieee_float(konst = false, domain = (0.0..1.0 | 10.0..) & !{0.5})]
pub struct Grouped(f64);

#[typekin::ieee_float(konst = false, domain = ..f64::MAX)]
pub struct BelowMax(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..=f64::INFINITY)]
pub struct UpToInfinity(f64);

#[typekin::ieee_float(konst = false, domain = 0.0..std::f64::consts::TAU)]
pub struct Angle(f64);

#[typekin::ieee_float(konst = false, domain = is_finite)]
pub struct Finite(f64);

#[typekin::ieee_float(konst = false, domain = ..=0.1)]
pub struct TenthOrLess(f32);

#[typekin::ieee_float(konst = false, domain = mul(0.25))]
pub struct Quarters(f64);

#[typekin::ieee_float(
    konst = false,
    math = std,
    domain = sqrt in ..=2.0,
)]
pub struct RootAtMostTwo(f64);

#[typekin::ieee_float(konst = false, domain = ..0.0 | 1.0..)]
pub struct OutsideUnit(f64);

#[typekin::ieee_float(konst = false, domain = !(..5.0))]
pub struct NotBelowFive(f64);

pub(crate) fn is_not_two(value: f64) -> bool {
    return value != 2.0;
}

#[typekin::ieee_float(konst = false, domain = self::is_not_two(_))]
pub struct CallbackOnly(f64);

#[typekin::normalized_float(konst = false, without = ord)]
pub struct Unordered(f64);

#[typekin::ieee_float(konst = false, without = bit_access)]
pub struct WithoutBitAccess(f64);

#[cfg(feature = "nightly")]
#[typekin::ieee_float(konst = false, math = core)]
pub struct CoreMath(f64);

/// The domain calls `::core::f64::math::sqrt`.
#[cfg(feature = "nightly")]
#[typekin::ieee_float(konst = false, math = core, domain = sqrt in ..=2.0)]
pub struct CoreRootAtMostTwo(f64);

/// `CoreMath` without the facet crate.
#[cfg(feature = "nightly")]
#[typekin::ieee_float(konst = false, math = core, without = external)]
pub struct InlineCoreMath(f64);

#[typekin::ieee_float(konst = false, math = std, without = float_math)]
pub struct StdWithoutFloatMath(f64);

#[cfg(feature = "nightly")]
#[typekin::point(math = core)]
pub struct CoreMathPoint(f64);

#[typekin::ieee_float(konst = false, without = core_float)]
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

#[typekin::ieee_float(konst = false, overlay = int)]
pub struct IntOverlay(f64);

#[typekin::ieee_float(konst = false, overlay = point)]
pub struct PointOverlay(f64);

#[derive(Clone, Copy)]
pub struct Boost(pub(crate) f64);

pub(crate) fn boost_raw(boost: Boost) -> f64 {
    return boost.0;
}

#[typekin::ieee_float(konst = false, mapped = Math for boost_raw(Boost))]
pub struct Boosted(f64);

pub struct Reading(pub(crate) f64);

pub(crate) fn reading_raw(reading: Reading) -> f64 {
    return reading.0;
}

#[typekin::friend(
    relation = f64,
    scope = gauge_protocol,
    mapped = Make for reading_raw(Reading),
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

#[typekin::integral(konst = false)]
pub struct Short(u16);

#[typekin::integral(konst = false)]
pub struct SignedShort(i16);

#[typekin::integral(konst = false)]
pub struct SignedCount(i32);

#[typekin::integral(konst = false)]
pub struct Large(u64);

#[typekin::integral(konst = false)]
pub struct SignedLarge(i64);

#[typekin::integral(konst = false)]
pub struct Pointer(usize);

#[typekin::integral(konst = false, overlay = point)]
pub struct Tick(i32);

#[typekin::integral(konst = false, with = fmt_exp_lower)]
pub struct Scientific(u32);

pub(crate) const NORMALIZED: Normalized = match Normalized::try_make(1.5) {
    Ok(it) => it,
    Err(_) => panic!("1.5 is not NaN"),
};

pub(crate) fn normalized(value: f64) -> Normalized {
    return Normalized::try_make(value).unwrap();
}

pub(crate) fn hash_of<T: Hash>(value: T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    return hasher.finish();
}

/// `#[derive(Default)]` below the attribute: typekin generates it.
#[typekin::ieee_float(domain = 0.0..=1.0)]
#[derive(Default)]
pub(crate) struct DefaultRatio(f64);

pub(crate) const fn is_non_negative(value: f32) -> bool {
    return value >= 0.0;
}

/// A callback admitting `0.0`: `Default` validates it at runtime.
#[typekin::ieee_float(domain = self::is_non_negative(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicLength(f32);

pub(crate) const fn is_positive(value: f32) -> bool {
    return value > 0.0;
}

/// A callback rejecting `0.0`: `Default` panics.
#[typekin::ieee_float(domain = self::is_positive(_), with = default_or_panic)]
pub(crate) struct DefaultOrPanicScale(f32);

/// With the feature `nightly`, a `const impl Default`.
#[typekin::ieee_float(domain = 0.0..=1.0, without = external)]
#[derive(Default)]
pub(crate) struct ConstDefaultRatio(f64);

#[cfg(feature = "nightly")]
pub(crate) const CONST_DEFAULT_RATIO: ConstDefaultRatio =
    ConstDefaultRatio::default();

#[typekin::ieee_float(
    domain = 0.0..1.0,
    without = external,
)]
pub(crate) struct Sample(f32);

/// Above 2^24 the even values still widen exactly through 2^25.
#[typekin::integral(
    domain = 16777216..=33554432 & mul(2),
)]
pub(crate) struct EvenTicks(u32);

#[typekin::ieee_float(
    with = external,
    overlay = unsafe,
    domain = 0.0..=33554432.0,
    friend = [
        Within for Sample,
        Within for EvenTicks,
        Within for u16,
    ],
)]
pub(crate) struct Reading32(f32);

#[typekin::ieee_float(
    without = external,
    domain = 0.0..=1.0,
    friend = Within for Sample,
)]
pub(crate) struct Reading64(f64);

#[typekin::ieee_float(
    without = external,
    friend = [Within for f32, Within for Small, Within for i32],
)]
pub(crate) struct WideSample(f64);

#[typekin::integral(domain = 0..=10)]
pub(crate) struct Digit(i8);

#[typekin::ieee_float(
    overlay = checked,
    domain = 0.0..=255.0 & self::is_non_negative(_),
    friend = [Within for u8, Within for Digit],
)]
pub(crate) struct ByteValue(f32);
