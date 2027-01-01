use typekin::proof::{
    IntDomain,
    IntKin,
};

use crate::*;

#[typekin::integral(domain = ..=100)]
pub(crate) struct Percent(u8);

#[typekin::integral(
    domain = ..=255,
    friend = [
        Within for Percent,
        Within for u8,
    ],
)]
pub(crate) struct Byte(u16);

/// A `nominal` source: identity only, yet its values are proven.
#[typekin::nominal(domain = 1..=99)]
pub(crate) struct RoomCode(u8);

#[typekin::integral(domain = 1..=255, friend = Within for RoomCode)]
pub(crate) struct RoomNumber(u8);

/// `NonZero` storage on both sides.
#[typekin::integral(domain = 1..=1023 | 49_152..)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = 1.., friend = Within for Port)]
pub(crate) struct Positive16(u16);

pub(crate) const fn is_odd(raw: i8) -> bool {
    return raw % 2 != 0;
}

/// An 8-bit source whose callback only its table captures.
#[typekin::integral(domain = -50..=50 & self::is_odd(_))]
pub(crate) struct Odd(i8);

pub(crate) const fn is_wide_odd(raw: i32) -> bool {
    return raw % 2 != 0;
}

#[typekin::integral(
    domain = -60..=60 & self::is_wide_odd(_),
    friend = Within for Odd,
)]
pub(crate) struct WideOdd(i32);

#[typekin::integral(domain = mul(6) & ..=60)]
pub(crate) struct Sixes(u32);

#[typekin::integral(domain = mul(2), friend = Within for Sixes)]
pub(crate) struct Even(u32);

#[typekin::bitflag(repr = u8, integral = [domain = ..=0b111])]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
    Exec = 4,
}

#[typekin::integral(domain = ..=7, friend = Within for ModeValue)]
pub(crate) struct ModeBits(u8);

#[typekin::integral(domain = ..=15)]
pub(crate) struct Mask(u8);

#[typekin::bitflag(repr = u16, integral = [friend = Within for Mask])]
pub(crate) enum Lane {
    Low = 1,
    High = 256,
}

pub(crate) struct In;

#[typekin::integral(domain = ..=100)]
pub(crate) struct Tagged<D>(u16);

#[typekin::integral(domain = ..=255, friend = Within for Tagged<In>)]
pub(crate) struct TaggedByte(u32);

#[typekin::integral(domain = ..=1000, friend = Within for Tagged<D>)]
pub(crate) struct Carried<D>(u32);

#[typekin::integral(
    domain = ..=200,
    friend = Within + Rel + Math for Percent,
)]
pub(crate) struct Score(u16);

#[typekin::integral(
    without = external,
    domain = ..=255,
    friend = Within for Percent,
)]
pub(crate) struct ConstByte(u16);

#[typekin::integral(domain = 1..4)]
pub(crate) struct Small(u8);

/// Not every `Small` is valid here: every check runs.
#[typekin::integral(domain = 1..10 & !{3}, friend = Make for Small)]
pub(crate) struct Sparse(u8);

/// The friend constructs through `Bit`.
#[typekin::integral(domain = ..=100, friend = Bit for Small)]
pub(crate) struct Hundred(u16);

/// `Bit` alone implies `Make`, which validates.
#[typekin::integral(domain = ..=100, friend = Bit for u8)]
pub(crate) struct BitBuilt(u16);

/// A source for text friends that vouches for its values.
#[typekin::text(domain = {"red", "green"}, overlay = unsafe)]
pub(crate) struct Color(String);

/// `Color` without the promise.
#[typekin::text(domain = {"red", "green"})]
pub(crate) struct Dye(String);

/// Every `Color` and every `Dye` is a `Paint`. Only `Color` vouches for that, so
/// only its values are not checked again.
#[typekin::text(
    domain = {"red", "green", "blue"},
    friend = [Make for Color, Make for Dye],
)]
pub(crate) struct Paint(String);

/// A source with a value outside `Pigment`'s domain.
#[typekin::text(domain = {"red", "black"})]
pub(crate) struct Shade(String);

/// Not every `Shade` is a `Pigment`: its construction validates.
#[typekin::text(
    domain = {"red", "green", "blue"},
    friend = Make for Shade,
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

/// The same for `Dye`.
pub(crate) fn dye_outside(text: &str) -> Dye {
    // SAFETY: as in `color_outside`.
    return unsafe {
        ::core::mem::transmute::<String, Dye>(String::from(text))
    };
}

/// An 8-bit source into a 128-bit target, whose raw range the 8-bit table
/// sees saturated.
#[typekin::integral(domain = ..=1000, friend = Within for Percent)]
pub(crate) struct Huge(u128);

/// Public construction through the field bypasses validation.
#[typekin::integral(domain = ..=100)]
pub(crate) struct Open(pub u8);

#[typekin::integral(domain = count_ones in {3})]
pub(crate) struct OpaqueBits(u64);

#[typekin::integral(konst = false, domain = self::is_odd(_))]
pub(crate) struct RuntimeOdd(i8);

/// The domain `LookAlike` copies.
#[typekin::integral(domain = 1..=100, overlay = unsafe)]
pub(crate) struct Centile(u8);

/// A hand-written type that copies `Centile`'s form and table (`1..=100`)
/// but can hold anything. Copying the data cannot copy the promise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LookAlike(pub(crate) u8);

impl IntKin for LookAlike {
    const DOMAIN: IntDomain<Self> = IntDomain::of_unsigned(u8::BITS)
        .with_form(match Centile::DOMAIN.form() {
            Ok(form) => form,
            Err(_) => panic!("a range has a form"),
        })
        .with_table(Centile::DOMAIN.table().unwrap());
}

impl LookAlike {
    // A reader that uses the inherent constant would trust the wrong type.
    pub(crate) const DOMAIN: IntDomain<Centile> = Centile::DOMAIN;

    pub(crate) const fn raw(self) -> u8 {
        return self.0;
    }

    pub(crate) const fn try_make(value: u8) -> Result<Self, u8> {
        return match value >= 1 && value <= 100 {
            true => Ok(Self(value)),
            false => Err(value),
        };
    }
}

/// `NonZero` storage: an unchecked write of the look-alike's `0` would be
/// undefined behavior.
#[typekin::integral(
    domain = 1..=100,
    friend = Within for LookAlike,
)]
pub(crate) struct Present(u8);

/// Every value `LookAlike` publishes is valid, so a vouched source would
/// skip the check.
#[typekin::integral(domain = 1..=100, friend = Make for LookAlike)]
pub(crate) struct Share(u8);

/// The look-alike's hull `1..=100` onto `0..=10`.
#[typekin::integral(
    domain = ..=10,
    friend = Rescale for LookAlike,
)]
pub(crate) struct Decile(u8);

/// Every value `LookAlike` publishes fits `i8`; `200` does not.
#[typekin::integral(friend = Rel for LookAlike)]
pub(crate) struct Balance(i8);
