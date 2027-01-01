//! Pattern storage (U6, ADR 0012), which needs the features `unsafe` and
//! `nightly`: `raw_*` states the hull to LLVM with `assert_unchecked` (U1),
//! `wrapped_*` is typekin's code, whose storage type states it.
#![allow(
    clippy::manual_range_contains,
    reason = "raw probes are written as the generated code they are compared with"
)]

use core::hint::assert_unchecked;

/// Pattern storage over `1..=1000`.
#[typekin::integral(
    domain = 1..=1000,
    overlay = pattern_storage,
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

pub fn main() {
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
}
