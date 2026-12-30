use crate::*;

#[typekin::bitflag(repr = u8)]
pub(crate) enum r#Type {
    One = 0b01,
    Two = 0b10,
}

/// A variant written as a raw identifier.
#[typekin::bitflag(repr = u8, with = display)]
pub(crate) enum Raw {
    r#Read = 0b01,
    Write = 0b10,
}

#[typekin::bitflag(
    repr = u8,
    with = display,
    friend = Bit for u8,
    integral = [
        friend = Math + Rel for u8,
    ],
)]
pub enum Thingy {
    FirstThing = 0,
    ReadThing = 0b001,
    WritersBlock = 0b010,
    Execute = 0b100,
}

#[typekin::bitflag(
    repr = u8,
    value_name = Thingy1Holder,
    integral = [domain = 0..=7],
)]
pub enum Thingy1 {
    FirstThing = 0,
    ReadThing = 0b001,
    WritersBlock = 0b010,
    Execute = 0b100,
}

#[typekin::bitflag(repr = u8, value_name = Thingies2)]
pub enum Thingy2 {
    FirstThing = 0,
    ReadThing = 0b001,
    WritersBlock = 0b010,
    Execute = 0b100,
}

#[typekin::bitflag(repr = u8, integral = [without = assign])]
pub(crate) enum UnassignedFlag {
    Read = 0b01,
    Write = 0b10,
}

/// The user declares the value type: typekin cannot derive on it.
#[typekin::bitflag(repr = u8, without = make_value)]
pub(crate) enum Declared {
    Read = 0b01,
    Write = 0b10,
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub(crate) struct DeclaredValue(u8);

#[typekin::bitflag(repr = u8, serde = auto)]
pub(crate) enum AutoSerdeFlag {
    Read = 0b0001,
    Write = 0b0010,
}

#[typekin::bitflag(repr = u8, serde = name)]
pub(crate) enum NameSerdeFlag {
    Read = 0b0001,
    Write = 0b0010,
}

#[typekin::bitflag(repr = u8, serde = value)]
pub(crate) enum ValueSerdeFlag {
    Read = 0b0001,
    Write = 0b0010,
}

#[typekin::bitflag(
    repr = u8,
    serde = auto,
    integral = [domain = 0..=7],
)]
pub(crate) enum ValidatedSerdeFlag {
    Read = 0b0001,
    Write = 0b0010,
}

#[typekin::bitflag(repr = u8, with = display)]
pub(crate) enum CompositeFlag {
    Read = 0b0001,
    Write = 0b0010,
    ReadWrite = 0b0011,
}

#[typekin::bitflag(repr = u8)]
pub(crate) enum FullyGeneratedFlag {
    Read = 0b0001,
    Write = 0b0010,
}

#[cfg(target_pointer_width = "64")]
#[typekin::bitflag(repr = usize, konst = none)]
pub(crate) enum PointerFlag {
    One = 1,
}

#[typekin::bitflag(repr = u8, konst = nightly, without = external)]
pub(crate) enum FullyGeneratedConstFlag {
    Read = 0b0001,
}

pub(crate) const FULLY_GENERATED_FLAG_CLONE: FullyGeneratedConstFlag =
    FullyGeneratedConstFlag::Read;

pub(crate) const THINGY_READ_VALUE: ThingyValue = ThingyValue::ReadThing;

// =============================================================================

#[typekin::bitflag(repr = u8, konst = nightly, without = external)]
pub(crate) enum ConstFlag {
    Empty = 0,
    Read = 0b001,
    Write = 0b010,
    Execute = 0b100,
}

pub(crate) const RETAINED: ConstFlagValue = ConstFlag::from_bits_retain(0b1011);
pub(crate) const TRUNCATED: ConstFlagValue =
    ConstFlag::from_bits_truncate(0b1011);
