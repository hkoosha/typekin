//! Exercise the default facet's methods explicitly: method syntax could
//! instead pick a stable-const inherent method. They must inline into the
//! hand-written check, and a proven override into the bare operation. `Rescale`
//! calls `proof::internal::hot::rescale` in both modes; the same code should result,
//! and match the hand-written arithmetic of the same map. The
//! facet panics through `Option::expect` with the type's message
//! (the facet crate's `fail`), written out here; the probes that panic take their
//! caller's location (`#[track_caller]`, so the Rust ABI). The code stays safe
//! (`unsafe_code = deny`) on primitive storage: the domains admit zero. The
//! exceptions: `Gauge`, the `Rescale` source, keeps `unsafe_code = allow`,
//! so its `IntDomain` vouches for its hull and its targets
//! map without clamping; and `GaugeEnum`, an enum-storage `Rescale` target,
//! whose map equals `GaugeHalf`'s with the steps clamped, which
//! `GaugeHalf`'s lacks.
#![allow(
    clippy::manual_range_contains,
    clippy::unnecessary_literal_unwrap,
    reason = "raw probes are written as the generated code they are compared with"
)]

use typekin::prelude::*;

#[typekin::integral(
    domain = ..=1000,
    unsafe_code = deny,
    with = core_wrapping,
)]
pub struct Level(u16);

#[typekin::counter(domain = ..=1000, unsafe_code = deny)]
pub struct Turn(u16);

#[typekin::ieee_float(domain = 0.0..=1.0, math = std)]
pub struct Share(f64);

/// Vouches for its hull (`unsafe_code = allow`, the default).
#[typekin::integral(domain = ..=200)]
pub struct Gauge(u8);

#[typekin::integral(
    domain = ..=100,
    unsafe_code = deny,
    without = external,
    friend = Rescale for Gauge,
)]
pub struct GaugeHalf(u8);

#[typekin::integral(
    domain = ..=100,
    unsafe_code = deny,
    friend = Rescale for Gauge,
)]
pub struct FacetGaugeHalf(u8);

#[typekin::integral(
    unsafe_code = deny,
    without = external,
    friend = Rescale for Gauge,
)]
pub struct GaugeWide(u128);

#[typekin::integral(unsafe_code = deny, friend = Rescale for Gauge)]
pub struct FacetGaugeWide(u128);

/// Enum storage (`unsafe_code = allow`): the map's result lies in the hull,
/// so the storage's range test folds away.
#[typekin::integral(domain = ..=100, friend = Rescale for Gauge)]
pub struct GaugeEnum(u8);

