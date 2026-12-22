use crate::fx_within::LookAlike;
use crate::*;

/// A validated field: three bits hold more than its domain admits.
#[typekin::integral(domain = 1..=5)]
pub(crate) struct Level(u8);

/// A signed field filling exactly a 4-bit window.
#[typekin::integral(domain = -8..8)]
pub(crate) struct Offset(i8);

/// An unvalidated-by-window field: six bits hold exactly its domain.
#[typekin::integral(domain = ..64)]
pub(crate) struct Tag(u8);

/// A validated field, a signed field, a `bool`, an unclaimed gap (bits
/// 8..10), and a field whose window implies its domain.
#[typekin::packed(repr = u16)]
pub(crate) struct Gapped {
    #[bits(0..3)]
    pub(crate) level: Level,
    #[bits(3..7)]
    pub(crate) offset: Offset,
    #[bit(7)]
    pub(crate) flag: bool,
    #[bits(10..16)]
    pub(crate) tag: Tag,
}

pub(crate) const GAPPED_LEVEL_MASK: u16 = 0b111;
pub(crate) const GAPPED_OFFSET_MASK: u16 = 0b1111 << 3;
pub(crate) const GAPPED_FLAG_MASK: u16 = 1 << 7;
pub(crate) const GAPPED_TAG_MASK: u16 = 0b11_1111 << 10;

/// `unsafe_code = deny`: the record does not vouch for its published
/// domain, so it writes no `unsafe`.
#[typekin::packed(repr = u8, unsafe_code = deny)]
pub(crate) struct DeniedRecord {
    #[bits(0..4)]
    pub(crate) low: Low,
}

/// `DeniedRecord`'s field.
#[typekin::integral(domain = ..16)]
pub(crate) struct Low(u8);

/// A record whose published domain `DeniedRecord` holds, read as a
/// `Within` source that does not vouch.
#[typekin::integral(domain = ..16, friend = _(DeniedRecord) -> Within)]
pub(crate) struct Nibble(u8);

/// A field whose type does not vouch for its published domain
/// (`typekin::proof`): `make` masks it to its window and validates it.
#[typekin::packed(repr = u16)]
pub(crate) struct Mixed {
    #[bits(0..7)]
    pub(crate) share: LookAlike,
    #[bits(8..16)]
    pub(crate) count: u8,
}

/// `Gapped`'s validity, written out by hand.
pub(crate) fn gapped_is_valid(raw: u16) -> bool {
    let gap = raw & 0b11 << 8;
    let level = raw & GAPPED_LEVEL_MASK;
    return gap == 0 && (1..=5).contains(&level);
}

pub(crate) fn gapped_sample() -> Gapped {
    return Gapped::make(GappedValues {
        level: Level::try_make(3).unwrap(),
        offset: Offset::try_make(-2).unwrap(),
        flag: true,
        tag: Tag::try_make(42).unwrap(),
    });
}

pub(crate) const GAPPED_SAMPLE: Gapped = Gapped::make(GappedValues {
    level: level!(3),
    offset: offset!(-2),
    flag: true,
    tag: tag!(42),
});

/// A signed integer-backed type in a narrow window and a signed primitive in its own
/// width.
#[typekin::packed(repr = u16)]
pub(crate) struct Signed {
    #[bits(0..4)]
    pub(crate) offset: Offset,
    #[bits(4..12)]
    pub(crate) byte: i8,
}

pub(crate) fn signed_of(
    offset: i8,
    byte: i8,
) -> Signed {
    return Signed::make(SignedValues {
        offset: Offset::try_make(offset).unwrap(),
        byte,
    });
}

#[typekin::packed(repr = u16, with = ord)]
pub(crate) struct Inner {
    #[bits(0..4)]
    pub(crate) offset: Offset,
    #[bits(4..12)]
    pub(crate) byte: i8,
    #[bit(15)]
    pub(crate) flag: bool,
}

#[typekin::bitflag(repr = u8, integral = [domain = ..=0b111])]
pub(crate) enum Access {
    Read = 1,
    Write = 2,
    Exec = 4,
}

/// A packed record filling a full-width window and a bitflag value in a
/// narrowed one.
#[typekin::packed(repr = u32)]
pub(crate) struct Outer {
    #[bits(16..32)]
    pub(crate) inner: Inner,
    #[bits(0..3)]
    pub(crate) access: AccessValue,
    #[bits(8..16)]
    pub(crate) low: u8,
}

/// A record using 11 of its 16 bits.
#[typekin::packed(repr = u16)]
pub(crate) struct Eleven {
    #[bits(0..8)]
    pub(crate) low: u8,
    #[bits(8..11)]
    pub(crate) level: Level,
}

