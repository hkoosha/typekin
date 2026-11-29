//! Storage that tells LLVM the domain (ADR 0038) and the `unsafe` forms of
//! `unsafe_code = allow` (ADR 0039): `raw_*` is hand-written code that
//! states the domain to LLVM (a `NonZero` parameter, `assert_unchecked`, an
//! unchecked index), `wrapped_*` typekin's default. Optimized pairs must be
//! identical; `STORAGE_CONTROL_OPERATIONS` pairs the same hand-written code
//! with `unsafe_code = deny` types, whose checks must stay, and
//! `STORAGE_DEFAULT_OPERATIONS` pairs those safe probes with the default
//! ones, which must not be longer.

use core::num::NonZeroU8;

/// Enum storage over `0..=100`.
#[typekin::integral(domain = ..=100)]
pub struct Pct(u8);

/// `Pct` on primitive storage in safe code.
#[typekin::integral(domain = ..=100, unsafe_code = deny)]
pub struct SafePct(u8);

/// Enum storage over `1..=100`: no zero.
#[typekin::integral(domain = 1..=100)]
pub struct Divisor(u8);

/// `Divisor` on primitive storage in safe code.
#[typekin::integral(
    domain = 1..=100,
    without = non_zero,
    unsafe_code = deny,
)]
pub struct SafeDivisor(u8);

/// A hull too wide for enum storage: reads assume it (U1).
#[typekin::integral(domain = ..=1000)]
pub struct Reading(u32);

/// `Reading` in safe code.
#[typekin::integral(domain = ..=1000, unsafe_code = deny)]
pub struct SafeReading(u32);

/// `NonZero` storage, built with `new_unchecked` after validation (U2).
#[typekin::integral(domain = 1..=100_000)]
pub struct Count(u32);

/// `Count` built with `NonZeroU32::new`.
#[typekin::integral(domain = 1..=100_000, unsafe_code = deny)]
pub struct SafeCount(u32);

/// Proven operations: `unchecked_add` (U3), and a quotient whose divisor
/// and overflow are assumed (U4).
#[typekin::integral(enforcement = strict, domain = 1..=1000)]
pub struct Score(i32);

/// `Score` in safe code.
#[typekin::integral(enforcement = strict, domain = 1..=1000, unsafe_code = deny)]
pub struct SafeScore(i32);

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
}
