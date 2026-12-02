//! Domain codegen: `raw_*` is the hand-written *normalized* condition (with
//! the same `NonZero` storage where typekin infers it, built as typekin
//! builds it: the safe constructor inside the validated branch, its `None`
//! rejected with the invalid values; an interval's two bounds joined by a
//! non-short-circuit `&`), `written_*` the condition exactly as written,
//! `wrapped_*` typekin's `try_make`. `raw_*` and `written_*` sit behind one
//! `#[inline(always)]` layer as `try_make` does: the layer alone changes
//! the code at opt-levels s and z (the same body is 17 instructions inline
//! and 26 behind it), and the comparison is of the conditions, not of the
//! call. Optimized `raw_*` and `wrapped_*` must be identical, and
//! `wrapped_*` never longer than `written_*`. The code stays safe
//! (`unsafe_code = deny`), on primitive or `NonZero` storage, as the probes
//! are written.

#[typekin::integral(
    domain = (1..12 | 87..) & !{10} & !mul(3),
    unsafe_code = deny,
)]
pub struct Code(u32);

#[typekin::integral(
    domain = (-5..12 | 87..) & !{10} & !mul(3),
    unsafe_code = deny,
)]
pub struct Code64(i64);

#[typekin::integral(domain = mul(2) | 100..=200, unsafe_code = deny)]
pub struct EvenOrBand(u8);

#[typekin::integral(
    domain = (abs in ..=1000) & !mul(7),
    unsafe_code = deny,
)]
pub struct Bounded(i32);

#[typekin::integral(
    domain = (count_ones in {1}) | (rem_euclid(16) in {3}),
    unsafe_code = deny,
    without = domain_consts,
)]
pub struct Bits(u32);

#[typekin::integral(domain = 8..10 | 2..=4, unsafe_code = deny)]
pub struct Unsorted(u32);

#[typekin::integral(domain = 1..5 | 3..10, unsafe_code = deny)]
pub struct Overlapping(u32);

/// The wrapper stores `NonZeroU32` (the domain excludes zero), so the
/// hand-written equivalent builds the same storage.
#[inline(always)]
const fn raw_code_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if (((it >= 1) & (it < 12)) || it >= 87)
        && it != 10
        && it % 3 != 0
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_code(it: u32) -> bool {
    return raw_code_body(it).is_ok();
}

