//! `enforcement`, built as the fixture crate builds: without debug
//! assertions or overflow checks. `strict` checks first and panics with its
//! own literal, written out here; `lax` leaves only the raw operation, and a
//! NaN-free float its NaN test. Probes that panic take their caller's
//! location (`#[track_caller]`, so the Rust ABI): a location of their own
//! would differ per function. Where the domain proves `strict`'s check
//! cannot fail, the operation is the bare wrapping one: no test is left.

#[typekin::integral(enforcement = strict)]
pub struct StrictWide(i64);

#[typekin::wrapping(enforcement = strict)]
pub struct StrictCycle(u8);

#[typekin::integral(enforcement = lax, domain = ..=100)]
pub struct LaxPct(u8);

#[typekin::sequential(enforcement = lax)]
pub struct LaxSerial(u32);

#[typekin::float(enforcement = lax, domain = 0.0..=1.0)]
pub struct LaxFraction(f64);

/// Safe code (`unsafe_code = deny`): the probes compare the safe forms.
#[typekin::integral(
    enforcement = strict,
    domain = -100..=100,
    unsafe_code = deny,
)]
pub struct StrictSymmetric(i32);

/// Operators output the raw result, so the probe shows the division alone.
#[typekin::integral(
    enforcement = strict,
    domain = 1..=1000,
    produce = u32,
    unsafe_code = deny,
)]
pub struct StrictDivisor(u32);

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_strict_add(
    lhs: i64,
    rhs: i64,
) -> i64 {
    return match lhs.checked_add(rhs) {
        Some(value) => value,
        None => {
            panic!(
                "StrictWide: operation has no result (overflow or division by zero)"
            )
        }
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_strict_add(
    lhs: StrictWide,
    rhs: StrictWide,
) -> i64 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_strict_div(
    lhs: i64,
    rhs: i64,
) -> i64 {
    return match lhs.checked_div(rhs) {
        Some(value) => value,
        None => {
            panic!(
                "StrictWide: operation has no result (overflow or division by zero)"
            )
        }
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_strict_div(
    lhs: StrictWide,
    rhs: StrictWide,
) -> i64 {
    return (lhs / rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_strict_wrapping_rem(
    lhs: u8,
    rhs: u8,
) -> u8 {
    if rhs == 0 {
        panic!(
            "StrictCycle: operation has no result (overflow or division by zero)"
        );
    }
    return lhs.wrapping_rem(rhs);
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_strict_wrapping_rem(
    lhs: StrictCycle,
    rhs: StrictCycle,
) -> u8 {
    return (lhs % rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_lax_mul(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return lhs * rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_lax_mul(
    lhs: LaxPct,
    rhs: LaxPct,
) -> u8 {
    return (lhs * rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_lax_sequential_sub(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return (lhs - rhs) ^ lhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_lax_sequential_sub(
    lhs: LaxSerial,
    rhs: LaxSerial,
) -> u32 {
    return (lhs - rhs).raw() ^ lhs.raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_lax_float_add(
    lhs: f64,
    rhs: f64,
) -> f64 {
    let value = lhs + rhs;
    if value.is_nan() {
        panic!("LaxFraction: value not in 0.0..=1.0");
    }
    return value;
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_lax_float_add(
    lhs: LaxFraction,
    rhs: LaxFraction,
) -> f64 {
    return (lhs + rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_strict_proven_neg(
    value: i32,
    mask: i32,
) -> i32 {
    return value.wrapping_neg() ^ mask;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_strict_proven_neg(
    value: StrictSymmetric,
    mask: i32,
) -> i32 {
    return (-value).raw() ^ mask;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_strict_non_zero_div(
    lhs: core::num::NonZeroU32,
    rhs: core::num::NonZeroU32,
    mask: u32,
) -> u32 {
    // The bare `wrapping_div`: the divisor's storage tells LLVM it is not
    // zero, so neither probe keeps a zero test.
    return lhs.get().wrapping_div(rhs.get()) ^ mask;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_strict_non_zero_div(
    lhs: StrictDivisor,
    rhs: StrictDivisor,
    mask: u32,
) -> u32 {
    return (lhs / rhs) ^ mask;
}

fn pct(raw: u8) -> LaxPct {
    return match LaxPct::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn fraction(raw: f64) -> LaxFraction {
    return match LaxFraction::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn symmetric(raw: i32) -> StrictSymmetric {
    return match StrictSymmetric::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

fn divisor(raw: u32) -> StrictDivisor {
    return match StrictDivisor::try_make(raw) {
        Ok(value) => value,
        Err(_) => unreachable!(),
    };
}

pub fn main() {
    assert_eq!(raw_strict_add(1, 2), 3);
    assert_eq!(
        wrapped_strict_add(StrictWide::make(1), StrictWide::make(2)),
        3
    );
    assert_eq!(raw_strict_div(-7, 2), -3);
    assert_eq!(
        wrapped_strict_div(StrictWide::make(-7), StrictWide::make(2)),
        -3,
    );
    assert_eq!(raw_strict_wrapping_rem(7, 4), 3);
    assert_eq!(
        wrapped_strict_wrapping_rem(StrictCycle::make(7), StrictCycle::make(4)),
        3,
    );
    // Without debug assertions `lax` keeps a result outside the domain.
    assert_eq!(raw_lax_mul(60, 2), 120);
    assert_eq!(wrapped_lax_mul(pct(60), pct(2)), 120);
    // Without debug assertions `lax` leaves `sequential`'s overflow to rustc,
    // which wraps without overflow checks.
    assert_eq!(raw_lax_sequential_sub(0, 1), u32::MAX);
    assert_eq!(
        wrapped_lax_sequential_sub(LaxSerial::make(0), LaxSerial::make(1)),
        u32::MAX,
    );
    // Without debug assertions `lax` keeps a sum outside `0.0..=1.0`.
    assert_eq!(raw_lax_float_add(0.75, 0.5), 1.25);
    assert_eq!(wrapped_lax_float_add(fraction(0.75), fraction(0.5)), 1.25);
    assert_eq!(raw_strict_proven_neg(7, 1), -8);
    assert_eq!(wrapped_strict_proven_neg(symmetric(7), 1), -8);
    let seven = core::num::NonZeroU32::new(7).unwrap();
    let two = core::num::NonZeroU32::new(2).unwrap();
    assert_eq!(raw_strict_non_zero_div(seven, two, 1), 2);
    assert_eq!(wrapped_strict_non_zero_div(divisor(7), divisor(2), 1), 2);
}
