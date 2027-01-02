//! `Rescale` friends (ADR 0027) call `proof::internal::hot::rescale`, which
//! should compile to the hand-written arithmetic of the same map. Built with
//! `TYPEKIN_TEST_FLAGS=unsafe__always_required`: only there does `Gauge`, the source, vouch
//! for its hull, so that its targets map without clamping the source. Small
//! targets then get enum storage (`GaugeEnum`), whose map clamps its steps;
//! `plain_storage` keeps `GaugeHalf` on the primitive, whose map does not.
//!
//! Probes return a `plain_storage` target itself: `raw()` would assume the
//! hull (U1) and hide a clamp that LLVM could not remove by itself.

use typekin::prelude::*;

/// Vouches for its hull.
#[typekin::integral(domain = ..=200)]
pub struct Gauge(u8);

#[typekin::integral(
    domain = ..=100,
    overlay = plain_storage,
    friend = Rescale for Gauge,
)]
pub struct GaugeHalf(u8);

/// Enum storage: the map's result lies in the hull, so the storage's range
/// test folds away.
#[typekin::integral(
    domain = ..=100,
    friend = Rescale for Gauge,
)]
pub struct GaugeEnum(u8);

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rescale_primitive(it: Gauge) -> GaugeHalf {
    return GaugeHalf::rescale(it);
}

/// `GaugeHalf`'s map written by hand: the source value times the target's
/// span over the source's, rounded half up, in `u32` as the map computes
/// it.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rescale_written(it: Gauge) -> u8 {
    let product = u32::from(it.raw()) * 100;
    return ((product + 100) / 200) as u8;
}

/// A primitive-storage target's map with its steps clamped to the target's
/// span: what an enum-storage target emits, and what a primitive-storage
/// one does not.
#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rescale_enum(it: Gauge) -> u8 {
    // SAFETY: `GaugeHalf` is a transparent `u8`. Unlike `raw()`, this states
    // no hull to LLVM.
    let raw = unsafe {
        core::mem::transmute::<GaugeHalf, u8>(GaugeHalf::rescale(it))
    };
    return raw.min(100);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rescale_enum(it: Gauge) -> u8 {
    return GaugeEnum::rescale(it).raw();
}

pub fn main() {
    let odd = Gauge::try_make(101).unwrap();
    assert_eq!(wrapped_rescale_primitive(odd).raw(), 51);
    assert_eq!(raw_rescale_enum(odd), 51);
    assert_eq!(wrapped_rescale_enum(odd), 51);
    for raw in 0..=200 {
        let gauge = Gauge::try_make(raw).unwrap();
        assert_eq!(
            raw_rescale_written(gauge),
            wrapped_rescale_primitive(gauge).raw(),
            "{raw}"
        );
    }
}
