//! `with = rt` beyond integers: a bitflag value's `FlagSet` defaults and a
//! duration's `UnitDuration` defaults inline into the code a hand-written
//! operation gives. Validation fails through the runtime's `fail`, written
//! out here; the probes that panic take their caller's location. The code
//! stays safe (`unsafe_code = deny`) on primitive storage.

use core::time::Duration;

use typekin::rt::prelude::*;

#[typekin::bitflag(repr = u8, unsafe_code = deny, with = rt)]
pub enum Kind {
    Read = 0b001,
    Write = 0b010,
    Exec = 0b100,
}

#[typekin::bitflag(repr = u8, unsafe_code = deny, with = rt, integral = [domain = 0..=3])]
pub enum SmallKind {
    Low = 0b01,
    High = 0b10,
}

#[typekin::duration(unit = secs, domain = 1..=60, with = rt)]
pub struct Span(Duration);

/// `Option::expect`'s panic with `message`, as the runtime's `fail` writes it.
#[inline(always)]
#[track_caller]
fn fail(message: &'static str) -> ! {
    match Option::<core::convert::Infallible>::None.expect(message) {}
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rt_flags_union(
    lhs: u8,
    rhs: u8,
) -> u8 {
    return lhs | rhs;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rt_flags_union(
    lhs: KindValue,
    rhs: KindValue,
) -> u8 {
    return lhs.union(rhs).bits();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rt_flags_known_bits(it: u8) -> u8 {
    return it & 0b111;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rt_flags_known_bits(it: KindValue) -> u8 {
    return it.known_bits();
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn raw_rt_flags_retain(bits: u8) -> u8 {
    if bits <= 3 {
        return bits;
    }
    fail("SmallKindValue: value not in 0..=3");
}

#[unsafe(no_mangle)]
#[inline(never)]
#[track_caller]
pub fn wrapped_rt_flags_retain(bits: u8) -> u8 {
    return SmallKindValue::from_bits_retain(bits).bits();
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn raw_rt_duration_checked_add(
    lhs: Duration,
    rhs: Duration,
) -> Option<u64> {
    let sum = lhs.as_secs().checked_add(rhs.as_secs())?;
    if (1..=60).contains(&sum) {
        return Some(sum);
    }
    return None;
}

#[unsafe(no_mangle)]
#[inline(never)]
pub fn wrapped_rt_duration_checked_add(
    lhs: Span,
    rhs: Span,
) -> Option<u64> {
    return lhs.checked_add(rhs).map(Span::count);
}

pub fn main() {
    let (read, write) = (Kind::Read.into_value(), Kind::Write.into_value());
    let span = Span::try_from_count(20).unwrap();
    assert_eq!(raw_rt_flags_union(1, 2), 3);
    assert_eq!(wrapped_rt_flags_union(read, write), 3);
    assert_eq!(raw_rt_flags_known_bits(0b1011), 0b011);
    assert_eq!(
        wrapped_rt_flags_known_bits(KindValue::from_bits_retain(0b1011)),
        0b011
    );
    assert_eq!(raw_rt_flags_retain(3), 3);
    assert_eq!(wrapped_rt_flags_retain(3), 3);
    assert_eq!(
        raw_rt_duration_checked_add(
            Duration::from_secs(20),
            Duration::from_secs(20)
        ),
        Some(40)
    );
    assert_eq!(wrapped_rt_duration_checked_add(span, span), Some(40));
}
