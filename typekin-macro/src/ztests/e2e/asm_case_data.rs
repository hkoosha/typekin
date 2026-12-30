//! Probe pairs with the same instructions that read different data: the
//! control that the comparison sees which data an instruction refers to. No
//! typekin type takes part.

static RAW_TABLE: [u32; 8] = [
    3,
    1,
    4,
    1,
    5,
    9,
    2,
    6,
];

static WRAPPED_TABLE: [u32; 8] = [
    2,
    7,
    1,
    8,
    2,
    8,
    1,
    8,
];

/// A table lookup: an address in `.rodata`.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_data_table(index: usize) -> u32 {
    return RAW_TABLE[index & 7];
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_data_table(index: usize) -> u32 {
    return WRAPPED_TABLE[index & 7];
}

/// A float literal: a constant that i686 reads from a pool.
#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn raw_data_literal(value: f64) -> f64 {
    return value * 0.3;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub extern "C" fn wrapped_data_literal(value: f64) -> f64 {
    return value * 0.7;
}

pub fn main() {
    let (index, value) = (1, 1.0);
    assert_eq!(raw_data_table(index), 1);
    assert_eq!(wrapped_data_table(index), 7);
    assert_eq!(raw_data_literal(value), 0.3);
    assert_eq!(wrapped_data_literal(value), 0.7);
}
