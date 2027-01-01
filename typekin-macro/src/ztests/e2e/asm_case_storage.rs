//! Storage that tells LLVM the domain (ADR 0012) and the `unsafe` forms of
//! `unsafe = allow` (ADR 0011): `raw_*` is hand-written code that
//! states the domain to LLVM (a `NonZero` parameter, `assert_unchecked`, an
//! unchecked index), `wrapped_*` typekin's code. Optimized pairs must be
//! identical; `STORAGE_CONTROL_OPERATIONS` pairs the same hand-written code
//! with `unsafe = deny` types, whose checks must stay, and
//! `STORAGE_ALLOW_OPERATIONS` pairs those safe probes with the `allow`
//! ones, which must not be longer. `STORAGE_MATCH_OPERATIONS` pins why U5
//! exists: enum storage built from a narrower type by the safe `match`
//! keeps a lookup table. Pattern storage (U6) and narrow storage's enum
//! match U1's `assert_unchecked` of the hull; niche storage (ADR 0012)
//! matches hand-written code on the encoded `NonZero`, including a
//! register-only chain of fallible constructions per encoding. `int`'s
//! proven sum matches `unchecked_add` (U3), and
//! `STORAGE_NO_WRAP_OPERATIONS` shows what that buys at opt-level 1.
#![allow(
    clippy::manual_range_contains,
    reason = "raw probes are written as the generated code they are compared with"
)]

use core::hint::assert_unchecked;
use core::num::{
    NonZeroI32,
    NonZeroU8,
    NonZeroU32,
};

/// Enum storage over `0..=100`.
#[typekin::integral(domain = ..=100, unsafe = allow)]
pub struct Pct(u8);

/// `Pct` on primitive storage in safe code.
#[typekin::integral(domain = ..=100, unsafe = deny)]
pub struct SafePct(u8);

/// Enum storage over `1..=100`: no zero.
#[typekin::integral(domain = 1..=100, unsafe = allow)]
pub struct Divisor(u8);

/// `Divisor` on primitive storage in safe code.
#[typekin::integral(
    domain = 1..=100,
    without = [non_zero],
    unsafe = deny,
)]
pub struct SafeDivisor(u8);

/// A hull too wide for enum storage: reads assume it (U1).
#[typekin::integral(domain = ..=1000, unsafe = allow)]
pub struct Reading(u32);

/// `Reading` in safe code.
#[typekin::integral(domain = ..=1000, unsafe = deny)]
pub struct SafeReading(u32);

/// `NonZero` storage, built with `new_unchecked` after validation (U2).
#[typekin::integral(domain = 1..=100_000, unsafe = allow)]
pub struct Count(u32);

/// `Count` built with `NonZeroU32::new`.
#[typekin::integral(domain = 1..=100_000, unsafe = deny)]
pub struct SafeCount(u32);

/// Proven operations: `sequential`'s `unchecked_add` (U3), and a quotient
/// of raw values whose divisor the reads assume in the hull (U1).
#[typekin::sequential(domain = 1..=1000, unsafe = allow)]
pub struct Score(i32);

/// `Score` in safe code.
#[typekin::sequential(domain = 1..=1000, unsafe = deny)]
pub struct SafeScore(i32);

/// Enum storage over `1..=200` on a `u32`, built from a `u8`: the range
/// test and `transmute` (U5) fold.
#[typekin::integral(domain = 1..=200, unsafe = allow)]
pub struct Widened(u32);

/// `Widened` built by the safe `match`, which loads from a table.
#[typekin::integral(domain = 1..=200, storage = enum, unsafe = deny)]
pub struct SafeWidened(u32);

pub static PERCENT_TABLE: [u8; 101] = {
    let mut table = [0u8; 101];
    let mut index = 0;
    while index < 101 {
        table[index] = (index * 3 % 256) as u8;
        index += 1;
    }
    table
};

