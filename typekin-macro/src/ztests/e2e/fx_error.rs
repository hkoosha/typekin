//! `error = Name`: the generated error enum and zero-sized errors, beside
//! the same types without it for today's signatures and sizes.

use crate::*;

pub(crate) const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

pub(crate) const fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && crate::every_byte(value, const |it| {
            it.is_ascii_lowercase() || it == b'-'
        });
}

/// The size of what `operation` returns, without running it.
pub(crate) fn size_of_output<T>(_operation: impl FnOnce() -> T) -> usize {
    return size_of::<T>();
}

// -----------------------------------------------------------------------------
// Validation only: `Invalid`

/// A domain, `FromStr`, and a primitive `Make` friend.
#[typekin::integral(
    domain = 200..=60000,
    friend = Make for u16,
    error = DelayError,
    with = core_overflowing,
)]
pub(crate) struct Delay(u32);

/// The same without `error`.
#[typekin::integral(
    domain = 200..=60000,
    friend = Make for u16,
    with = core_overflowing,
)]
pub(crate) struct PlainDelay(u32);

#[typekin::integral(domain = ..=9, error = DigitError)]
pub(crate) struct Digit(u8);

#[typekin::integral(domain = ..=9)]
pub(crate) struct PlainDigit(u8);

#[typekin::integral(domain = ..=9, error = WideDigitError)]
pub(crate) struct WideDigit(u64);

#[typekin::integral(domain = ..=9)]
pub(crate) struct PlainWideDigit(u64);

#[typekin::integral(domain = ..=9, error = HugeDigitError)]
pub(crate) struct HugeDigit(u128);

#[typekin::integral(domain = ..=9)]
pub(crate) struct PlainHugeDigit(u128);

#[typekin::ieee_float(domain = 0.0..=1.0, error = RatioError)]
pub(crate) struct Ratio(f64);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub(crate) struct PlainRatio(f64);

/// `NonZero` storage of each width.
#[typekin::integral(domain = 1..=9, error = Slot8Error)]
pub(crate) struct Slot8(u8);

#[typekin::integral(domain = 1..=9)]
pub(crate) struct PlainSlot8(u8);

#[typekin::integral(domain = 1..=9, error = Slot32Error)]
pub(crate) struct Slot32(u32);

#[typekin::integral(domain = 1..=9)]
pub(crate) struct PlainSlot32(u32);

#[typekin::integral(domain = 1..=9, error = Slot64Error)]
pub(crate) struct Slot64(u64);

#[typekin::integral(domain = 1..=9)]
pub(crate) struct PlainSlot64(u64);

#[typekin::integral(domain = 1..=9, error = Slot128Error)]
pub(crate) struct Slot128(u128);

#[typekin::integral(domain = 1..=9)]
pub(crate) struct PlainSlot128(u128);

/// A callback, generic.
#[typekin::integral(domain = self::is_even(_), error = TaggedError)]
pub(crate) struct Tagged<D>(u8);

// -----------------------------------------------------------------------------
// Under `checked`: `Arithmetic`

/// Validated: both variants.
#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    friend = Make for u16,
    error = GaugeError,
)]
pub(crate) struct Gauge(u32);

#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    friend = Make for u16,
)]
pub(crate) struct PlainGauge(u32);

/// A float fold passing the enum on.
#[typekin::ieee_float(
    konst = false,
    overlay = checked,
    domain = 0.0..=1.0,
    with = sum,
    error = PortionError,
)]
pub(crate) struct Portion(f64);

/// Unvalidated: `Arithmetic` only.
#[typekin::integral(konst = false, overlay = checked, error = CountError)]
pub(crate) struct Count(u32);

#[typekin::integral(konst = false, overlay = checked)]
pub(crate) struct PlainCount(u32);

#[typekin::integral(overlay = checked, domain = ..=100, error = Gauge8Error)]
pub(crate) struct Gauge8(u8);

