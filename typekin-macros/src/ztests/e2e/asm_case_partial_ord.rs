//! Core's default `PartialOrd::ge`, which goes through `partial_cmp`,
//! against the raw comparison: the reason typekin writes `lt`, `le`, `gt`,
//! and `ge` itself (ADR 0019). No typekin type takes part; each wrapper is
//! hand-written and implements `partial_cmp` alone, so `>=` is core's
//! default. The probes take `rhs` first, so their bodies differ from the
//! `ge` probes of `my_f32` and `my_f64`.

use core::cmp::Ordering;

#[derive(Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct CoreDefaultF32(f32);

impl PartialOrd for CoreDefaultF32 {
    #[inline(always)]
    fn partial_cmp(
        &self,
        rhs: &Self,
    ) -> Option<Ordering> {
        return self.0.partial_cmp(&rhs.0);
    }
}

#[derive(Clone, Copy, PartialEq)]
#[repr(transparent)]
pub struct CoreDefaultF64(f64);

impl PartialOrd for CoreDefaultF64 {
    #[inline(always)]
    fn partial_cmp(
        &self,
        rhs: &Self,
    ) -> Option<Ordering> {
        return self.0.partial_cmp(&rhs.0);
    }
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_core_default_ge_f32(
    rhs: f32,
    lhs: f32,
) -> bool {
    return lhs >= rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_core_default_ge_f32(
    rhs: CoreDefaultF32,
    lhs: CoreDefaultF32,
) -> bool {
    return lhs >= rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_core_default_ge_f64(
    rhs: f64,
    lhs: f64,
) -> bool {
    return lhs >= rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_core_default_ge_f64(
    rhs: CoreDefaultF64,
    lhs: CoreDefaultF64,
) -> bool {
    return lhs >= rhs;
}

pub fn main() {
    let values = [
        -1.5,
        -0.0,
        0.0,
        2.0,
        f64::INFINITY,
        f64::NAN,
    ];
    for lhs in values {
        for rhs in values {
            assert_eq!(
                wrapped_core_default_ge_f64(
                    CoreDefaultF64(rhs),
                    CoreDefaultF64(lhs)
                ),
                raw_core_default_ge_f64(rhs, lhs)
            );
            let (lhs, rhs) = (lhs as f32, rhs as f32);
            assert_eq!(
                wrapped_core_default_ge_f32(
                    CoreDefaultF32(rhs),
                    CoreDefaultF32(lhs)
                ),
                raw_core_default_ge_f32(rhs, lhs)
            );
        }
    }
}
