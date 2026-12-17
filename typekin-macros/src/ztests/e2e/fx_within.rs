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

/// A `nominal` source: identity only, yet its values are proven.
#[typekin::nominal(domain = 1..=99)]
pub(crate) struct RoomCode(u8);

#[typekin::integral(domain = 1..=255, friend = _(RoomCode) -> Within)]
pub(crate) struct RoomNumber(u8);

/// `NonZero` storage on both sides.
#[typekin::integral(domain = 1..=1023 | 49_152..)]
pub(crate) struct Port(u16);

#[typekin::integral(domain = 1.., friend = _(Port) -> Within)]
pub(crate) struct Positive16(u16);

pub(crate) const fn is_odd(raw: i8) -> bool {
    return raw % 2 != 0;
}

/// An 8-bit source whose callback only its table captures.
#[typekin::integral(domain = -50..=50, valid = is_odd, without = domain_consts)]
pub(crate) struct Odd(i8);

pub(crate) const fn is_wide_odd(raw: i32) -> bool {
    return raw % 2 != 0;
}

#[typekin::integral(
    konst = stable,
    domain = -60..=60,
    valid = is_wide_odd,
    friend = _(Odd) -> Within,
    without = domain_consts,
)]
pub(crate) struct WideOdd(i32);

#[typekin::integral(domain = mul(6) & ..=60)]
pub(crate) struct Sixes(u32);

#[typekin::integral(domain = mul(2), friend = _(Sixes) -> Within)]
pub(crate) struct Even(u32);

#[typekin::bitflag(repr = u8, integral = [domain = ..=0b111])]
pub(crate) enum Mode {
    Read = 1,
    Write = 2,
    Exec = 4,
}

#[typekin::integral(domain = ..=7, friend = _(ModeValue) -> Within)]
pub(crate) struct ModeBits(u8);

#[typekin::integral(domain = ..=15)]
pub(crate) struct Mask(u8);

#[typekin::bitflag(repr = u16, integral = [friend = _(Mask) -> Within])]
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

/// A validation `Small` implies in part: `1..10`, not `!{3}`. `Small`
/// does not vouch for its domain (`unsafe_code = deny`), so every check
/// still runs on its values.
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

/// A reading that is no typekin type: it converts into a `Percent`, whose
/// domain stands for its own.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Reading(pub(crate) u8);

impl From<Reading> for Percent {
    fn from(it: Reading) -> Self {
        let clamped = it.0.min(100);
        return Percent::try_make(clamped).expect("clamped into ..=100");
    }
}

/// A `via` friend: `Reading` converts into `Percent`, which is within
/// `Gauge`; `Rel` and `Math` go through the same conversion.
#[typekin::integral(
    domain = ..=200,
    friend = _(Reading) via Percent -> [Within, Rel, Math],
)]
pub(crate) struct Gauge(u16);

/// A generic target proves its `via` friend where the conversion is
/// instantiated.
#[typekin::integral(domain = ..=1000, friend = _(Reading) via Percent -> Within)]
pub(crate) struct GaugeOf<D>(u32);

/// A level that converts into a primitive: typekin proves `u8` within
/// `Level16` at expansion.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Level(pub(crate) u8);

impl From<Level> for u8 {
    fn from(it: Level) -> Self {
        return it.0;
    }
}

#[typekin::integral(domain = ..=255, friend = _(Level) via u8 -> Within)]
pub(crate) struct Level16(u16);

impl From<Reading> for Mask {
    fn from(it: Reading) -> Self {
        let low = it.0 & 0b1111;
        return Mask::try_make(low).expect("masked into ..=15");
    }
}

/// A bitflag value's nested `integral = [..]` takes `via` friends too.
#[typekin::bitflag(repr = u16, integral = [friend = _(Reading) via Mask -> Within])]
pub(crate) enum Wire {
    Low = 1,
    High = 256,
}

/// A tally that converts into a `Small`, keeping its raw value even
/// outside `Small`'s domain, as `unsafe` code may.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tally(pub(crate) u8);

impl From<Tally> for Small {
    fn from(it: Tally) -> Self {
        return small_outside(it.0);
    }
}

/// A `typekin` friend `via` `Small`, which does not vouch for its domain:
/// `Make` runs every check.
#[typekin::integral(
    domain = 1..10 & !{3},
    unsafe_code = deny,
    friend = typekin _(Tally) via Small -> Make,
)]
pub(crate) struct SparseTally(u8);

/// A `typekin` friend source without typekin's own `Into<u16>`: the user's
/// adds 5000, which a friend reading the raw value never sees.
#[typekin::integral(domain = ..=10, without = into)]
pub(crate) struct Offset(u8);

impl From<Offset> for u16 {
    fn from(it: Offset) -> Self {
        return u16::from(it.raw()) + 5000;
    }
}

