//! Default and nightly operators (ADR 0038): each `core::ops` impl forwards to the
//! facet's `{Op}Rhs`, whose one impl combines the raw values by the
//! type's `Arith`, finishes by its `Level`, and produces by its `Produce`.
//! `raw_*` writes the same computation by hand; `wrapped_*` goes through
//! the facet crate. The facet crate panics through `Option::expect` with the type's
//! `FAILURE_*` constant (the facet crate's `fail`), written out here; the probes
//! that panic take their caller's location (`#[track_caller]`). Primitive
//! storage in safe code (`unsafe_code = deny`, domains admitting zero), so
//! the probes compare the operators alone.
#![allow(
    clippy::manual_range_contains,
    clippy::manual_clamp,
    clippy::unnecessary_literal_unwrap,
    reason = "raw probes are written as the generated code they are compared with"
)]

use typekin::prelude::*;

#[typekin::integral(
    domain = ..=1000,
    unsafe_code = deny,
    friend = Math for u8,
)]
pub struct OpsLevel(u16);

#[typekin::integral(domain = -100..=100, unsafe_code = deny)]
pub struct OpsOffset(i16);

#[typekin::wrapping]
pub struct OpsRing(i8);

#[typekin::sequential(domain = ..=200, unsafe_code = deny)]
pub struct OpsSeq(u8);

#[typekin::saturating(domain = 10..=90, unsafe_code = deny)]
pub struct OpsClamp(u8);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub struct OpsShare(f64);

#[typekin::integral(
    domain = ..=100,
    overlay = checked,
    unsafe_code = deny,
)]
pub struct OpsGauge(u8);

#[typekin::integral(domain = ..=100, produce = u8, unsafe_code = deny)]
pub struct OpsMark(u8);

