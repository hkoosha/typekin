//! Proven `Within` friends (`raw_*` is the bare cast, `wrapped_*` typekin's
//! `of`), including the float identity and exact widenings, and a `Make`
//! friend whose domain proves the validation.
//! Optimized pairs must be identical; `WITHIN_CONTROL_OPERATIONS` pairs the
//! same cast with a friend that validates a source LLVM knows nothing of,
//! which must still differ.

use std::num::NonZeroU16;

#[typekin::integral(domain = ..=100, unsafe = allow)]
pub struct Percent(u8);

/// `Percent` in safe code: a read assumes nothing (`unsafe = deny`),
/// so that validating friends of it keep their checks.
#[typekin::integral(domain = ..=100, unsafe = deny)]
pub struct SafePercent(u8);

#[typekin::integral(
    domain = ..=100,
    friend = Within for Percent,
    unsafe = allow,
)]
pub struct Score(u16);

#[typekin::integral(
    domain = ..=100,
    mapped = Make for u16::from(SafePercent),
    unsafe = allow,
)]
pub struct Validated(u16);

/// `Make`, which skips validation: `Percent`'s domain proves it.
#[typekin::integral(
    domain = ..=200,
    friend = Make for Percent,
    unsafe = allow,
)]
pub struct Implied(u32);

/// `NonZero` storage on both sides.
#[typekin::integral(domain = 1..=1023 | 49_152.., unsafe = allow)]
pub struct Port(u16);

#[typekin::integral(
    domain = 1..,
    friend = Within for Port,
    unsafe = allow,
)]
pub struct Positive(u16);

#[typekin::integral(
    domain = -128..=127,
    friend = Within for i8,
    unsafe = allow,
)]
pub struct Signed(i16);

/// Under `checked`, a `Within` friend keeps `of`.
#[typekin::integral(domain = ..=50, unsafe = allow)]
pub struct Level(u8);

#[typekin::integral(
    overlay = checked,
    domain = ..=1000,
    friend = Within for Level,
    unsafe = allow,
)]
pub struct Reported(u32);

#[typekin::ieee_float(domain = -1.0..=1.0, unsafe = allow)]
pub struct Ratio(f32);

#[typekin::ieee_float(
    domain = -2.0..=2.0,
    friend = Within for Ratio,
    unsafe = allow,
)]
pub struct Same(f32);

#[typekin::ieee_float(
    domain = -2.0..=2.0,
    friend = Within for Ratio,
    unsafe = allow,
)]
pub struct Wider(f64);

/// The full `i32` would round; every integer in this domain is exact.
#[typekin::integral(domain = -16_777_216..=16_777_216, unsafe = allow)]
pub struct Exact(i32);