pub(crate) const SET_ALGEBRA: ConstFlagValue = ConstFlagValue::Read
    .union(ConstFlagValue::Write)
    .toggled(ConstFlagValue::Execute);
pub(crate) const FROM_ENUM: ConstFlagValue = ConstFlag::Read.into_value();
pub(crate) const ENUM_NEGATED: ConstFlagValue = !ConstFlag::Read;
pub(crate) const VALUE_NEGATED: ConstFlagValue = !ConstFlagValue::Read;

// =============================================================================

#[typekin::bitflag(repr = u32, with = display)]
pub(crate) enum DisplayWide {
    Low = 1,
    High = 0x8000_0000,
}

#[typekin::bitflag(repr = i16, with = display)]
pub(crate) enum DisplaySigned {
    Positive = 1,
    Negative = -1,
}

// =============================================================================

#[typekin::bitflag(
    repr = u8,
    with = display,
    integral = [without = display],
)]
pub(crate) enum RootBeforeNested {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(
    repr = u8,
    integral = [without = display],
    with = display,
)]
pub(crate) enum NestedBeforeRoot {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(repr = u8, integral = [with = display])]
pub(crate) enum NestedOnly {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(
    repr = u8,
    without = display,
    integral = [with = display],
)]
pub(crate) enum DisabledRootBeforeNested {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(
    repr = u8,
    integral = [with = display],
    without = display,
)]
pub(crate) enum NestedBeforeDisabledRoot {
    Read = 1,
    Write = 2,
}

// =============================================================================

pub(crate) struct DefaultBits(pub(crate) u8);
pub(crate) struct CheckedBits(pub(crate) u8);
pub(crate) struct BitOnlyBits(pub(crate) u8);

pub(crate) const fn default_bits(source: DefaultBits) -> u8 {
    source.0
}

pub(crate) const fn checked_bits(source: CheckedBits) -> u8 {
    source.0
}

pub(crate) const fn bit_only_bits(source: BitOnlyBits) -> u8 {
    source.0
}

pub(crate) const fn is_even(bits: u8) -> bool {
    bits % 2 == 0
}

/// The value type's `Default` validates zero through `is_even`.
#[typekin::bitflag(repr = u8, integral = [domain = self::is_even(_), with = default_or_panic])]
pub(crate) enum EvenDefault {
    Two = 2,
    Four = 4,
}

#[typekin::bitflag(
    repr = u8,
    mapped = Bit for bit_only_bits(BitOnlyBits),
    integral = [
        mapped = [
            Make for default_bits(DefaultBits),
            Make for checked_bits(CheckedBits),
            Bit for bit_only_bits(BitOnlyBits),
        ],
        domain = 0..=6 & self::is_even(_),
    ],
)]
pub(crate) enum Flags {
    Empty = 0,
    Read = 2,
    Write = 4,
}

// =============================================================================

#[typekin::bitflag(repr = u8, konst = stable_1_97)]
pub(crate) enum StableFlag {
    Read = 0b01,
    Write = 0b10,
}

pub(crate) const STABLE_RETAINED: StableFlagValue =
    StableFlag::from_bits_retain(0b111);
pub(crate) const STABLE_UNION: StableFlagValue =
    StableFlagValue::Read.union(StableFlagValue::Write);

pub(crate) const DEFAULT_RETAINED: Thingies2 =
    Thingy2::from_bits_retain(0b1011);
pub(crate) const DEFAULT_UNION: Thingies2 =
    Thingies2::ReadThing.union(Thingies2::Execute);

// =============================================================================

#[typekin::bitflag(repr = u8, with = [hash, debug])]
pub(crate) enum DerivedFlag {
    Read = 1,
}

#[typekin::bitflag(repr = u8, without = [hash, debug])]
pub(crate) enum UnderivedFlag {
    Read = 1,
}

#[typekin::bitflag(repr = u8, without = display)]
pub(crate) enum UndisplayedFlag {
    Read = 1,
}

