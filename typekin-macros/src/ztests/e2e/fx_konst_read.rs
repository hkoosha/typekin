//! `konst = read` beside `valid` callbacks that are not `const fn`: every
//! declaration compiling shows that nothing calling a callback is `const`.

use core::time::Duration;

pub(crate) fn even(value: u32) -> bool {
    return value % 2 == 0;
}

pub(crate) fn even_step(value: i32) -> bool {
    return value % 2 == 0;
}

pub(crate) fn not_half(value: f64) -> bool {
    return value != 0.5;
}

pub(crate) fn short(text: &str) -> bool {
    return text.len() < 10;
}

pub(crate) fn nonzero(bytes: &[u8; 2]) -> bool {
    return bytes
        != &[
            0,
            0,
        ];
}

#[typekin::integral(
    konst = read,
    valid = even,
    domain = 0..100,
    with = [core_int, fn_next, fn_saturating_next, fn_checked_next],
    without = domain_consts,
    error = EvenError,
)]
pub(crate) struct Even(u32);

#[typekin::sequential(
    konst = read,
    valid = even_step,
    domain = -50..=50,
    with = core_int,
    without = domain_consts,
)]
pub(crate) struct Step(i32);

#[typekin::float(
    konst = read,
    valid = not_half,
    domain = -1.0..=1.0,
    with = core_float,
    without = domain_consts,
)]
pub(crate) struct Unit(f64);

#[typekin::text(konst = read, valid = short)]
pub(crate) struct Short(&'static str);

#[typekin::text(konst = read, parsed = u16)]
pub(crate) struct Port(&'static str);

#[typekin::bytes(konst = read, valid = nonzero)]
pub(crate) struct Pair([u8; 2]);

#[typekin::duration(konst = read, unit = secs, domain = 1..=60)]
pub(crate) struct Secs(Duration);

#[typekin::bitflag(konst = read, repr = u8)]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}
