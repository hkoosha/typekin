use std::sync::Arc;

use typekin::lit;

use crate::*;

#[typekin::integral(domain = 1..=1023 | 49_152..=65_535)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = -5..=5)]
pub(crate) struct Offset(i8);

/// No domain: every `u16` is valid.
#[typekin::integral]
pub(crate) struct Count(u16);

/// No domain, so `try_make` stays `const`.
#[typekin::integral(without = konst)]
pub(crate) struct RuntimeCount(u16);

#[typekin::integral(domain = 1.., without = konst)]
pub(crate) struct RuntimePort(u16);

#[typekin::integral(domain = 1..=100, overlay = checked)]
pub(crate) struct CheckedLevel(u8);

pub(crate) const fn is_even(raw: u8) -> bool {
    return raw.is_multiple_of(2);
}

#[typekin::integral(domain = self::is_even(_))]
pub(crate) struct Even(u8);

#[typekin::ieee_float(domain = 0.0..=1.0)]
pub(crate) struct Unit(f64);

#[typekin::ieee_float(domain = 0.0..=1.0, without = konst)]
pub(crate) struct RuntimeUnit(f64);

#[typekin::bitflag(repr = u8, integral = [domain = ..=3])]
pub(crate) enum Access {
    Read = 0b01,
    Write = 0b10,
}

#[typekin::packed(repr = u16)]
pub(crate) struct Header {
    #[bits(0..7)]
    pub(crate) level: CheckedLevel,
    #[bit(7)]
    pub(crate) urgent: bool,
}

#[typekin::integral(
    tree = Direction {
        In,
        Out,
    },
    domain = 1..,
)]
pub(crate) struct Tagged<D: Direction>(u32);

#[typekin::integral(domain = 1..)]
pub(crate) struct Labeled<'a, T: ?Sized = (), const SPACE: u8 = 7>(u32)
where
    T: 'a;

pub(crate) fn inferred<D: Direction>() -> Tagged<D> {
    return lit!(const 3 as Tagged<_>);
}

pub(crate) fn outer_parameter<D: Direction>() -> Tagged<D> {
    return lit!(const 4 as Tagged<D>);
}

pub(crate) const HTTPS: Port = lit!(443 as Port);

// -------------------------------------------------------------------------
// Text

#[typekin::text(len = 1..=8, chars = ascii_lowercase)]
pub(crate) struct ChipName(&'static str);

#[typekin::text(domain = {"tcp", "udp"}, error = ProtoError)]
pub(crate) struct Proto(&'static str);

pub(crate) const fn even_len(value: &str) -> bool {
    return value.len().is_multiple_of(2);
}

#[typekin::text(domain = self::even_len(_))]
pub(crate) struct EvenText(&'static str);

#[typekin::text]
pub(crate) struct Note(&'static str);

#[typekin::text(len = 1.., without = konst)]
pub(crate) struct RuntimeText(&'static str);

#[typekin::text(len = 1..)]
pub(crate) struct OwnedText(String);

#[typekin::text(len = 1..)]
pub(crate) struct BoxText(Box<str>);

#[typekin::text(len = 1..)]
pub(crate) struct ArcText(Arc<str>);