#[typekin::bitflag(repr = u8, integral = [without = display])]
pub(crate) enum UndisplayedValueFlag {
    Read = 1,
}

#[typekin::bitflag(repr = u8, integral = [error = (), domain = 0..=3])]
pub(crate) enum UnitErrorFlag {
    Read = 1,
    Write = 2,
}

// =============================================================================

pub(crate) struct MathBitBits(pub(crate) u8);

pub(crate) const fn math_bit_bits(source: MathBitBits) -> u8 {
    return source.0;
}

#[typekin::bitflag(
    repr = u8,
    friend = [],
    integral = [friend = []],
)]
pub(crate) enum FriendlessFlag {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(
    repr = u8,
    integral = [
        domain = self::is_even(_),
        mapped = Math + Bit for math_bit_bits(MathBitBits),
    ],
)]
pub(crate) enum MathBitFlag {
    Empty = 0,
    Read = 2,
    Write = 4,
}

#[typekin::bitflag(repr = u32, with = display)]
pub(crate) enum Wide {
    Low = 1,
    High = 0x8000_0000,
}

#[typekin::bitflag(repr = i16, with = display)]
pub(crate) enum Signed {
    Positive = 1,
    Negative = -1,
}

pub(crate) fn assert_display(
    value: impl core::fmt::Display,
    expected: &str,
) {
    assert_eq!(format!("{value}"), expected);
    assert_eq!(format!("{value:+014}"), expected);
    assert_eq!(format!("{value:*^15.2}"), expected);
}

// =============================================================================

#[typekin::bitflag(repr = i8)]
pub(crate) enum SignedWithoutNested {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(repr = i8, integral = [])]
pub(crate) enum SignedEmptyNested {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(repr = u8)]
pub(crate) enum UnsignedWithoutNested {
    Read = 1,
    Write = 2,
}

#[typekin::bitflag(repr = u8, integral = [])]
pub(crate) enum UnsignedEmptyNested {
    Read = 1,
    Write = 2,
}

/// Zero lies in the domain: `abs_diff(5)` of zero is 5, no multiple of 3;
/// so do both flags (4 and 1 away from 5).
#[typekin::bitflag(repr = u8, integral = [domain = abs_diff(5) in !mul(3)])]
pub(crate) enum OffThreeFlag {
    Low = 0b001,
    High = 0b100,
}

/// The same with the iterators in this crate.
#[typekin::bitflag(
    repr = u8,
    without = external,
    integral = [domain = abs_diff(5) in !mul(3)],
)]
pub(crate) enum OffThreeInlineFlag {
    Low = 0b001,
    High = 0b100,
}

/// Text and Serde generated in this crate.
#[typekin::bitflag(
    repr = u8,
    without = external,
    with = display,
    serde = auto,
)]
pub(crate) enum InlineTextFlag {
    Read = 1,
    Write = 2,
}

// =============================================================================

/// Every valid value is one flag or none: the variants' union, 7, is not.
#[typekin::bitflag(repr = u8, integral = [domain = {0, 1, 2, 4}])]
pub(crate) enum NestedSingle {
    A = 1,
    B = 2,
    C = 4,
}

/// Every value `NestedSingleValue` holds.
pub(crate) fn nested_single_values() -> [NestedSingleValue; 4] {
    return [
        NestedSingleValue::empty(),
        NestedSingleValue::A,
        NestedSingleValue::B,
        NestedSingleValue::C,
    ];
}

/// `C` overlaps `A`, and `Z` holds no bits.
#[typekin::bitflag(repr = u8, with = display)]
pub(crate) enum Overlapping {
    A = 1,
    C = 5,
    Z = 0,
}

/// `iter`'s `size_hint` after its first item, and how many items follow.
pub(crate) fn hint_after_first<I: Iterator>(
    mut iter: I
) -> ((usize, Option<usize>), usize) {
    let _ = iter.next();
    let hint = iter.size_hint();
    return (hint, iter.count());
}
