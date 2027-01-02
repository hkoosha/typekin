//! Whether every text of one type is valid for another.

use core::ops::RangeInclusive;

use crate::v1::TextDomain;
use crate::v1::internal::hot::same;

/// Whether one of `ranges` contains everything from `lo` to `hi`. `ranges` must
/// be sorted.
#[must_use]
const fn holds(
    ranges: &[RangeInclusive<u32>],
    lo: u32,
    hi: u32,
) -> bool {
    let mut index = 0;
    while index < ranges.len() && *ranges[index].end() < hi {
        index += 1;
    }
    return index < ranges.len() && *ranges[index].start() <= lo;
}

/// Whether `value` has an allowed length, has only allowed characters and, if
/// there is a list, is on it.
// FIXME: decode with `str::chars` once constants can iterate.
#[must_use]
const fn admits<T>(
    target: &TextDomain<T>,
    value: &str,
) -> bool {
    let len = value.len() as u64;
    if len < target.length().start || len > target.length().last {
        return false;
    }

    if let Some(values) = target.values() {
        let mut index = 0;
        while index < values.len() && !same(value, values[index]) {
            index += 1;
        }
        if index == values.len() {
            return false;
        }
    }

    // A `str` is valid UTF-8.
    let bytes = value.as_bytes();
    let mut offset = 0;
    while offset < bytes.len() {
        let byte = bytes[offset];
        offset += 1;

        let mut code = byte as u32;
        if !byte.is_ascii() {
            let width = byte.leading_ones() as usize;
            code &= 0x7f >> width;
            let end = offset + width - 1;
            while offset < end {
                code = (code << 6) | (bytes[offset] as u32 & 0x3f);
                offset += 1;
            }
        }
        if !holds(target.chars(), code, code) {
            return false;
        }
    }

    return true;
}

/// Whether every text of `source` has an allowed length, has only allowed
/// characters and is on the list of `target`, so that these checks can be
/// skipped.
///
/// This says nothing about your own functions and `parsed`, so they always run.
/// It also doesn't check whether `source` promises that its domain is right.
#[must_use]
pub const fn implies<T, U>(
    source: &TextDomain<T>,
    target: &TextDomain<U>,
) -> bool {
    if let Some(values) = source.values() {
        let mut index = 0;
        while index < values.len() {
            if !admits(target, values[index]) {
                return false;
            }
            index += 1;
        }
        return true;
    }

    if target.values().is_some()
        || source.length().start < target.length().start
        || source.length().last > target.length().last
    {
        return false;
    }

    // There is always a gap between two ranges of the target, so a source range
    // must fit into a single one.
    let chars = source.chars();
    let mut index = 0;
    while index < chars.len() {
        if !holds(target.chars(), *chars[index].start(), *chars[index].end()) {
            return false;
        }
        index += 1;
    }
    return true;
}
