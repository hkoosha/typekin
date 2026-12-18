use typekin::prelude::*;

#[typekin::integral]
pub struct MyU32(u32);

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_add_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs + rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_add_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    return lhs + rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_map_add_u32(
    value: u32,
    rhs: u32,
) -> u32 {
    return value + rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_map_add_u32(
    value: MyU32,
    rhs: u32,
) -> MyU32 {
    return value.map(|raw| raw + rhs);
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_try_map_add_u32(
    value: u32,
    rhs: u32,
) -> Result<u32, u32> {
    return Ok(value + rhs);
}

#[allow(improper_ctypes_definitions)]
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_try_map_add_u32(
    value: MyU32,
    rhs: u32,
) -> Result<MyU32, u32> {
    return value.try_map(|raw| raw + rhs);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_sub_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs - rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_sub_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    return lhs - rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_mul_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs * rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_mul_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    return lhs * rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn raw_div_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    // SAFETY: callers must keep the div/rem hot-path probe in its valid domain.
    unsafe { core::hint::assert_unchecked(rhs != 0) };
    return lhs / rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn wrapped_div_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    // SAFETY: callers must keep the div/rem hot-path probe in its valid domain.
    unsafe { core::hint::assert_unchecked(rhs.raw() != 0) };
    return lhs / rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn raw_rem_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    // SAFETY: callers must keep the div/rem hot-path probe in its valid domain.
    unsafe { core::hint::assert_unchecked(rhs != 0) };
    return lhs % rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub unsafe extern "C" fn wrapped_rem_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    // SAFETY: callers must keep the div/rem hot-path probe in its valid domain.
    unsafe { core::hint::assert_unchecked(rhs.raw() != 0) };
    return lhs % rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_bitand_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs & rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_bitand_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    return lhs & rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_bitor_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs | rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_bitor_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    return lhs | rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_bitxor_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs ^ rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_bitxor_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> MyU32 {
    return lhs ^ rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_not_u32(value: u32) -> u32 {
    return !value;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_not_u32(value: MyU32) -> MyU32 {
    return !value;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_shl_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs << rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_shl_u32(
    lhs: MyU32,
    rhs: u32,
) -> MyU32 {
    return lhs << rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_shr_u32(
    lhs: u32,
    rhs: u32,
) -> u32 {
    return lhs >> rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_shr_u32(
    lhs: MyU32,
    rhs: u32,
) -> MyU32 {
    return lhs >> rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_lt_u32(
    lhs: u32,
    rhs: u32,
) -> bool {
    return lhs < rhs;
}

/// The derived `PartialOrd`: `<` is core's default through `partial_cmp`.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_lt_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> bool {
    return lhs < rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_ge_u32(
    lhs: u32,
    rhs: u32,
) -> bool {
    return lhs >= rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_ge_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> bool {
    return lhs >= rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_cmp_u32(
    lhs: u32,
    rhs: u32,
) -> core::cmp::Ordering {
    return lhs.cmp(&rhs);
}

/// The derived `Ord`.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_cmp_u32(
    lhs: MyU32,
    rhs: MyU32,
) -> core::cmp::Ordering {
    return lhs.cmp(&rhs);
}

pub fn main() {
    let lhs = 0b1101_0110u32;
    let rhs = 0b0011_1011u32;
    let shift = 3u32;
    let lhs_wrapped = MyU32::make(lhs);
    let rhs_wrapped = MyU32::make(rhs);

    assert_eq!(
        wrapped_add_u32(lhs_wrapped, rhs_wrapped).raw(),
        raw_add_u32(lhs, rhs)
    );
    assert_eq!(
        wrapped_map_add_u32(lhs_wrapped, rhs).raw(),
        raw_map_add_u32(lhs, rhs),
    );
    assert_eq!(
        wrapped_try_map_add_u32(lhs_wrapped, rhs).map(|value| value.raw()),
        raw_try_map_add_u32(lhs, rhs),
    );
    assert_eq!(
        wrapped_sub_u32(lhs_wrapped, rhs_wrapped).raw(),
        raw_sub_u32(lhs, rhs)
    );
    assert_eq!(
        wrapped_mul_u32(lhs_wrapped, rhs_wrapped).raw(),
        raw_mul_u32(lhs, rhs)
    );
    // SAFETY: rhs is a nonzero constant in this fixture smoke check.
    unsafe {
        assert_eq!(
            wrapped_div_u32(lhs_wrapped, rhs_wrapped).raw(),
            raw_div_u32(lhs, rhs)
        );
        assert_eq!(
            wrapped_rem_u32(lhs_wrapped, rhs_wrapped).raw(),
            raw_rem_u32(lhs, rhs)
        );
    }
    assert_eq!(
        wrapped_bitand_u32(lhs_wrapped, rhs_wrapped).raw(),
        raw_bitand_u32(lhs, rhs)
    );
    assert_eq!(
        wrapped_bitor_u32(lhs_wrapped, rhs_wrapped).raw(),
        raw_bitor_u32(lhs, rhs)
    );
    assert_eq!(
        wrapped_bitxor_u32(lhs_wrapped, rhs_wrapped).raw(),
        raw_bitxor_u32(lhs, rhs)
    );
    assert_eq!(wrapped_not_u32(lhs_wrapped).raw(), raw_not_u32(lhs));
    assert_eq!(
        wrapped_shl_u32(lhs_wrapped, shift).raw(),
        raw_shl_u32(lhs, shift)
    );
    assert_eq!(
        wrapped_shr_u32(lhs_wrapped, shift).raw(),
        raw_shr_u32(lhs, shift)
    );
    assert_eq!(
        wrapped_lt_u32(lhs_wrapped, rhs_wrapped),
        raw_lt_u32(lhs, rhs)
    );
    assert_eq!(
        wrapped_ge_u32(lhs_wrapped, rhs_wrapped),
        raw_ge_u32(lhs, rhs)
    );
    assert_eq!(
        wrapped_cmp_u32(lhs_wrapped, rhs_wrapped),
        raw_cmp_u32(lhs, rhs)
    );
}
