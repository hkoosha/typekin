use crate::*;

#[typekin::bitflag(repr = u8)]
pub(crate) enum r#Type {
    One = 0b01,
    Two = 0b10,
}

#[typekin::bitflag(
    repr = u8,
    with = display,
    friend = self(u8) -> Bit,
    integral = [
        friend = self(u8) -> [Math, Rel],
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

#[typekin::bitflag(repr = u8, integral = [without = assign_xor])]
pub(crate) enum XorUnassignedFlag {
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
pub struct DeclaredValue(u8);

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

#[typekin::bitflag(repr = u8, konst = nightly)]
pub(crate) enum FullyGeneratedConstFlag {
    Read = 0b0001,
}

pub(crate) const FULLY_GENERATED_FLAG_CLONE: FullyGeneratedConstFlag =
    FullyGeneratedConstFlag::Read;

#[derive(Copy, Clone)]
#[typekin::bitflag(repr = u8, without = [clone, copy, repr],)]
pub(crate) enum ManuallyDerivedFlag {
    Read = 0b0001,
}

pub(crate) const THINGY_READ_VALUE: ThingyValue = ThingyValue::ReadThing;

// =============================================================================

#[typekin::bitflag(repr = u8, konst = nightly)]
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
pub(crate) struct MathOnlyBits(pub(crate) u8);

pub(crate) const fn default_bits(source: DefaultBits) -> u8 {
    source.0
}

pub(crate) const fn checked_bits(source: CheckedBits) -> u8 {
    source.0
}

pub(crate) const fn bit_only_bits(source: BitOnlyBits) -> u8 {
    source.0
}

pub(crate) const fn math_only_bits(source: MathOnlyBits) -> u8 {
    source.0
}

pub(crate) const fn is_even(bits: u8) -> bool {
    bits % 2 == 0
}

/// The value type's `Default` validates zero through `is_even`.
#[typekin::bitflag(repr = u8, integral = [valid = is_even, with = default_or_panic])]
pub(crate) enum EvenDefault {
    Two = 2,
    Four = 4,
}

#[typekin::bitflag(
    repr = u8,
    friend = [
        bit_only_bits(BitOnlyBits) -> Bit,
    ],
    integral = [
        friend = [
            default_bits(DefaultBits) -> Make,
            checked_bits(CheckedBits) -> [Make],
            bit_only_bits(BitOnlyBits) -> Bit,
            math_only_bits(MathOnlyBits) -> Math,
        ],
        valid = is_even,
        domain = 0..=6,
    ],
)]
pub(crate) enum Flags {
    Empty = 0,
    Read = 2,
    Write = 4,
}

// =============================================================================

#[typekin::bitflag(repr = u8, konst = stable)]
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

#[typekin::bitflag(repr = u8, integral = [with = [konst_value]])]
pub(crate) enum ForwardedKonstFlag {
    Read = 0b01,
    Write = 0b10,
}

pub(crate) const FORWARDED_RETAINED: ForwardedKonstFlagValue =
    ForwardedKonstFlag::from_bits_retain(0b111);
pub(crate) const FORWARDED_UNION: ForwardedKonstFlagValue =
    ForwardedKonstFlagValue::Read.union(ForwardedKonstFlagValue::Write);

#[typekin::bitflag(
    repr = u8,
    konst = none,
    with = konst_value,
    integral = [with = konst_value],
)]
pub(crate) enum OverriddenKonstFlag {
    Read = 0b01,
    Write = 0b10,
}

pub(crate) const OVERRIDDEN_RETAINED: OverriddenKonstFlagValue =
    OverriddenKonstFlag::from_bits_retain(0b111);
pub(crate) const OVERRIDDEN_UNION: OverriddenKonstFlagValue =
    OverriddenKonstFlagValue::Read.union(OverriddenKonstFlagValue::Write);

// =============================================================================

#[typekin::bitflag(repr = u8, with = [clone, copy, hash, debug, repr])]
pub(crate) enum DerivedFlag {
    Read = 1,
}

#[derive(Copy, Clone)]
#[typekin::bitflag(repr = u8, without = [clone, copy, hash, debug, repr])]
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
        valid = is_even,
        friend = math_bit_bits(MathBitBits) -> [Math, Bit],
    ],
)]
pub(crate) enum MathBitFlag {
    Empty = 0,
    Read = 2,
    Write = 4,
}

#[typekin::bitflag(repr = u8, integral = [without = fn_count_ones])]
pub(crate) enum NoCountOnesFlag {
    Read = 1,
    Write = 2,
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