/// `Option::expect`'s panic with `message`, as the facet crate's `fail` writes it.
#[inline(always)]
#[track_caller]
fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_wrapping_add(
    lhs: u16,
    rhs: u16,
) -> u16 {
    let value = lhs.wrapping_add(rhs);
    if value <= 1000 {
        return value;
    }
    fail("Level: operation result not in ..=1000");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_wrapping_add(
    lhs: Level,
    rhs: Level,
) -> u16 {
    return CoreWrapping::wrapping_add(lhs, rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_checked_wrapping_sub(
    lhs: u16,
    rhs: u16,
) -> Option<u16> {
    let value = lhs.wrapping_sub(rhs);
    if value <= 1000 {
        return Some(value);
    }
    return None;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_checked_wrapping_sub(
    lhs: Level,
    rhs: Level,
) -> Option<u16> {
    return CoreWrapping::checked_wrapping_sub(lhs, rhs).map(Level::raw);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_leading_zeros(it: u16) -> u32 {
    return it.leading_zeros();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_leading_zeros(it: Level) -> u32 {
    return CoreBits::leading_zeros(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_midpoint(
    lhs: u16,
    rhs: u16,
) -> u16 {
    return lhs.midpoint(rhs);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_midpoint(
    lhs: Level,
    rhs: Level,
) -> u16 {
    return CoreMath::midpoint(lhs, rhs).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_into_i16(it: u16) -> i16 {
    return it as i16;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_into_i16(it: Level) -> i16 {
    return IntoI16::into_i16(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_try_into_u8(it: u16) -> Result<u8, ()> {
    let narrow = it as u8;
    if narrow as u16 == it {
        return Ok(narrow);
    }
    return Err(());
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_try_into_u8(it: Level) -> Result<u8, ()> {
    return TryIntoPrim::try_into_u8(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_next(it: u16) -> u16 {
    let Some(value) = it.checked_add(1)
    else {
        fail("Turn: arithmetic overflow");
    };
    if value > 1000 {
        fail("Turn: operation result not in ..=1000");
    }
    return value;
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_next(it: Turn) -> u16 {
    return Counter::next(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_float_recip(it: f64) -> f64 {
    let value = it.recip();
    if value >= 0.0 && value <= 1.0 {
        return value;
    }
    fail("Share: operation result not in 0.0..=1.0");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_float_recip(it: Share) -> f64 {
    return CoreFloat::recip(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_float_sqrt(it: f64) -> f64 {
    let value = it.sqrt();
    if value >= 0.0 && value <= 1.0 {
        return value;
    }
    fail("Share: operation result not in 0.0..=1.0");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_float_sqrt(it: Share) -> f64 {
    return FloatMathNonConst::sqrt(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_rescale_half(it: Gauge) -> u8 {
    return GaugeHalf::rescale(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_rescale_half(it: Gauge) -> u8 {
    return FacetGaugeHalf::rescale(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_rescale_wide(it: Gauge) -> u128 {
    return GaugeWide::rescale(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_rescale_wide(it: Gauge) -> u128 {
    return FacetGaugeWide::rescale(it).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rescale_primitive(it: Gauge) -> u8 {
    return GaugeHalf::rescale(it).raw();
}

/// `GaugeHalf`'s map written by hand: the source value times the target's
/// span over the source's, rounded half up, in `u32` as the map computes
/// it.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rescale_written(it: Gauge) -> u8 {
    let product = u32::from(it.raw()) * 100;
    let (quotient, remainder) = (product / 200, product % 200);
    let rest = 200 - remainder;
    let up = (remainder > rest) | (remainder == rest);
    return (quotient + u32::from(up)) as u8;
}

/// A primitive-storage target's map with its steps clamped to the target's
/// span: what an enum-storage target emits, and what a primitive-storage
/// one does not.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rescale_enum(it: Gauge) -> u8 {
    return GaugeHalf::rescale(it).raw().min(100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rescale_enum(it: Gauge) -> u8 {
    return GaugeEnum::rescale(it).raw();
}

pub fn main() {
    let (low, high) = (Level::try_make(300).unwrap(), Level::make_clamped(900));
    let share = Share::try_make(1.0).unwrap();
    let (odd, top) =
        (Gauge::try_make(101).unwrap(), Gauge::try_make(200).unwrap());
    assert_eq!(raw_facet_wrapping_add(300, 400), 700);
    assert_eq!(wrapped_facet_wrapping_add(low, low), 600);
    assert_eq!(raw_facet_checked_wrapping_sub(300, 900), None);
    assert_eq!(wrapped_facet_checked_wrapping_sub(low, high), None);
    assert_eq!(raw_facet_leading_zeros(300), 7);
    assert_eq!(wrapped_facet_leading_zeros(low), 7);
    assert_eq!(raw_facet_midpoint(300, 900), 600);
    assert_eq!(wrapped_facet_midpoint(low, high), 600);
    // The signed cast is an identity at the machine level. Keep both
    // function pointers live even if LLVM sees through `inline(never)`.
    let raw = core::hint::black_box(raw_facet_into_i16 as fn(u16) -> i16);
    let wrapped =
        core::hint::black_box(wrapped_facet_into_i16 as fn(Level) -> i16);
    assert_eq!(raw(900), 900);
    assert_eq!(wrapped(high), 900);
    assert_eq!(raw_facet_try_into_u8(300), Err(()));
    assert_eq!(wrapped_facet_try_into_u8(low), Err(()));
    assert_eq!(raw_facet_next(7), 8);
    assert_eq!(wrapped_facet_next(Turn::try_make(7).unwrap()), 8);
    assert_eq!(raw_facet_float_recip(1.0), 1.0);
    assert_eq!(wrapped_facet_float_recip(share), 1.0);
    assert_eq!(raw_facet_float_sqrt(1.0), 1.0);
    assert_eq!(wrapped_facet_float_sqrt(share), 1.0);
    assert_eq!(raw_facet_rescale_half(odd), 51);
    assert_eq!(wrapped_facet_rescale_half(odd), 51);
    assert_eq!(raw_facet_rescale_wide(top), u128::MAX);
    assert_eq!(wrapped_facet_rescale_wide(top), u128::MAX);
    assert_eq!(wrapped_facet_rescale_wide(odd), raw_facet_rescale_wide(odd));
    assert_eq!(wrapped_rescale_primitive(odd), 51);
    assert_eq!(raw_rescale_enum(odd), 51);
    assert_eq!(wrapped_rescale_enum(odd), 51);
    for raw in 0..=200 {
        let gauge = Gauge::try_make(raw).unwrap();
        assert_eq!(
            raw_rescale_written(gauge),
            wrapped_rescale_primitive(gauge),
            "{raw}"
        );
    }
}