/// `Option::expect`'s panic with `message`, as the facet crate's `fail` writes it.
#[inline(always)]
#[track_caller]
fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_ops_add(
    lhs: u16,
    rhs: u16,
) -> u16 {
    let value = lhs + rhs;
    if value <= 1000 {
        return value;
    }
    fail("OpsLevel: value not in ..=1000");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_ops_add(
    lhs: OpsLevel,
    rhs: OpsLevel,
) -> u16 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_ops_friend_add(
    lhs: u16,
    rhs: u8,
) -> u16 {
    let value = lhs + rhs as u16;
    if value <= 1000 {
        return value;
    }
    fail("OpsLevel: value not in ..=1000");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_ops_friend_add(
    lhs: OpsLevel,
    rhs: u8,
) -> u16 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_checked_mul(
    lhs: u16,
    rhs: u16,
) -> Option<u16> {
    let value = lhs.checked_mul(rhs)?;
    if value <= 1000 {
        return Some(value);
    }
    return None;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_checked_mul(
    lhs: OpsLevel,
    rhs: u16,
) -> Option<u16> {
    return lhs.checked_mul(rhs).map(OpsLevel::raw);
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_ops_shl(
    lhs: i16,
    rhs: u32,
) -> i16 {
    let value = lhs << rhs;
    if (value >= -100) & (value <= 100) {
        return value;
    }
    fail("OpsOffset: value not in -100..=100");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_ops_shl(
    lhs: OpsOffset,
    rhs: u32,
) -> i16 {
    return (lhs << rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_wrapping_sub(
    lhs: i8,
    rhs: i8,
) -> i8 {
    return lhs.wrapping_sub(rhs);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_wrapping_sub(
    lhs: OpsRing,
    rhs: OpsRing,
) -> i8 {
    return (lhs - rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_ops_sequential_add(
    lhs: u8,
    rhs: u8,
) -> u8 {
    let Some(value) = lhs.checked_add(rhs)
    else {
        fail("OpsSeq: arithmetic overflow");
    };
    if value <= 200 {
        return value;
    }
    fail("OpsSeq: value not in ..=200");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_ops_sequential_add(
    lhs: OpsSeq,
    rhs: OpsSeq,
) -> u8 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_saturating_sub(
    lhs: u8,
    rhs: u8,
) -> u8 {
    let value = lhs.saturating_sub(rhs);
    return if value < 10 {
        10
    }
    else if value > 90 {
        90
    }
    else {
        value
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_saturating_sub(
    lhs: OpsClamp,
    rhs: OpsClamp,
) -> u8 {
    return (lhs - rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_ops_float_add(
    lhs: f64,
    rhs: f64,
) -> f64 {
    let value = lhs + rhs;
    if value >= 0.0 && value <= 1.0 {
        return value;
    }
    fail("OpsShare: value not in 0.0..=1.0");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_ops_float_add(
    lhs: OpsShare,
    rhs: OpsShare,
) -> f64 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_reported_add(
    lhs: u8,
    rhs: u8,
) -> Result<u8, Option<u8>> {
    let Some(value) = lhs.checked_add(rhs)
    else {
        return Err(None);
    };
    if value <= 100 {
        return Ok(value);
    }
    return Err(Some(value));
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_reported_add(
    lhs: OpsGauge,
    rhs: OpsGauge,
) -> Result<u8, Option<u8>> {
    return (lhs + rhs).map(OpsGauge::raw);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_produced_mul(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return lhs * rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_produced_mul(
    lhs: OpsMark,
    rhs: OpsMark,
) -> u8 {
    return lhs * rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_friend_ge(
    lhs: u16,
    rhs: u16,
) -> bool {
    return lhs >= rhs;
}

/// `PartialOrd<u16>` forwards `partial_cmp` to the facet crate's `Compare`;
/// `>=` is core's default.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_friend_ge(
    lhs: OpsLevel,
    rhs: u16,
) -> bool {
    return lhs >= rhs;
}

/// Negated, so its body differs from `my_f64`'s `>=`.
#[allow(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "the wrapped probe it is compared with negates the same way"
)]
#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_ops_float_friend_ge(
    lhs: f64,
    rhs: f64,
) -> bool {
    return !(lhs >= rhs);
}

/// Forwarded as above, except on AArch64 and ARM, where the float's
/// `PartialOrd` writes `ge` out.
#[allow(
    clippy::neg_cmp_op_on_partial_ord,
    reason = "the raw probe it is compared with negates the same way"
)]
#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_ops_float_friend_ge(
    lhs: OpsShare,
    rhs: f64,
) -> bool {
    return !(lhs >= rhs);
}

pub fn main() {
    let (low, high) = (
        OpsLevel::try_make(300).unwrap(),
        OpsLevel::try_make(900).unwrap(),
    );
    let offset = OpsOffset::try_make(3).unwrap();
    let (ring, seq) = (OpsRing::make(-120), OpsSeq::try_make(100).unwrap());
    let (floor, ceiling) = (
        OpsClamp::try_make(20).unwrap(),
        OpsClamp::try_make(80).unwrap(),
    );
    let share = OpsShare::try_make(0.25).unwrap();
    let (gauge, mark) = (
        OpsGauge::try_make(60).unwrap(),
        OpsMark::try_make(10).unwrap(),
    );
    assert_eq!(raw_facet_ops_add(300, 400), 700);
    assert_eq!(wrapped_facet_ops_add(low, low), 600);
    assert_eq!(raw_facet_ops_friend_add(900, 7), 907);
    assert_eq!(wrapped_facet_ops_friend_add(high, 7), 907);
    assert_eq!(raw_facet_ops_checked_mul(300, 4), None);
    assert_eq!(wrapped_facet_ops_checked_mul(low, 4), None);
    assert_eq!(raw_facet_ops_shl(3, 2), 12);
    assert_eq!(wrapped_facet_ops_shl(offset, 2), 12);
    assert_eq!(raw_facet_ops_wrapping_sub(-120, 10), 126);
    assert_eq!(wrapped_facet_ops_wrapping_sub(ring, OpsRing::make(10)), 126);
    assert_eq!(raw_facet_ops_sequential_add(100, 100), 200);
    assert_eq!(wrapped_facet_ops_sequential_add(seq, seq), 200);
    assert_eq!(raw_facet_ops_saturating_sub(20, 80), 10);
    assert_eq!(wrapped_facet_ops_saturating_sub(floor, ceiling), 10);
    assert_eq!(raw_facet_ops_float_add(0.25, 0.25), 0.5);
    assert_eq!(wrapped_facet_ops_float_add(share, share), 0.5);
    assert_eq!(raw_facet_ops_reported_add(60, 60), Err(Some(120)));
    assert_eq!(wrapped_facet_ops_reported_add(gauge, gauge), Err(Some(120)));
    assert_eq!(raw_facet_ops_produced_mul(10, 3), 30);
    assert_eq!(wrapped_facet_ops_produced_mul(mark, mark), 100);
    assert!(raw_facet_ops_friend_ge(900, 300));
    assert!(wrapped_facet_ops_friend_ge(high, 300));
    assert!(!wrapped_facet_ops_friend_ge(low, 900));
    assert!(raw_facet_ops_float_friend_ge(0.25, 0.5));
    assert!(wrapped_facet_ops_float_friend_ge(share, 0.5));
    assert!(!wrapped_facet_ops_float_friend_ge(share, 0.25));
}
