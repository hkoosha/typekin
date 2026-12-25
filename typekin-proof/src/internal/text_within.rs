//! Whether one text domain fits into another, and the comparison of texts that
//! this and generated code need in constants.

use crate::TextDomain;

/// Whether every text of `source` passes the checks of `target`. Only a vouched
/// source can justify skipping a check. The target describes the checks
/// at ingress, not necessarily what a visible field publishes. Neither
/// `parsed` nor callbacks are part of this implication.
#[must_use]
pub const fn implies<T, U>(
    source: &TextDomain<T>,
    target: &TextDomain<U>,
) -> bool {
    if !source.is_vouched() {
        return false;
    }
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
        || source.length().0 < target.length().0
        || source.length().1 > target.length().1
    {
        return false;
    }

    // Generated target ranges are maximal, so each source range must
    // fit in one. The ranges on both sides are sorted.
    let (from, into) = (source.chars(), target.chars());
    let mut index = 0;
    let mut dest = 0;
    while index < from.len() {
        let (lo, hi) = from[index];
        while dest < into.len() && into[dest].1 < lo {
            dest += 1;
        }
        if dest == into.len() || into[dest].0 > lo || into[dest].1 < hi {
            return false;
        }
        index += 1;
    }
    return true;
}

/// Check a source literal, including its byte length and each Unicode
/// scalar. `str::chars` is not const; `str` guarantees valid UTF-8.
#[must_use]
const fn admits<T>(
    target: &TextDomain<T>,
    value: &str,
) -> bool {
    let len = value.len() as u64;
    if len < target.length().0 || len > target.length().1 {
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
    if matches!(target.chars(), [(0, hi)] if *hi == char::MAX as u32) {
        return true;
    }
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
        let mut index = 0;
        while index < target.chars().len() && target.chars()[index].1 < code {
            index += 1;
        }
        if index == target.chars().len() || target.chars()[index].0 > code {
            return false;
        }
    }
    return true;
}

/// `lhs == rhs`, which stable Rust does not allow in constants.
#[must_use]
#[inline(always)]
pub const fn same(
    lhs: &str,
    rhs: &str,
) -> bool {
    let (lhs, rhs) = (lhs.as_bytes(), rhs.as_bytes());
    if lhs.len() != rhs.len() {
        return false;
    }
    // Without an early exit, LLVM can optimize to compare many bytes at once.
    let mut difference = 0;
    let mut index = 0;
    while index < rhs.len() {
        difference |= lhs[index] ^ rhs[index];
        index += 1;
    }
    return difference == 0;
}
