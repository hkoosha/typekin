use crate::*;

#[typekin::integral(domain = ..=100)]
pub(crate) struct Percent(u8);

#[typekin::integral(
    domain = ..=255,
    friend = [
        _(Percent) -> Within,
        _(u8) -> Within,
    ],
)]
pub(crate) struct Byte(u16);

/// `NonZero` storage on both sides.
#[typekin::integral(domain = 1..=1023 | 49_152..)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = 1.., friend = _(Port) -> Within)]
pub(crate) struct Positive16(u16);

pub(crate) const fn is_odd(raw: i8) -> bool {
    return raw % 2 != 0;
}

/// An 8-bit source whose callback only its table captures.
#[typekin::integral(domain = -50..=50, valid = is_odd)]
pub(crate) struct Odd(i8);

pub(crate) const fn is_wide_odd(raw: i32) -> bool {
    return raw % 2 != 0;
}

#[typekin::integral(
    konst = stable,
    domain = -60..=60,
    valid = is_wide_odd,
    friend = _(Odd) -> Within,
)]
pub(crate) struct WideOdd(i32);

#[typekin::integral(domain = mul(6) & ..=60)]
pub(crate) struct Sixes(u32);

#[typekin::integral(domain = mul(2), friend = _(Sixes) -> Within)]
pub(crate) struct Even(u32);

#[typekin::bitflag(integral = [domain = ..=0b111])]
#[repr(u8)]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
    Exec = 4,
}

#[typekin::integral(domain = ..=7, friend = _(ModeValue) -> Within)]
pub(crate) struct ModeBits(u8);

#[typekin::integral(domain = ..=15)]
pub(crate) struct Mask(u8);

#[typekin::bitflag(integral = [friend = _(Mask) -> Within])]
#[repr(u16)]
pub(crate) enum Lane {
    Low = 1,
    High = 256,
}

pub(crate) struct In;

#[typekin::integral(domain = ..=100)]
pub(crate) struct Tagged<D>(u16);

#[typekin::integral(domain = ..=255, friend = _(Tagged<In>) -> Within)]
pub(crate) struct TaggedByte(u32);

#[typekin::integral(domain = ..=1000, friend = _(Tagged<D>) -> Within)]
pub(crate) struct Carried<D>(u32);

#[typekin::integral(
    domain = ..=200,
    friend = _(Percent) -> [Within, Rel, Math],
)]
pub(crate) struct Score(u16);

#[typekin::integral(
    konst = nightly,
    domain = ..=255,
    friend = _(Percent) -> Within,
)]
pub(crate) struct ConstByte(u16);

/// A `typekin` friend's source on primitive storage without `unsafe` code,
/// so that a test can build a value outside its domain without UB.
#[typekin::integral(
    domain = 1..4,
    without = non_zero,
    unsafe_code = deny,
)]
pub(crate) struct Small(u8);

/// A validation `Small` implies in part: `1..10`, not `!{3}`. Primitive
/// storage without `unsafe` code holds what the skipped check would
/// reject.
#[typekin::integral(
    domain = 1..10 & !{3},
    unsafe_code = deny,
    friend = typekin _(Small) -> Make,
)]
pub(crate) struct Sparse(u8);

/// `Sparse` without the marker: every check runs.
#[typekin::integral(
    domain = 1..10 & !{3},
    unsafe_code = deny,
    friend = _(Small) -> Make,
)]
pub(crate) struct SparseChecked(u8);

/// A domain `Small` implies entirely, the friend constructing through
/// `Bit`.
#[typekin::integral(domain = ..=100, friend = typekin _(Small) -> Bit)]
pub(crate) struct Hundred(u16);

/// `Bit` alone implies `Make`, which validates.
#[typekin::integral(domain = ..=100, friend = _(u8) -> Bit)]
pub(crate) struct BitBuilt(u16);

/// A `Small` value outside its domain, as `unsafe` code may build one.
pub(crate) fn small_outside(raw: u8) -> Small {
    // SAFETY: `Small` is a transparent `u8` on plain storage; the value
    // breaks only its domain, which these tests probe.
    return unsafe { ::core::mem::transmute::<u8, Small>(raw) };
}

/// A text source for `typekin` text friends.
#[typekin::text(domain = {"red", "green"})]
pub(crate) struct Color(String);

/// Every `Color` is a `Paint`: its construction skips validation.
#[typekin::text(
    domain = {"red", "green", "blue"},
    friend = typekin _(Color) -> Make,
)]
pub(crate) struct Paint(String);

/// A source with a value outside `Pigment`'s domain.
#[typekin::text(domain = {"red", "black"})]
pub(crate) struct Shade(String);

/// Not every `Shade` is a `Pigment`: its construction validates.
#[typekin::text(
    domain = {"red", "green", "blue"},
    friend = typekin _(Shade) -> Make,
)]
pub(crate) struct Pigment(String);

/// A `Color` outside its domain, as `unsafe` code may build one.
pub(crate) fn color_outside(text: &str) -> Color {
    // SAFETY: `Color` is a transparent `String`; the value breaks only its
    // domain, which these tests probe.
    return unsafe {
        ::core::mem::transmute::<String, Color>(String::from(text))
    };
}
