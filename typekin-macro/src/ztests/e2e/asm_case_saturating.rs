//! `saturating` (ADR 0016): an operator is the primitive's `saturating_*`
//! clamped into the domain, built without validation. `wrapped_*` is
//! typekin's, `raw_*` and `raw_*_assumed` write it by hand. In safe code
//! (`SATURATING_SAFE`), typekin's code on primitive storage equals `raw_*` at
//! every opt-level. With `TYPEKIN_TEST_FLAGS=unsafe__always_required` (`SATURATING`), the
//! reads of the automatic enum storage tell LLVM the domain, which `raw_*_assumed`
//! assumes: equal from opt-level 2; below, LLVM keeps the storage's write
//! test of the clamped result. Each bound is an assumption of its own: when LLVM
//! uses one that joins two with `&&` depends on the rest of the crate.

use core::hint::assert_unchecked;

/// Enum storage over `1..=100` with `unsafe`. Without, the primitive rather
/// than `NonZero`, so that reads tell LLVM nothing.
#[typekin::saturating(
    domain = 1..=100,
    without = [non_zero],
)]
pub struct SatVolume(u8);

/// Enum storage over `-50..=50` with `unsafe`, the primitive without.
#[typekin::saturating(domain = -50..=50)]
pub struct SatBalance(i16);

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
pub extern "C" fn raw_saturating_volume_add_assumed(
    lhs: u8,
    rhs: u8,
) -> u8 {
    // SAFETY: the caller passes values in `1..=100`.
    unsafe {
        assert_unchecked(lhs >= 1);
        assert_unchecked(lhs <= 100);
    };
    // SAFETY: as above.
    unsafe {
        assert_unchecked(rhs >= 1);
        assert_unchecked(rhs <= 100);
    };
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
pub extern "C" fn raw_saturating_volume_mul_assumed(
    lhs: u8,
    rhs: u8,
) -> u8 {
    // SAFETY: the caller passes values in `1..=100`.
    unsafe {
        assert_unchecked(lhs >= 1);
        assert_unchecked(lhs <= 100);
    };
    // SAFETY: as above.
    unsafe {
        assert_unchecked(rhs >= 1);
        assert_unchecked(rhs <= 100);
    };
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
pub extern "C" fn raw_saturating_volume_add(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return clamp_u8(lhs.saturating_add(rhs), 1, 100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_volume_mul(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return clamp_u8(lhs.saturating_mul(rhs), 1, 100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_balance_add_assumed(
    lhs: i16,
    rhs: i16,
) -> i16 {
    // SAFETY: the caller passes values in `-50..=50`.
    unsafe {
        assert_unchecked(lhs >= -50);
        assert_unchecked(lhs <= 50);
    };
    // SAFETY: as above.
    unsafe {
        assert_unchecked(rhs >= -50);
        assert_unchecked(rhs <= 50);
    };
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
pub extern "C" fn raw_saturating_balance_mul_assumed(
    lhs: i16,
    rhs: i16,
) -> i16 {
    // SAFETY: the caller passes values in `-50..=50`.
    unsafe {
        assert_unchecked(lhs >= -50);
        assert_unchecked(lhs <= 50);
    };
    // SAFETY: as above.
    unsafe {
        assert_unchecked(rhs >= -50);
        assert_unchecked(rhs <= 50);
    };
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
pub extern "C" fn raw_saturating_balance_add(
    lhs: i16,
    rhs: i16,
) -> i16 {
    return clamp_i16(lhs.saturating_add(rhs), -50, 50);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_saturating_balance_mul(
    lhs: i16,
    rhs: i16,
) -> i16 {
    return clamp_i16(lhs.saturating_mul(rhs), -50, 50);
}

fn volume(raw: u8) -> SatVolume {
    return match SatVolume::try_make(raw) {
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

pub fn main() {
    assert_eq!(raw_saturating_volume_add(90, 20), 100);
    assert_eq!(raw_saturating_volume_add_assumed(90, 20), 100);
    assert_eq!(wrapped_saturating_volume_add(volume(90), volume(20)), 100);
    assert_eq!(raw_saturating_volume_mul(20, 3), 60);
    assert_eq!(raw_saturating_volume_mul_assumed(20, 3), 60);
    assert_eq!(wrapped_saturating_volume_mul(volume(20), volume(3)), 60);
    assert_eq!(wrapped_saturating_volume_mul(volume(20), volume(6)), 100);
    assert_eq!(raw_saturating_balance_add(-40, -30), -50);
    assert_eq!(raw_saturating_balance_add_assumed(-40, -30), -50);
    assert_eq!(
        wrapped_saturating_balance_add(balance(-40), balance(-30)),
        -50
    );
    assert_eq!(wrapped_saturating_balance_add(balance(40), balance(30)), 50);
    assert_eq!(raw_saturating_balance_mul(-10, 10), -50);
    assert_eq!(raw_saturating_balance_mul_assumed(-10, 10), -50);
    assert_eq!(
        wrapped_saturating_balance_mul(balance(-10), balance(10)),
        -50
    );
    assert_eq!(wrapped_saturating_balance_mul(balance(7), balance(-3)), -21);
}