/// `Eleven` in an 11-bit window, which its claimed bits prove.
#[typekin::packed(repr = u16, konst = nightly, without = external)]
pub(crate) struct ElevenHolder {
    #[bits(5..16)]
    pub(crate) eleven: Eleven,
    #[bits(0..3)]
    pub(crate) level: Level,
}

/// A field whose 3-bit window holds more than its domain: bit 2 is never
/// set.
#[typekin::integral(domain = 1..=3)]
pub(crate) struct Trit(u8);

/// An 8-bit record whose hull, `0..=7`, needs 3 bits, while its values,
/// `1..=3`, need 2.
#[typekin::packed(repr = u8, without = external)]
pub(crate) struct Slack {
    #[bits(0..3)]
    pub(crate) trit: Trit,
}

/// `Slack` in a 2-bit window and `non_zero`, which only its exact table
/// proves: its hull needs 3 bits and holds zero.
#[typekin::packed(repr = u8, with = non_zero)]
pub(crate) struct SlackHolder {
    #[bits(0..2)]
    pub(crate) slack: Slack,
    #[bits(2..8)]
    pub(crate) tag: Tag,
}

#[typekin::integral(domain = 1..)]
pub(crate) struct Id(u8);

#[typekin::packed(repr = u16, with = non_zero)]
pub(crate) struct NonZeroRecord {
    #[bits(8..16)]
    pub(crate) id: Id,
    #[bits(0..8)]
    pub(crate) data: u8,
}

/// A one-bit signed field. Its named error must be droppable in a const
/// getter, and its unvouched domain cannot establish `non_zero`.
#[typekin::integral(domain = -1..=0, error = SignError, unsafe_code = deny)]
pub(crate) struct Sign(i16);

/// Proves `non_zero` and fills exactly the other 127 bits.
#[typekin::integral(domain = 1..=0x7fff_ffff_ffff_ffff_ffff_ffff_ffff_ffff)]
pub(crate) struct Magnitude(u128);

#[typekin::packed(repr = u128, without = external, with = non_zero)]
pub(crate) struct WideRecord {
    #[bit(127)]
    pub(crate) sign: Sign,
    #[bits(0..127)]
    pub(crate) magnitude: Magnitude,
}

/// Reading the whole raw type must not compute `1 << 128`.
#[typekin::packed(repr = u128)]
pub(crate) struct Whole {
    #[bits(0..128)]
    pub(crate) wide: WideRecord,
}

#[typekin::packed(repr = u16, with = serde)]
pub(crate) struct SerdeRecord {
    #[bits(0..3)]
    pub(crate) level: Level,
    #[bits(8..16)]
    pub(crate) byte: u8,
}

#[typekin::packed(repr = u16, without = values_struct)]
pub(crate) struct NoValues {
    #[bits(0..3)]
    pub(crate) level: Level,
    #[bits(8..16)]
    pub(crate) byte: u8,
}

#[typekin::packed(repr = u8, without = [debug, eq, hash])]
pub(crate) struct Bare {
    #[bits(0..8)]
    pub(crate) byte: u8,
}

#[typekin::packed(repr = u16, with = ord)]
pub(crate) struct Ordered {
    #[bits(8..16)]
    pub(crate) high: u8,
    #[bits(0..8)]
    pub(crate) low: u8,
}

#[typekin::packed(repr = u8, value_name = RenamedParts)]
pub(crate) struct Renamed {
    #[bits(0..3)]
    pub(crate) level: Level,
    #[bit(7)]
    pub(crate) flag: bool,
}

#[typekin::packed(repr = u8)]
pub(crate) struct Hidden {
    #[bits(0..8)]
    secret: u8,
}

/// Uses `Hidden`'s private-field accessors from the defining module, which
/// is outside the hidden module `__hidden`.
pub(crate) fn hidden_secret_after(
    first: u8,
    second: u8,
) -> (u8, u8) {
    let hidden: __hidden::Hidden = Hidden::make(HiddenValues { secret: first });
    let HiddenValues { secret } = hidden.with_secret(second).fields();
    return (hidden.secret(), secret);
}

#[typekin::integral(konst = nightly, without = external, domain = 1..=5)]
pub(crate) struct NightlyLevel(u8);

/// Generated traits are `const` under `konst = nightly`.
#[typekin::packed(repr = u8, konst = nightly, without = external)]
pub(crate) struct NightlyRecord {
    #[bits(0..3)]
    pub(crate) level: NightlyLevel,
    #[bit(7)]
    pub(crate) flag: bool,
}

/// Primitive fields named through `core::primitive` and `std::primitive`.
#[typekin::packed(repr = u16)]
pub(crate) struct QualifiedPrimitives {
    #[bits(0..8)]
    pub(crate) byte: core::primitive::u8,
    #[bit(8)]
    pub(crate) flag: ::std::primitive::bool,
}
