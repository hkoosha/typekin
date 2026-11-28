//! `error = Name`: the generated error enum and zero-sized errors, beside
//! the same types without it for today's signatures and sizes.

use crate::*;

pub(crate) const fn is_even(raw: u8) -> bool {
    return raw % 2 == 0;
}

pub(crate) fn is_slug(value: &str) -> bool {
    return !value.is_empty()
        && value
            .bytes()
            .all(|it| it.is_ascii_lowercase() || it == b'-');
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
    friend = _(u16) -> Make,
    error = DelayError,
)]
pub(crate) struct Delay(u32);

/// The same without `error`.
#[typekin::integral(domain = 200..=60000, friend = _(u16) -> Make)]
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

#[typekin::float(domain = 0.0..=1.0, error = RatioError)]
pub(crate) struct Ratio(f64);

#[typekin::float(domain = 0.0..=1.0)]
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
#[typekin::integral(valid = is_even, error = TaggedError)]
pub(crate) struct Tagged<D>(u8);

/// Declared in place.
#[typekin::integral(hide_in = none, domain = ..=9, error = InPlaceError)]
pub(crate) struct InPlace(u8);

// -----------------------------------------------------------------------------
// Below `panic_at = anything`: `Arithmetic`

/// Validated: both variants.
#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    friend = _(u16) -> Make,
    error = GaugeError,
)]
pub(crate) struct Gauge(u32);

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    friend = _(u16) -> Make,
)]
pub(crate) struct PlainGauge(u32);

/// A float fold passing the enum on.
#[typekin::float(
    konst = none,
    panic_at = nothing,
    domain = 0.0..=1.0,
    with = sum,
    error = PortionError,
)]
pub(crate) struct Portion(f64);

/// Unvalidated: `Arithmetic` only.
#[typekin::integral(konst = none, panic_at = nothing, error = CountError)]
pub(crate) struct Count(u32);

#[typekin::integral(konst = none, panic_at = nothing)]
pub(crate) struct PlainCount(u32);

#[typekin::integral(panic_at = nothing, domain = ..=100, error = Gauge8Error)]
pub(crate) struct Gauge8(u8);

#[typekin::integral(panic_at = nothing, domain = ..=100)]
pub(crate) struct PlainGauge8(u8);

#[typekin::integral(panic_at = nothing, domain = ..=100, error = Gauge64Error)]
pub(crate) struct Gauge64(u64);

#[typekin::integral(panic_at = nothing, domain = ..=100)]
pub(crate) struct PlainGauge64(u64);

#[typekin::integral(
    panic_at = nothing,
    domain = ..=100,
    error = Gauge128Error,
)]
pub(crate) struct Gauge128(u128);

#[typekin::integral(panic_at = nothing, domain = ..=100)]
pub(crate) struct PlainGauge128(u128);

/// `NonZero` storage below `anything`.
#[typekin::integral(panic_at = nothing, domain = 1..=100, error = StretchError)]
pub(crate) struct Stretch(u32);

#[typekin::integral(panic_at = nothing, domain = 1..=100)]
pub(crate) struct PlainStretch(u32);

/// Const operators passing the enum on.
#[typekin::integral(
    konst = nightly,
    panic_at = nothing,
    domain = 1..=100,
    error = ConstScoreError,
)]
pub(crate) struct ConstScore(u8);

pub(crate) const CONST_SCORE_SUM: Result<ConstScore, ConstScoreError> = {
    let score = match ConstScore::try_make(60) {
        Ok(it) => it,
        Err(_) => panic!("60 is a score"),
    };
    score + score
};

/// `produce` outputs.
#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    produce = Self::is_large(_) -> bool,
    error = LargeError,
)]
pub(crate) struct Large(u32);

impl Large {
    fn is_large(self) -> bool {
        return self.raw() > 500;
    }
}

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    produce = Self::is_large(_) -> bool,
)]
pub(crate) struct PlainLarge(u32);

impl PlainLarge {
    fn is_large(self) -> bool {
        return self.raw() > 500;
    }
}

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    produce = Self::widened(_) -> u64,
    error = WidenedError,
)]
pub(crate) struct Widened(u32);

impl Widened {
    fn widened(self) -> u64 {
        return u64::from(self.raw());
    }
}

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    produce = Self::widened(_) -> u64,
)]
pub(crate) struct PlainWidened(u32);

impl PlainWidened {
    fn widened(self) -> u64 {
        return u64::from(self.raw());
    }
}

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    produce = Self::successor(_) -> core::num::NonZeroU64,
    error = SuccessorError,
)]
pub(crate) struct Successor(u32);

impl Successor {
    fn successor(self) -> core::num::NonZeroU64 {
        return core::num::NonZeroU64::MIN.saturating_add(self.raw().into());
    }
}

#[typekin::integral(
    konst = none,
    panic_at = nothing,
    domain = ..=1000,
    produce = Self::successor(_) -> core::num::NonZeroU64,
)]
pub(crate) struct PlainSuccessor(u32);

impl PlainSuccessor {
    fn successor(self) -> core::num::NonZeroU64 {
        return core::num::NonZeroU64::MIN.saturating_add(self.raw().into());
    }
}

// -----------------------------------------------------------------------------
// Text, bitflag, packed

#[typekin::text(valid = is_slug, error = SlugError)]
pub(crate) struct Slug(String);

#[typekin::text(valid = is_slug)]
pub(crate) struct PlainSlug(String);

#[typekin::text(domain = {"tcp", "udp"}, error = ProtoError)]
pub(crate) struct Proto(String);

#[typekin::bitflag(integral = [domain = ..=3, error = PermError])]
#[repr(u8)]
pub(crate) enum Perm {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(integral = [domain = ..=3])]
#[repr(u8)]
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
