//! `Step::forward` and `Step::backward` of an `int` range on 128 bits, a
//! width no other case uses: they follow the primitive's own, which wrap
//! where overflow checks are off, as in this crate. The probes pass 128-bit
//! values, which C has no type for; only Rust calls them.

#[typekin::integral(konst = none, profile = step, with = nightly)]
pub struct StepCount(u128);

#[unsafe(no_mangle)]
#[inline(never)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn raw_step_forward(
    start: u128,
    count: usize,
) -> u128 {
    return <u128 as core::iter::Step>::forward(start, count);
}

#[unsafe(no_mangle)]
#[inline(never)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn wrapped_step_forward(
    start: StepCount,
    count: usize,
) -> u128 {
    return <StepCount as core::iter::Step>::forward(start, count).raw();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn raw_step_backward(
    start: u128,
    count: usize,
) -> u128 {
    return <u128 as core::iter::Step>::backward(start, count);
}

#[unsafe(no_mangle)]
#[inline(never)]
#[allow(improper_ctypes_definitions)]
pub extern "C" fn wrapped_step_backward(
    start: StepCount,
    count: usize,
) -> u128 {
    return <StepCount as core::iter::Step>::backward(start, count).raw();
}

pub fn main() {
    assert_eq!(raw_step_forward(u128::MAX, 1), 0);
    assert_eq!(wrapped_step_forward(StepCount::make(u128::MAX), 1), 0);
    assert_eq!(raw_step_backward(0, 1), u128::MAX);
    assert_eq!(wrapped_step_backward(StepCount::make(0), 1), u128::MAX);
}
