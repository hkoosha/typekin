//! `saturating` (ADR 0016): an operator is the primitive's `saturating_*`
//! clamped into the domain, built without validation. `raw_*` writes that
//! by hand; `wrapped_*` is typekin's, in safe code on primitive storage
//! (identical at every opt-level) and on automatic enum storage, whose
//! reads tell LLVM the domain, which the hand-written code assumes
//! (identical from opt-level 2; below, LLVM keeps the storage's write test
//! of the clamped result).
#![allow(
    clippy::manual_range_contains,
    reason = "raw probes are written as the generated code they are compared with"
)]

use core::hint::assert_unchecked;

/// Enum storage over `1..=100`.
#[typekin::saturating(domain = 1..=100, unsafe = allow)]
pub struct SatVolume(u8);

/// `SatVolume` on primitive storage in safe code.
#[typekin::saturating(
    domain = 1..=100,
    without = [non_zero],
    unsafe = deny,
)]
pub struct SafeSatVolume(u8);

/// Enum storage over `-50..=50`.
#[typekin::saturating(domain = -50..=50, unsafe = allow)]
pub struct SatBalance(i16);

/// `SatBalance` on primitive storage in safe code.
#[typekin::saturating(domain = -50..=50, unsafe = deny)]
pub struct SafeSatBalance(i16);

/// `value` clamped into `lo..=hi`.
#[inline(always)]
fn clamp_u8(
    value: u8,
    lo: u8,
    hi: u8,
) -> u8 {
    return if value < lo {
        lo
    }
    else if value > hi {
        hi
    }
    else {
        value
    };
}

/// `value` clamped into `lo..=hi`.
#[inline(always)]
fn clamp_i16(
    value: i16,
    lo: i16,
    hi: i16,
) -> i16 {
    return if value < lo {
        lo
    }
    else if value > hi {
        hi
    }
    else {
        value
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_volume_add(
    lhs: u8,
    rhs: u8,
) -> u8 {
    // SAFETY: the caller passes values in `1..=100`.
    unsafe { assert_unchecked(lhs >= 1 && lhs <= 100) };
    // SAFETY: as above.
    unsafe { assert_unchecked(rhs >= 1 && rhs <= 100) };
    return clamp_u8(lhs.saturating_add(rhs), 1, 100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_volume_add(
    lhs: SatVolume,
    rhs: SatVolume,
) -> u8 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_volume_mul(
    lhs: u8,
    rhs: u8,
) -> u8 {
    // SAFETY: the caller passes values in `1..=100`.
    unsafe { assert_unchecked(lhs >= 1 && lhs <= 100) };
    // SAFETY: as above.
    unsafe { assert_unchecked(rhs >= 1 && rhs <= 100) };
    return clamp_u8(lhs.saturating_mul(rhs), 1, 100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_volume_mul(
    lhs: SatVolume,
    rhs: SatVolume,
) -> u8 {
    return (lhs * rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_safe_volume_add(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return clamp_u8(lhs.saturating_add(rhs), 1, 100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_safe_volume_add(
    lhs: SafeSatVolume,
    rhs: SafeSatVolume,
) -> u8 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_safe_volume_mul(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return clamp_u8(lhs.saturating_mul(rhs), 1, 100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_safe_volume_mul(
    lhs: SafeSatVolume,
    rhs: SafeSatVolume,
) -> u8 {
    return (lhs * rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_balance_add(
    lhs: i16,
    rhs: i16,
) -> i16 {
    // SAFETY: the caller passes values in `-50..=50`.
    unsafe { assert_unchecked(lhs >= -50 && lhs <= 50) };
    // SAFETY: as above.
    unsafe { assert_unchecked(rhs >= -50 && rhs <= 50) };
    return clamp_i16(lhs.saturating_add(rhs), -50, 50);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_balance_add(
    lhs: SatBalance,
    rhs: SatBalance,
) -> i16 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_balance_mul(
    lhs: i16,
    rhs: i16,
) -> i16 {
    // SAFETY: the caller passes values in `-50..=50`.
    unsafe { assert_unchecked(lhs >= -50 && lhs <= 50) };
    // SAFETY: as above.
    unsafe { assert_unchecked(rhs >= -50 && rhs <= 50) };
    return clamp_i16(lhs.saturating_mul(rhs), -50, 50);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_balance_mul(
    lhs: SatBalance,
    rhs: SatBalance,
) -> i16 {
    return (lhs * rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_safe_balance_add(
    lhs: i16,
    rhs: i16,
) -> i16 {
    return clamp_i16(lhs.saturating_add(rhs), -50, 50);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_safe_balance_add(
    lhs: SafeSatBalance,
    rhs: SafeSatBalance,
) -> i16 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_safe_balance_mul(
    lhs: i16,
    rhs: i16,
) -> i16 {
    return clamp_i16(lhs.saturating_mul(rhs), -50, 50);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_saturating_safe_balance_mul(
    lhs: SafeSatBalance,
    rhs: SafeSatBalance,
) -> i16 {
    return (lhs * rhs).raw();
}

fn volume(raw: u8) -> SatVolume {
    return match SatVolume::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn safe_volume(raw: u8) -> SafeSatVolume {
    return match SafeSatVolume::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn balance(raw: i16) -> SatBalance {
    return match SatBalance::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn safe_balance(raw: i16) -> SafeSatBalance {
    return match SafeSatBalance::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

pub fn main() {
    assert_eq!(raw_saturating_volume_add(90, 20), 100);
    assert_eq!(wrapped_saturating_volume_add(volume(90), volume(20)), 100);
    assert_eq!(raw_saturating_volume_mul(20, 3), 60);
    assert_eq!(wrapped_saturating_volume_mul(volume(20), volume(3)), 60);
    assert_eq!(raw_saturating_safe_volume_add(90, 20), 100);
    assert_eq!(
        wrapped_saturating_safe_volume_add(safe_volume(90), safe_volume(20)),
        100,
    );
    assert_eq!(raw_saturating_safe_volume_mul(20, 6), 100);
    assert_eq!(
        wrapped_saturating_safe_volume_mul(safe_volume(20), safe_volume(6)),
        100,
    );
    assert_eq!(raw_saturating_balance_add(-40, -30), -50);
    assert_eq!(
        wrapped_saturating_balance_add(balance(-40), balance(-30)),
        -50
    );
    assert_eq!(raw_saturating_balance_mul(-10, 10), -50);
    assert_eq!(
        wrapped_saturating_balance_mul(balance(-10), balance(10)),
        -50
    );
    assert_eq!(raw_saturating_safe_balance_add(40, 30), 50);
    assert_eq!(
        wrapped_saturating_safe_balance_add(safe_balance(40), safe_balance(30)),
        50,
    );
    assert_eq!(raw_saturating_safe_balance_mul(7, -3), -21);
    assert_eq!(
        wrapped_saturating_safe_balance_mul(safe_balance(7), safe_balance(-3)),
        -21,
    );
}