#[typekin::ieee_float(
    domain = -16_777_216.0..=16_777_216.0,
    friend = Within for Exact,
    unsafe = allow,
)]
pub struct RoundedFree(f32);

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_score(percent: u8) -> u16 {
    return percent as u16;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_score(percent: Percent) -> Score {
    return Score::of(percent);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_validated(percent: SafePercent) -> Validated {
    return Validated::of(percent);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_make_implied(percent: u8) -> u32 {
    return percent as u32;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_make_implied(percent: Percent) -> Implied {
    return Implied::of(percent);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_positive(port: NonZeroU16) -> NonZeroU16 {
    return port;
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_positive(port: Port) -> Positive {
    return Positive::of(port);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_signed(raw: i8) -> i16 {
    return raw as i16;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_signed(raw: i8) -> Signed {
    return Signed::of(raw);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_reported(level: u8) -> u32 {
    return level as u32;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_reported(level: Level) -> Reported {
    return Reported::of(level);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_same(value: f32) -> f32 {
    return value;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_same(value: Ratio) -> Same {
    return Same::of(value);
}

/// By reference so this cannot merge with `my_f32`'s `into_f64`.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_wider(value: &f32) -> f64 {
    return *value as f64;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_wider(value: &Ratio) -> Wider {
    return Wider::of(*value);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_within_exact(value: i32) -> f32 {
    return value as f32;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_within_exact(value: Exact) -> RoundedFree {
    return RoundedFree::of(value);
}

/// Through pointers: LLVM folds calls whose result it can compute, such as
/// the identity on `NonZeroU16`, and a linked binary drops the uncalled
/// functions.
pub fn main() {
    let raw_score: extern "C" fn(u8) -> u16 =
        std::hint::black_box(raw_within_score);
    let score: extern "C" fn(Percent) -> Score =
        std::hint::black_box(wrapped_within_score);
    let validated: extern "C" fn(SafePercent) -> Validated =
        std::hint::black_box(wrapped_within_validated);
    for raw in 0..=100u8 {
        let percent = Percent::try_make(raw).unwrap();
        let safe = SafePercent::try_make(raw).unwrap();
        assert_eq!(raw_score(raw), score(percent).raw());
        assert_eq!(raw_score(raw), validated(safe).raw());
    }

    let raw_implied: extern "C" fn(u8) -> u32 =
        std::hint::black_box(raw_make_implied);
    let implied: extern "C" fn(Percent) -> Implied =
        std::hint::black_box(wrapped_make_implied);
    for raw in 0..=100u8 {
        let percent = Percent::try_make(raw).unwrap();
        assert_eq!(raw_implied(raw), implied(percent).raw());
    }

    let raw_positive: extern "C" fn(NonZeroU16) -> NonZeroU16 =
        std::hint::black_box(raw_within_positive);
    let positive: extern "C" fn(Port) -> Positive =
        std::hint::black_box(wrapped_within_positive);
    for raw in [
        1u16,
        1023,
        49_152,
        u16::MAX,
    ] {
        let port = Port::try_make(raw).unwrap();
        let non_zero = NonZeroU16::new(raw).unwrap();
        assert_eq!(raw_positive(non_zero).get(), positive(port).raw());
    }

    let raw_signed: extern "C" fn(i8) -> i16 =
        std::hint::black_box(raw_within_signed);
    let signed: extern "C" fn(i8) -> Signed =
        std::hint::black_box(wrapped_within_signed);
    for raw in i8::MIN..=i8::MAX {
        assert_eq!(raw_signed(raw), signed(raw).raw());
    }

    let raw_reported: extern "C" fn(u8) -> u32 =
        std::hint::black_box(raw_within_reported);
    let reported: extern "C" fn(Level) -> Reported =
        std::hint::black_box(wrapped_within_reported);
    for raw in 0..=50u8 {
        let level = Level::try_make(raw).unwrap();
        assert_eq!(raw_reported(raw), reported(level).raw());
    }

    let raw_same: extern "C" fn(f32) -> f32 =
        std::hint::black_box(raw_within_same);
    let same: extern "C" fn(Ratio) -> Same =
        std::hint::black_box(wrapped_within_same);
    let raw_wider: extern "C" fn(&f32) -> f64 =
        std::hint::black_box(raw_within_wider);
    let wider: extern "C" fn(&Ratio) -> Wider =
        std::hint::black_box(wrapped_within_wider);
    for raw in [
        -1.0,
        -0.0,
        0.0,
        f32::from_bits(1),
        1.0,
    ] {
        let ratio = Ratio::try_make(raw).unwrap();
        assert_eq!(raw_same(raw).to_bits(), same(ratio).raw().to_bits());
        assert_eq!(raw_wider(&raw).to_bits(), wider(&ratio).raw().to_bits());
    }

    let raw_exact: extern "C" fn(i32) -> f32 =
        std::hint::black_box(raw_within_exact);
    let exact: extern "C" fn(Exact) -> RoundedFree =
        std::hint::black_box(wrapped_within_exact);
    for raw in [
        -16_777_216,
        -1,
        0,
        1,
        16_777_215,
        16_777_216,
    ] {
        let integer = Exact::try_make(raw).unwrap();
        assert_eq!(raw_exact(raw).to_bits(), exact(integer).raw().to_bits());
    }
}