/// `Offset`'s domain implies all of `..=1000`: `Make` validates nothing.
#[typekin::integral(domain = ..=1000, friend = typekin _(Offset) -> Make)]
pub(crate) struct Tiny(u16);

/// A dial that converts into an `Offset`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dial(pub(crate) u8);

impl From<Dial> for Offset {
    fn from(it: Dial) -> Self {
        return Offset::try_make(it.0).expect("dials stay in ..=10");
    }
}

/// `Dial` via `Offset`: `Offset`'s raw value, never its `Into<u16>`.
#[typekin::integral(
    domain = ..=1000,
    friend = typekin _(Dial) via Offset -> Make,
)]
pub(crate) struct TinyDial(u16);

/// A source whose raw type and domain are wider than `Narrowed`'s raw
/// type: `300 as u8` would be 44, inside `Narrowed`'s domain.
#[typekin::integral(domain = ..=300)]
pub(crate) struct Wide(u16);

#[typekin::integral(domain = ..=100, friend = typekin _(Wide) -> Make)]
pub(crate) struct Narrowed(u8);

/// An 8-bit source into a 128-bit target, whose raw range the 8-bit table
/// sees saturated.
#[typekin::integral(domain = ..=1000, friend = _(Percent) -> Within)]
pub(crate) struct Huge(u128);

/// A 128-bit `typekin` target whose domain `Small` implies.
#[typekin::integral(
    domain = 1..10,
    unsafe_code = deny,
    friend = typekin _(Small) -> Make,
)]
pub(crate) struct HugeSparse(u128);

/// What `admitted` indexes: one entry per value of `Indexed`'s domain.
const ADMITTED: [bool; 8] = [true; 8];

pub(crate) const fn admitted(raw: u8) -> bool {
    return ADMITTED[raw as usize];
}

/// An 8-bit source reaching past what `admitted` indexes.
#[typekin::integral(domain = ..=20)]
pub(crate) struct Reach(u8);

/// The implied-check proof calls `admitted` only on values the domain
/// admits, as validation does; on `8..=20` it would index out of bounds.
#[typekin::integral(
    domain = ..=7,
    valid = admitted,
    without = domain_consts,
    friend = typekin _(Reach) -> Make,
)]
pub(crate) struct Indexed(u8);

/// The domain `LookAlike` copies.
#[typekin::integral(domain = 1..=100)]
pub(crate) struct Centile(u8);

/// A hand-written type that publishes `Centile`'s domain (`1..=100`)
/// through a handle of its own, but whose `raw` returns whatever it holds:
/// its `voucher()` is `None`, so targets validate it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LookAlike(pub(crate) u8);

/// `LookAlike`'s carrier, which forwards `Centile`'s published items.
pub(crate) struct LookAlikeItems;

/// The type of a published `within_form()`.
type WithinForm = Option<(u128, &'static [(u128, bool, u128, bool, u128)])>;

impl LookAlike {
    pub(crate) const __TYPEKIN: LookAlikeItems = LookAlikeItems;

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

impl LookAlikeItems {
    pub(crate) const fn within_raw(&self) -> (bool, u32) {
        return Centile::__TYPEKIN.within_raw();
    }

    pub(crate) const fn within_form(&self) -> WithinForm {
        return Centile::__TYPEKIN.within_form();
    }

    pub(crate) const fn within_no_form(&self) -> &'static str {
        return Centile::__TYPEKIN.within_no_form();
    }

    pub(crate) const fn within_table(&self) -> Option<[bool; 256]> {
        return Centile::__TYPEKIN.within_table();
    }

    pub(crate) const fn within_read(
        &self,
        value: u8,
    ) -> Option<LookAlike> {
        return match LookAlike::try_make(value) {
            Ok(it) => Some(it),
            Err(_) => None,
        };
    }

    pub(crate) const fn voucher(
        &self
    ) -> Option<typekin::proof::Voucher<LookAlike>> {
        return None;
    }
}

/// `NonZero` storage: an unchecked write of the look-alike's `0` would be
/// undefined behavior.
#[typekin::integral(domain = 1..=100, friend = _(LookAlike) -> Within)]
pub(crate) struct Present(u8);

/// Every value `LookAlike` publishes is implied, so a vouched source would
/// skip the check.
#[typekin::integral(domain = 1..=100, friend = typekin _(LookAlike) -> Make)]
pub(crate) struct Share(u8);

/// The look-alike's hull `1..=100` onto `0..=10`.
#[typekin::integral(domain = ..=10, friend = _(LookAlike) -> Rescale)]
pub(crate) struct Decile(u8);

/// A genuine source that cannot vouch: `unsafe_code = deny`.
#[typekin::integral(domain = 1..=50, unsafe_code = deny)]
pub(crate) struct DeniedLevel(u8);

#[typekin::integral(domain = 1..=100, friend = _(DeniedLevel) -> Within)]
pub(crate) struct Level100(u8);