pub static READING_TABLE: [u16; 1001] = {
    let mut table = [0u16; 1001];
    let mut index = 0;
    while index < 1001 {
        table[index] = (index * 7 % 65_536) as u16;
        index += 1;
    }
    table
};

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_storage_index(pct: u8) -> u8 {
    // SAFETY: the caller passes a value in `0..=100`.
    return unsafe { *PERCENT_TABLE.get_unchecked(pct as usize) };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_index(pct: Pct) -> u8 {
    return PERCENT_TABLE[pct.raw() as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_index_safe(pct: SafePct) -> u8 {
    return PERCENT_TABLE[pct.raw() as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_storage_divisor(
    value: u8,
    divisor: NonZeroU8,
) -> u8 {
    return value / divisor;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_divisor(
    value: u8,
    divisor: Divisor,
) -> u8 {
    return value / divisor.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_divisor_safe(
    value: u8,
    divisor: SafeDivisor,
) -> u8 {
    return value / divisor.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_storage_halve(pct: u8) -> u8 {
    return pct / 2;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_halve(pct: Pct) -> u8 {
    return match Pct::try_make(pct.raw() / 2) {
        Ok(half) => half.raw(),
        Err(_) => 0,
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_halve_safe(pct: SafePct) -> u8 {
    return match SafePct::try_make(pct.raw() / 2) {
        Ok(half) => half.raw(),
        Err(_) => 0,
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_assumed_index(reading: u32) -> u16 {
    // SAFETY: the caller passes a value in `0..=1000`.
    unsafe { core::hint::assert_unchecked(reading <= 1000) };
    return READING_TABLE[reading as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_assumed_index(reading: Reading) -> u16 {
    return READING_TABLE[reading.raw() as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_assumed_index_safe(reading: SafeReading) -> u16 {
    return READING_TABLE[reading.raw() as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_count(raw: u32) -> u32 {
    return match Count::try_make(raw) {
        Ok(count) => count.raw(),
        Err(_) => 0,
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_count_safe(raw: u32) -> u32 {
    return match SafeCount::try_make(raw) {
        Ok(count) => count.raw(),
        Err(_) => 0,
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_sum(
    lhs: Score,
    rhs: Score,
) -> i32 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_sum_safe(
    lhs: SafeScore,
    rhs: SafeScore,
) -> i32 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_quotient(
    lhs: Score,
    rhs: Score,
) -> i32 {
    return lhs.raw() / rhs.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_quotient_safe(
    lhs: SafeScore,
    rhs: SafeScore,
) -> i32 {
    return lhs.raw() / rhs.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_storage_widened(
    raw: u8,
    out: &mut u32,
) -> bool {
    let raw = raw as u32;
    if 1 <= raw && raw <= 200 {
        *out = raw;
        return true;
    }
    return false;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_widened(
    raw: u8,
    out: &mut Widened,
) -> bool {
    return match Widened::try_make(raw as u32) {
        Ok(widened) => {
            *out = widened;
            true
        }
        Err(_) => false,
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_storage_widened_safe(
    raw: u8,
    out: &mut SafeWidened,
) -> bool {
    return match SafeWidened::try_make(raw as u32) {
        Ok(widened) => {
            *out = widened;
            true
        }
        Err(_) => false,
    };
}

/// `int` arithmetic proven free of overflow: `unchecked_add` (U3), as
/// `sequential` has, and reads that assume the hull (U1). Its operators
/// produce the raw `i32` unvalidated, so the probes have no panic, whose
/// location would differ from hand-written code's.
#[typekin::integral(domain = -1000..=1000, produce = i32, unsafe = allow)]
pub struct Swing(i32);

/// `Swing`'s raw value of `raw`, with the hull its reads assume.
#[inline(always)]
fn swing_raw(raw: i32) -> i32 {
    // SAFETY: the caller passes a value in `-1000..=1000`.
    unsafe { assert_unchecked((-1000 <= raw) & (raw <= 1000)) };
    return raw;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_swing_grows(
    lhs: i32,
    rhs: i32,
) -> bool {
    let (lhs, rhs) = (swing_raw(lhs), swing_raw(rhs));
    // SAFETY: both lie in `-1000..=1000`, so the sum fits.
    return unsafe { lhs.unchecked_add(rhs) } > lhs;
}

/// `raw_swing_grows` without the no-wrap fact: LLVM keeps the sum at
/// opt-level 1.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_swing_grows_wrapping(
    lhs: i32,
    rhs: i32,
) -> bool {
    let (lhs, rhs) = (swing_raw(lhs), swing_raw(rhs));
    return lhs.wrapping_add(rhs) > lhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_swing_grows(
    lhs: Swing,
    rhs: Swing,
) -> bool {
    return (lhs + rhs) > lhs.raw();
}

/// Narrow storage of a hull of at most 256 values: an enum over `u8`,
/// against hand-written code on a `u8` that assumes the hull, as narrow
/// storage of the primitive does (U1).
#[typekin::integral(domain = 1..=200, storage = narrow, unsafe = allow)]
pub struct Narrowed(u32);

pub static NARROW_TABLE: [u16; 201] = {
    let mut table = [0u16; 201];
    let mut index = 0;
    while index < 201 {
        table[index] = (index * 13 % 65_536) as u16;
        index += 1;
    }
    table
};

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_narrow_index(narrow: u8) -> u16 {
    // SAFETY: the caller passes a value in `1..=200`.
    unsafe { assert_unchecked((1 <= narrow) & (narrow <= 200)) };
    return NARROW_TABLE[narrow as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_narrow_index(narrow: Narrowed) -> u16 {
    return NARROW_TABLE[narrow.raw() as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_narrow_divisor(
    value: u32,
    narrow: u8,
) -> u32 {
    // SAFETY: the caller passes a value in `1..=200`.
    unsafe { assert_unchecked((1 <= narrow) & (narrow <= 200)) };
    return value / narrow as u32;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_narrow_divisor(
    value: u32,
    narrow: Narrowed,
) -> u32 {
    return value / narrow.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_narrow_store(
    raw: u32,
    out: &mut u8,
) -> bool {
    if (1 <= raw) & (raw <= 200) {
        *out = raw as u8;
        return true;
    }
    return false;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_narrow_store(
    raw: u32,
    out: &mut Narrowed,
) -> bool {
    return match Narrowed::try_make(raw) {
        Ok(narrowed) => {
            *out = narrowed;
            true
        }
        Err(_) => false,
    };
}

/// Pattern storage over `1..=1000` (U6).
#[typekin::integral(
    domain = 1..=1000,
    storage = pattern,
    with = nightly,
    unsafe = allow,
)]
pub struct Gauge(u32);

pub static GAUGE_TABLE: [u32; 1001] = {
    let mut table = [0u32; 1001];
    let mut index = 0;
    while index < 1001 {
        table[index] = (index * 11) as u32;
        index += 1;
    }
    table
};

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_gauge_index(gauge: u32) -> u32 {
    // SAFETY: the caller passes a value in `1..=1000`. The hull is two
    // compares, not `RangeInclusive::contains`, which opt-level z leaves
    // as a call, so the assumption would state nothing.
    unsafe { assert_unchecked((1 <= gauge) & (gauge <= 1000)) };
    return GAUGE_TABLE[gauge as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_gauge_index(gauge: Gauge) -> u32 {
    return GAUGE_TABLE[gauge.raw() as usize];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_gauge_divisor(
    value: u32,
    gauge: u32,
) -> u32 {
    // SAFETY: the caller passes a value in `1..=1000`.
    unsafe { assert_unchecked((1 <= gauge) & (gauge <= 1000)) };
    return value / gauge;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_gauge_divisor(
    value: u32,
    gauge: Gauge,
) -> u32 {
    return value / gauge.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_gauge_halve(gauge: u32) -> u32 {
    // SAFETY: the caller passes a value in `1..=1000`.
    unsafe { assert_unchecked((1 <= gauge) & (gauge <= 1000)) };
    return gauge / 2 + 1;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_gauge_halve(gauge: Gauge) -> u32 {
    return match Gauge::try_make(gauge.raw() / 2 + 1) {
        Ok(half) => half.raw(),
        Err(_) => 0,
    };
}

/// Niche storage of an excluded unsigned `MAX`: `!raw`.
#[typekin::integral(
    domain = ..=4_294_967_290,
    storage = niche,
    unsafe = allow,
)]
pub struct Tally(u32);

/// Niche storage of an excluded signed `MIN`: `raw ^ MIN`.
#[typekin::integral(
    domain = -1000..=1000,
    storage = niche,
    unsafe = allow,
)]
pub struct Drift(i32);

/// Niche storage of the excluded `7`: `raw.wrapping_sub(7)`.
#[typekin::integral(domain = !{7}, storage = niche, unsafe = allow)]
pub struct Spaced(u32);

/// `Tally`'s raw value of `stored`, with the hull its reads assume.
#[inline(always)]
fn tally_raw(stored: NonZeroU32) -> u32 {
    let raw = !stored.get();
    // SAFETY: every stored value is valid.
    unsafe { assert_unchecked(raw <= 4_294_967_290) };
    return raw;
}

/// `Drift`'s raw value of `stored`, with the hull its reads assume.
#[inline(always)]
fn drift_raw(stored: NonZeroI32) -> i32 {
    let raw = stored.get() ^ i32::MIN;
    // SAFETY: every stored value is valid.
    unsafe { assert_unchecked((-1000..=1000).contains(&raw)) };
    return raw;
}

/// `Tally`'s validated construction, on the encoded `NonZero`.
#[inline(always)]
fn tally_make(raw: u32) -> Result<NonZeroU32, u32> {
    if raw <= 4_294_967_290 {
        // SAFETY: `!raw` is zero only for `u32::MAX`, ruled out above.
        return Ok(unsafe { NonZeroU32::new_unchecked(!raw) });
    }
    return Err(raw);
}

/// `Drift`'s validated construction, on the encoded `NonZero`.
#[inline(always)]
fn drift_make(raw: i32) -> Result<NonZeroI32, i32> {
    if (-1000..=1000).contains(&raw) {
        // SAFETY: `raw ^ MIN` is zero only for `i32::MIN`, ruled out above.
        return Ok(unsafe { NonZeroI32::new_unchecked(raw ^ i32::MIN) });
    }
    return Err(raw);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_niche_not_lt(
    lhs: NonZeroU32,
    rhs: NonZeroU32,
) -> bool {
    return tally_raw(lhs) < tally_raw(rhs);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_niche_not_lt(
    lhs: Tally,
    rhs: Tally,
) -> bool {
    return lhs < rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_niche_flip_lt(
    lhs: NonZeroI32,
    rhs: NonZeroI32,
) -> bool {
    return drift_raw(lhs) < drift_raw(rhs);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_niche_flip_lt(
    lhs: Drift,
    rhs: Drift,
) -> bool {
    return lhs < rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_niche_shift_lt(
    lhs: NonZeroU32,
    rhs: NonZeroU32,
) -> bool {
    return lhs.get().wrapping_add(7) < rhs.get().wrapping_add(7);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_niche_shift_lt(
    lhs: Spaced,
    rhs: Spaced,
) -> bool {
    return lhs < rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_niche_not_accum(
    start: NonZeroU32,
    step: u32,
    count: u32,
) -> u32 {
    let mut stored = start;
    let mut index = 0;
    while index < count {
        stored = match tally_make(tally_raw(stored).wrapping_add(step)) {
            Ok(next) => next,
            Err(_) => start,
        };
        index += 1;
    }
    return tally_raw(stored);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_niche_not_accum(
    start: Tally,
    step: u32,
    count: u32,
) -> u32 {
    let mut tally = start;
    let mut index = 0;
    while index < count {
        tally = match Tally::try_make(tally.raw().wrapping_add(step)) {
            Ok(next) => next,
            Err(_) => start,
        };
        index += 1;
    }
    return tally.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_niche_flip_accum(
    start: NonZeroI32,
    step: i32,
    count: u32,
) -> i32 {
    let mut stored = start;
    let mut index = 0;
    while index < count {
        stored = match drift_make(drift_raw(stored).wrapping_add(step)) {
            Ok(next) => next,
            Err(_) => start,
        };
        index += 1;
    }
    return drift_raw(stored);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_niche_flip_accum(
    start: Drift,
    step: i32,
    count: u32,
) -> i32 {
    let mut drift = start;
    let mut index = 0;
    while index < count {
        drift = match Drift::try_make(drift.raw().wrapping_add(step)) {
            Ok(next) => next,
            Err(_) => start,
        };
        index += 1;
    }
    return drift.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_niche_shift_accum(
    start: NonZeroU32,
    step: u32,
    count: u32,
) -> u32 {
    let mut stored = start;
    let mut index = 0;
    while index < count {
        let next = stored.get().wrapping_add(7).wrapping_add(step);
        stored = match next != 7 {
            // SAFETY: `next - 7` is zero only for `7`, ruled out above.
            true => unsafe { NonZeroU32::new_unchecked(next.wrapping_sub(7)) },
            false => start,
        };
        index += 1;
    }
    return stored.get().wrapping_add(7);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_niche_shift_accum(
    start: Spaced,
    step: u32,
    count: u32,
) -> u32 {
    let mut spaced = start;
    let mut index = 0;
    while index < count {
        spaced = match Spaced::try_make(spaced.raw().wrapping_add(step)) {
            Ok(next) => next,
            Err(_) => start,
        };
        index += 1;
    }
    return spaced.raw();
}

fn pct(raw: u8) -> Pct {
    return match Pct::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn safe_pct(raw: u8) -> SafePct {
    return match SafePct::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

pub fn main() {
    for raw in 0..=100u8 {
        assert_eq!(raw_storage_index(raw), wrapped_storage_index(pct(raw)));
        assert_eq!(
            raw_storage_index(raw),
            wrapped_storage_index_safe(safe_pct(raw)),
        );
        assert_eq!(raw_storage_halve(raw), wrapped_storage_halve(pct(raw)));
        assert_eq!(
            raw_storage_halve(raw),
            wrapped_storage_halve_safe(safe_pct(raw)),
        );
    }
    for raw in 1..=100u8 {
        let divisor = Divisor::try_make(raw).unwrap();
        let safe = SafeDivisor::try_make(raw).unwrap();
        let non_zero = NonZeroU8::new(raw).unwrap();
        assert_eq!(
            raw_storage_divisor(200, non_zero),
            wrapped_storage_divisor(200, divisor),
        );
        assert_eq!(
            raw_storage_divisor(200, non_zero),
            wrapped_storage_divisor_safe(200, safe),
        );
    }
    for raw in [
        0u32,
        1,
        999,
        1000,
    ] {
        let reading = Reading::try_make(raw).unwrap();
        let safe = SafeReading::try_make(raw).unwrap();
        assert_eq!(raw_assumed_index(raw), wrapped_assumed_index(reading));
        assert_eq!(raw_assumed_index(raw), wrapped_assumed_index_safe(safe));
    }
    for raw in [
        0u32,
        1,
        100_000,
        100_001,
    ] {
        assert_eq!(wrapped_storage_count(raw), wrapped_storage_count_safe(raw));
    }
    let score = |raw: i32| Score::try_make(raw).unwrap();
    let safe = |raw: i32| SafeScore::try_make(raw).unwrap();
    for (lhs, rhs) in [
        (1, 1),
        (1, 999),
        (500, 500),
    ] {
        assert_eq!(
            wrapped_storage_sum(score(lhs), score(rhs)),
            wrapped_storage_sum_safe(safe(lhs), safe(rhs)),
        );
    }
    for (lhs, rhs) in [
        (1, 1),
        (1000, 7),
        (3, 1000),
    ] {
        assert_eq!(
            wrapped_storage_quotient(score(lhs), score(rhs)),
            wrapped_storage_quotient_safe(safe(lhs), safe(rhs)),
        );
    }
    for raw in 0..=255u8 {
        let mut stored = 0;
        let mut widened = Widened::try_make(1).unwrap();
        let mut safe = SafeWidened::try_make(1).unwrap();
        let held = raw_storage_widened(raw, &mut stored);
        assert_eq!(held, wrapped_storage_widened(raw, &mut widened));
        assert_eq!(held, wrapped_storage_widened_safe(raw, &mut safe));
        if held {
            assert_eq!(stored, widened.raw());
            assert_eq!(stored, safe.raw());
        }
    }
    for (lhs, rhs) in [
        (-1000, 0),
        (-500, 1),
        (0, -1),
        (999, 1),
    ] {
        let swing = |raw: i32| Swing::try_make(raw).unwrap();
        let grows = raw_swing_grows(lhs, rhs);
        assert_eq!(grows, raw_swing_grows_wrapping(lhs, rhs));
        assert_eq!(grows, wrapped_swing_grows(swing(lhs), swing(rhs)));
    }
    for raw in 0..=255u32 {
        let mut stored = 0;
        let mut narrowed = Narrowed::try_make(1).unwrap();
        let held = raw_narrow_store(raw, &mut stored);
        assert_eq!(held, wrapped_narrow_store(raw, &mut narrowed));
        if held {
            assert_eq!(u32::from(stored), narrowed.raw());
            assert_eq!(
                raw_narrow_index(stored),
                wrapped_narrow_index(narrowed)
            );
            assert_eq!(
                raw_narrow_divisor(7000, stored),
                wrapped_narrow_divisor(7000, narrowed),
            );
        }
    }
    for raw in [
        1u32,
        2,
        999,
        1000,
    ] {
        let gauge = Gauge::try_make(raw).unwrap();
        assert_eq!(raw_gauge_index(raw), wrapped_gauge_index(gauge));
        assert_eq!(
            raw_gauge_divisor(7000, raw),
            wrapped_gauge_divisor(7000, gauge)
        );
        assert_eq!(raw_gauge_halve(raw), wrapped_gauge_halve(gauge));
    }
    let tally = |raw: u32| Tally::try_make(raw).unwrap();
    let stored_tally = |raw: u32| NonZeroU32::new(!raw).unwrap();
    let drift = |raw: i32| Drift::try_make(raw).unwrap();
    let stored_drift = |raw: i32| NonZeroI32::new(raw ^ i32::MIN).unwrap();
    let spaced = |raw: u32| Spaced::try_make(raw).unwrap();
    let stored_spaced =
        |raw: u32| NonZeroU32::new(raw.wrapping_sub(7)).unwrap();
    for (lhs, rhs) in [
        (0u32, 1u32),
        (1, 0),
        (8, 4_294_967_290),
    ] {
        assert_eq!(
            raw_niche_not_lt(stored_tally(lhs), stored_tally(rhs)),
            wrapped_niche_not_lt(tally(lhs), tally(rhs)),
        );
        assert_eq!(
            raw_niche_shift_lt(stored_spaced(lhs), stored_spaced(rhs)),
            wrapped_niche_shift_lt(spaced(lhs), spaced(rhs)),
        );
        assert_eq!(
            raw_niche_not_accum(stored_tally(lhs), rhs, 5),
            wrapped_niche_not_accum(tally(lhs), rhs, 5),
        );
        assert_eq!(
            raw_niche_shift_accum(stored_spaced(lhs), rhs, 5),
            wrapped_niche_shift_accum(spaced(lhs), rhs, 5),
        );
    }
    for (lhs, rhs) in [
        (-1000, 1000),
        (1, -1),
        (0, 300),
    ] {
        assert_eq!(
            raw_niche_flip_lt(stored_drift(lhs), stored_drift(rhs)),
            wrapped_niche_flip_lt(drift(lhs), drift(rhs)),
        );
        assert_eq!(
            raw_niche_flip_accum(stored_drift(lhs), rhs, 5),
            wrapped_niche_flip_accum(drift(lhs), rhs, 5),
        );
    }
}
