//! The text character scan: `try_make` of a `len`- and `chars`-constrained
//! `&'static str` text under `error = ()` (no allocation, no decoding)
//! against a hand-written scan over a 256-entry table of the rejected
//! bytes. `raw_*` is the check as one would write it; `written_*` the same
//! check behind `try_make`'s layers (an `#[inline]` check returning
//! `Result<(), ()>` over an `#[inline(always)]` predicate), which alone
//! change the code at opt-levels 1 and s. `raw_text_scan_mask` tests each
//! byte against a `u128` mask of the accepted ASCII characters, the scan's
//! shape before the table: it must differ.
#![allow(
    clippy::len_zero,
    reason = "raw probes are written as the generated code they are compared with"
)]

#[typekin::text(
    len = 1..=63,
    chars = [ascii_lowercase, ascii_digit, '-'],
    error = (),
)]
pub struct Slug(&'static str);

/// Whether a byte is rejected: `1` unless it is a lowercase ASCII letter, an
/// ASCII digit, or `-`.
const SLUG_REJECTED: [u8; 256] = {
    let mut table = [1; 256];
    let mut byte = 0;
    while byte < 256 {
        let it = byte as u8;
        if it.is_ascii_lowercase() || it.is_ascii_digit() || it == b'-' {
            table[byte] = 0;
        }
        byte += 1;
    }
    table
};

/// The accepted ASCII characters, one bit each.
const SLUG_ACCEPTED: u128 = {
    let mut mask = 1 << b'-';
    let mut byte = b'0';
    while byte <= b'9' {
        mask |= 1 << byte;
        byte += 1;
    }
    let mut byte = b'a';
    while byte <= b'z' {
        mask |= 1 << byte;
        byte += 1;
    }
    mask
};

/// The offset of the first rejected byte.
#[inline]
const fn slug_rejected(it: &str) -> Option<usize> {
    let bytes = it.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if SLUG_REJECTED[bytes[index] as usize] != 0 {
            return Some(index);
        }
        index += 1;
    }
    return None;
}

#[inline(always)]
const fn slug_valid(it: &str) -> bool {
    return 1 <= it.len() && it.len() <= 63 && slug_rejected(it).is_none();
}

#[inline]
const fn slug_check(it: &str) -> Result<(), ()> {
    if slug_valid(it) {
        return Ok(());
    }
    return Err(());
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_text_scan_make(it: &'static str) -> Result<&'static str, ()> {
    if 1 <= it.len() && it.len() <= 63 && slug_rejected(it).is_none() {
        return Ok(it);
    }
    return Err(());
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn written_text_scan_make(it: &'static str) -> Result<&'static str, ()> {
    return match slug_check(it) {
        Ok(()) => Ok(it),
        Err(error) => Err(error),
    };
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_text_scan_mask(it: &'static str) -> Result<&'static str, ()> {
    if !(1 <= it.len() && it.len() <= 63) {
        return Err(());
    }
    for byte in it.bytes() {
        if byte >= 128 || (SLUG_ACCEPTED >> byte) & 1 == 0 {
            return Err(());
        }
    }
    return Ok(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_text_scan_make(it: &'static str) -> Result<Slug, ()> {
    return Slug::try_make(it);
}

pub fn main() {
    let long: &'static str = "a".repeat(64).leak();
    let (slug, upper) = ("a-1", "a-B");
    for it in [
        slug,
        upper,
        long,
        "",
    ] {
        let expected = wrapped_text_scan_make(it).map(Slug::raw);
        assert_eq!(raw_text_scan_make(it), expected, "{it}");
        assert_eq!(written_text_scan_make(it), expected, "{it}");
        assert_eq!(raw_text_scan_mask(it), expected, "{it}");
    }
    assert_eq!(raw_text_scan_make(slug), Ok(slug));
}
