//! Call the default facet's `FlagSet` methods explicitly, not their
//! stable-const inherent counterparts. They must inline
//! into the code a hand-written operation gives. Validation fails through
//! the facet crate's `fail`, written out here; the probes that panic take their
//! caller's location. The code stays safe (`unsafe_code = deny`) on
//! primitive storage.
#![allow(
    clippy::unnecessary_literal_unwrap,
    reason = "raw probes are written as the generated code they are compared with"
)]

use typekin::prelude::*;

#[typekin::bitflag(repr = u8, unsafe_code = deny)]
pub enum Kind {
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

#[typekin::bitflag(repr = u8, unsafe_code = deny, integral = [domain = 0..=3])]
pub enum SmallKind {
    Low = 0b01,
    High = 0b10,
}

/// `Option::expect`'s panic with `message`, as the facet crate's `fail` writes it.
#[inline(always)]
#[track_caller]
fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_flags_union(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return lhs | rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_flags_union(
    lhs: KindValue,
    rhs: KindValue,
) -> u8 {
    return FlagSet::bits(FlagSet::union(lhs, rhs));
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_facet_flags_known_bits(it: u8) -> u8 {
    return it & 0b111;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_facet_flags_known_bits(it: KindValue) -> u8 {
    return FlagSet::known_bits(it);
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_facet_flags_retain(bits: u8) -> u8 {
    if bits <= 3 {
        return bits;
    }
    fail("SmallKindValue: value not in 0..=3");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_facet_flags_retain(bits: u8) -> u8 {
    return FlagSet::bits(<SmallKindValue as FlagSet>::from_bits_retain(bits));
}

pub fn main() {
    let (read, write) = (Kind::Read.into_value(), Kind::Write.into_value());
    assert_eq!(raw_facet_flags_union(1, 2), 3);
    assert_eq!(wrapped_facet_flags_union(read, write), 3);
    assert_eq!(raw_facet_flags_known_bits(0b1011), 0b011);
    assert_eq!(
        wrapped_facet_flags_known_bits(KindValue::from_bits_retain(0b1011)),
        0b011
    );
    assert_eq!(raw_facet_flags_retain(3), 3);
    assert_eq!(wrapped_facet_flags_retain(3), 3);
}