#[typekin::integral(overlay = checked, domain = ..=100)]
pub(crate) struct PlainGauge8(u8);

#[typekin::integral(overlay = checked, domain = ..=100, error = Gauge64Error)]
pub(crate) struct Gauge64(u64);

#[typekin::integral(overlay = checked, domain = ..=100)]
pub(crate) struct PlainGauge64(u64);

#[typekin::integral(
    overlay = checked,
    domain = ..=100,
    error = Gauge128Error,
)]
pub(crate) struct Gauge128(u128);

#[typekin::integral(overlay = checked, domain = ..=100)]
pub(crate) struct PlainGauge128(u128);

/// `NonZero` storage under `checked`.
#[typekin::integral(overlay = checked, domain = 1..=100, error = StretchError)]
pub(crate) struct Stretch(u32);

#[typekin::integral(overlay = checked, domain = 1..=100)]
pub(crate) struct PlainStretch(u32);

/// Const operators passing the enum on.
#[typekin::integral(
    without = external,
    overlay = checked,
    domain = 1..=100,
    error = ConstScoreError,
)]
pub(crate) struct ConstScore(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_SCORE_SUM: Result<ConstScore, ConstScoreError> = {
    let score = match ConstScore::try_make(60) {
        Ok(it) => it,
        Err(_) => panic!("60 is a score"),
    };
    score + score
};

/// `produce` outputs.
#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    produce = Self::is_large(_) -> bool,
    error = LargeError,
)]
pub(crate) struct Large(u32);

impl Large {
    fn is_large(raw: u32) -> bool {
        return raw > 500;
    }
}

#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    produce = Self::is_large(_) -> bool,
)]
pub(crate) struct PlainLarge(u32);

impl PlainLarge {
    fn is_large(raw: u32) -> bool {
        return raw > 500;
    }
}

#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    produce = Self::widened(_) -> u64,
    error = WidenedError,
)]
pub(crate) struct Widened(u32);

impl Widened {
    fn widened(raw: u32) -> u64 {
        return u64::from(raw);
    }
}

#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    produce = Self::widened(_) -> u64,
)]
pub(crate) struct PlainWidened(u32);

impl PlainWidened {
    fn widened(raw: u32) -> u64 {
        return u64::from(raw);
    }
}

#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    produce = Self::successor(_) -> core::num::NonZeroU64,
    error = SuccessorError,
)]
pub(crate) struct Successor(u32);

impl Successor {
    fn successor(raw: u32) -> core::num::NonZeroU64 {
        return core::num::NonZeroU64::MIN.saturating_add(raw.into());
    }
}

#[typekin::integral(
    konst = false,
    overlay = checked,
    domain = ..=1000,
    produce = Self::successor(_) -> core::num::NonZeroU64,
)]
pub(crate) struct PlainSuccessor(u32);

impl PlainSuccessor {
    fn successor(raw: u32) -> core::num::NonZeroU64 {
        return core::num::NonZeroU64::MIN.saturating_add(raw.into());
    }
}

// -----------------------------------------------------------------------------
// Text, bitflag, packed

#[typekin::text(domain = self::is_slug(_), error = SlugError)]
pub(crate) struct Slug(String);

#[typekin::text(domain = self::is_slug(_))]
pub(crate) struct PlainSlug(String);

#[typekin::text(domain = {"tcp", "udp"}, error = ProtoError)]
pub(crate) struct Proto(String);

#[typekin::bitflag(repr = u8, integral = [domain = ..=3, error = PermError])]
pub(crate) enum Perm {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(repr = u8, integral = [domain = ..=3])]
pub(crate) enum PlainPerm {
    Read = 1,
    Write = 2,
}

#[typekin::packed(repr = u16, error = HeaderError)]
pub(crate) struct Header {
    #[bits(0..4)]
    pub(crate) digit: Digit,
    #[bit(8)]
    pub(crate) flag: bool,
}