#[inline(always)]
fn written_code_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if ((1..12).contains(&it) || it >= 87)
        && it != 10
        && it % 3 != 0
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_code(it: u32) -> bool {
    return written_code_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_code(raw: u32) -> bool {
    return Code::try_make(raw).is_ok();
}

/// The wrapper stores `NonZeroI64` (the domain excludes zero), so the
/// hand-written equivalent builds the same storage.
#[inline(always)]
const fn raw_code64_body(it: i64) -> Result<core::num::NonZeroI64, i64> {
    if (((it >= -5) & (it < 12)) || it >= 87)
        && it != 10
        && it % 3 != 0
        && let Some(value) = core::num::NonZeroI64::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_code64(it: i64) -> bool {
    return raw_code64_body(it).is_ok();
}

#[inline(always)]
fn written_code64_body(it: i64) -> Result<core::num::NonZeroI64, i64> {
    if ((-5..12).contains(&it) || it >= 87)
        && it != 10
        && it % 3 != 0
        && let Some(value) = core::num::NonZeroI64::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_code64(it: i64) -> bool {
    return written_code64_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_code64(raw: i64) -> bool {
    return Code64::try_make(raw).is_ok();
}

#[inline(always)]
const fn raw_even_or_band_body(it: u8) -> Result<u8, u8> {
    if it % 2 == 0 || ((it >= 100) & (it <= 200)) {
        return Ok(it);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_even_or_band(it: u8) -> bool {
    return raw_even_or_band_body(it).is_ok();
}

#[inline(always)]
fn written_even_or_band_body(it: u8) -> Result<u8, u8> {
    if it % 2 == 0 || (100..=200).contains(&it) {
        return Ok(it);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_even_or_band(it: u8) -> bool {
    return written_even_or_band_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_even_or_band(raw: u8) -> bool {
    return EvenOrBand::try_make(raw).is_ok();
}

/// The wrapper stores `NonZeroI32` (the domain excludes zero), so the
/// hand-written equivalent builds the same storage.
#[inline(always)]
const fn raw_bounded_body(it: i32) -> Result<core::num::NonZeroI32, i32> {
    if it.unsigned_abs() <= 1000
        && it % 7 != 0
        && let Some(value) = core::num::NonZeroI32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_bounded(it: i32) -> bool {
    return raw_bounded_body(it).is_ok();
}

#[inline(always)]
fn written_bounded_body(it: i32) -> Result<core::num::NonZeroI32, i32> {
    if it.unsigned_abs() <= 1000
        && it % 7 != 0
        && let Some(value) = core::num::NonZeroI32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_bounded(it: i32) -> bool {
    return written_bounded_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_bounded(raw: i32) -> bool {
    return Bounded::try_make(raw).is_ok();
}

/// The wrapper stores `NonZeroU32` (the domain excludes zero), so the
/// hand-written equivalent builds the same storage.
#[inline(always)]
const fn raw_bits_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if (it.count_ones() == 1 || it.rem_euclid(16) == 3)
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_bits(it: u32) -> bool {
    return raw_bits_body(it).is_ok();
}

#[inline(always)]
fn written_bits_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if (it.count_ones() == 1 || it.rem_euclid(16) == 3)
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_bits(it: u32) -> bool {
    return written_bits_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_bits(raw: u32) -> bool {
    return Bits::try_make(raw).is_ok();
}

/// The wrapper stores `NonZeroU32` (the domain excludes zero), so the
/// hand-written equivalent builds the same storage.
#[inline(always)]
const fn raw_unsorted_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if (((it >= 2) & (it <= 4)) || ((it >= 8) & (it < 10)))
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_unsorted(it: u32) -> bool {
    return raw_unsorted_body(it).is_ok();
}

#[inline(always)]
fn written_unsorted_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if ((8..10).contains(&it) || (2..=4).contains(&it))
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_unsorted(it: u32) -> bool {
    return written_unsorted_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_unsorted(raw: u32) -> bool {
    return Unsorted::try_make(raw).is_ok();
}

/// The wrapper stores `NonZeroU32` (the domain excludes zero), so the
/// hand-written equivalent builds the same storage.
#[inline(always)]
const fn raw_overlapping_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if (it >= 1) & (it < 10)
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_overlapping(it: u32) -> bool {
    return raw_overlapping_body(it).is_ok();
}

#[inline(always)]
fn written_overlapping_body(it: u32) -> Result<core::num::NonZeroU32, u32> {
    if ((1..5).contains(&it) || (3..10).contains(&it))
        && let Some(value) = core::num::NonZeroU32::new(it)
    {
        return Ok(value);
    }
    return Err(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn written_overlapping(it: u32) -> bool {
    return written_overlapping_body(it).is_ok();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_overlapping(raw: u32) -> bool {
    return Overlapping::try_make(raw).is_ok();
}

pub fn main() {
    for value in 0..=u8::MAX {
        let wrapped = wrapped_even_or_band(value);
        assert_eq!(raw_even_or_band(value), wrapped);
        assert_eq!(written_even_or_band(value), wrapped);

        let wide = u32::from(value);
        let wrapped = wrapped_code(wide);
        assert_eq!(raw_code(wide), wrapped);
        assert_eq!(written_code(wide), wrapped);
        let wrapped = wrapped_bits(wide);
        assert_eq!(raw_bits(wide), wrapped);
        assert_eq!(written_bits(wide), wrapped);
        let wrapped = wrapped_unsorted(wide);
        assert_eq!(raw_unsorted(wide), wrapped);
        assert_eq!(written_unsorted(wide), wrapped);
        let wrapped = wrapped_overlapping(wide);
        assert_eq!(raw_overlapping(wide), wrapped);
        assert_eq!(written_overlapping(wide), wrapped);

        let signed = i64::from(value) - 128;
        let wrapped = wrapped_code64(signed);
        assert_eq!(raw_code64(signed), wrapped);
        assert_eq!(written_code64(signed), wrapped);

        let bounded = i32::from(value) * 9 - 1100;
        let wrapped = wrapped_bounded(bounded);
        assert_eq!(raw_bounded(bounded), wrapped);
        assert_eq!(written_bounded(bounded), wrapped);
    }
}
