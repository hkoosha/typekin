use typekin::prelude::*;

use crate::*;

#[typekin::integral(
    overlay = [primitive_left, core_overflow],
)]
pub(crate) struct My32(u32);

#[cfg(feature = "nightly")]
pub(crate) const PRIMITIVE_BELOW_MY32: bool = 4u32 < My32::make(5);

#[typekin::integral]
pub(crate) struct MyAuto64(u64);

/// Under `without = konst` the methods stay, but are not `const`.
#[typekin::integral(without = konst)]
pub(crate) struct RuntimeShifts(u32);

#[typekin::integral(domain = 1..=1000)]
pub(crate) struct ConstShifts(u16);

#[typekin::integral(without = konst)]
pub(crate) struct PointerUnsigned(usize);

#[typekin::integral(without = konst)]
pub(crate) struct PointerSigned(isize);

#[typekin::integral(without = konst)]
pub(crate) struct SignedNarrow(i16);

#[typekin::integral(
    without = konst,
    friend = Make for u64,
)]
pub(crate) struct ExplicitPointerFriend(usize);

#[cfg(target_pointer_width = "64")]
#[typekin::integral(
    without = konst,
    domain = isize::MIN..-2_147_483_648 | -isize::MAX..,
)]
pub(crate) struct PointerDomainIncludesMinimum(isize);

#[cfg(target_pointer_width = "64")]
#[typekin::integral(
    without = konst,
    domain = -isize::MAX.. | -2_147_483_648..=-2_147_483_648,
)]
pub(crate) struct PointerDomainExcludesMinimum(isize);

#[typekin::integral]
pub(crate) struct NightlyOperators(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_ADD: NightlyOperators =
    NightlyOperators::make(20) + NightlyOperators::make(3);

#[cfg(feature = "nightly")]
pub(crate) const CONST_ADD_ASSIGN: NightlyOperators = {
    let mut lhs = NightlyOperators::make(20);
    let rhs = NightlyOperators::make(3);
    lhs += rhs;
    lhs
};

#[cfg(feature = "nightly")]
pub(crate) const CONST_OR_ASSIGN: NightlyOperators = {
    let mut lhs = NightlyOperators::make(0b1000);
    let rhs = NightlyOperators::make(0b0011);
    lhs |= rhs;
    lhs
};

#[typekin::integral]
pub(crate) struct ConstMap(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_MAPPED: ConstMap =
    ConstMap::make(20).map(const |value| value + 3);

pub(crate) const fn accepts_final_mapping(value: u8) -> bool {
    return value == 0 || value >= 3;
}

#[typekin::integral(domain = self::accepts_final_mapping(_))]
pub(crate) struct Mapped(u8);

#[typekin::integral(without = konst)]
pub(crate) struct PlainMapped(u8);

#[typekin::integral]
pub(crate) struct FullyGenerated(u8);

#[cfg(feature = "nightly")]
#[typekin::integral(without = konst, overlay = step)]
pub(crate) struct RangeValue(u8);

#[cfg(feature = "nightly")]
#[typekin::integral(
    without = konst,
    overlay = [sequential, step],
)]
pub(crate) struct SequentialRangeValue(u8);

/// The `step` overlay on a domain that is one interval: `Step` stops at
/// its ends.
#[cfg(feature = "nightly")]
#[typekin::integral(overlay = step, domain = 1..=100)]
pub(crate) struct NightlyBounded(u8);

/// No `step` overlay: no `Step`, whatever the features.
#[typekin::integral(without = konst)]
pub(crate) struct WithoutStep(u8);

/// A saturating type's `Step::forward` stops at the domain's ends.
#[cfg(feature = "nightly")]
#[typekin::integral(
    overlay = [saturating, step],
    domain = 10..=20,
)]
pub(crate) struct NightlySaturating(u8);

#[typekin::integral]
pub(crate) struct FullyGeneratedConst(u8);

pub(crate) const FULLY_GENERATED_CLONE: FullyGeneratedConst =
    FullyGeneratedConst::make(23);

#[typekin::integral(without = debug)]
#[derive(Debug)]
pub(crate) struct ManuallyDerivedIntegral(u8);

#[typekin::integral(
    overlay = [display, core_overflow],
)]
pub(crate) struct MyI32(i32);

pub(crate) const CONST_NUMBER: My32 = match My32::try_make(23) {
    Ok(number) => number,
    Err(_) => panic!("valid number rejected"),
};

pub(crate) const fn is_even(value: u8) -> bool {
    return value % 2 == 0;
}

pub(crate) const fn is_not_fifty(value: u8) -> bool {
    return value != 50;
}

#[typekin::integral(
    domain = self::is_even(_),
    overlay = serde,
)]
pub(crate) struct SerdeIntegral(u8);

pub(crate) const fn accepts_ranged(_: u8) -> bool {
    return true;
}

#[typekin::integral(
    friend = Math + Rel for u8,
    domain = 2..=100 & self::is_even(_) & self::is_not_fifty(_),
    overlay = core_overflow,
)]
pub(crate) struct Even(u8);

#[typekin::integral(
    friend = Math + Rel for u8,
    domain = (2..=4 | 8..10) & self::accepts_ranged(_),
)]
pub(crate) struct Ranged(u8);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroUsize(usize);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroIsize(isize);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroU8(u8);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroU16(u16);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroU32(u32);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroU64(u64);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroU128(u128);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroI8(i8);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroI16(i16);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroI32(i32);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroI64(i64);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct NonZeroI128(i128);

#[typekin::integral(without = konst, domain = 1..)]
pub(crate) struct ExplicitlyPrivateNonZero(pub(self) u8);

#[typekin::integral(
    without = konst,
    domain = 1..,
    overlay = [display, serde],
)]
pub(crate) struct NonZeroSerde(u8);

#[typekin::integral(
    domain = 1..=10,
    without = [konst, non_zero],
    overlay = plain_storage,
)]
pub(crate) struct PrimitivePositive(u8);

#[typekin::integral(domain = ..5)]
pub(crate) struct BelowFive(u8);

#[typekin::integral(domain = ..=5)]
pub(crate) struct AtMostFive(u8);

#[typekin::integral(domain = -2..)]
pub(crate) struct FromNegativeTwo(i8);

pub(crate) const fn is_even_i8(value: i8) -> bool {
    return value % 2 == 0;
}

#[typekin::integral(
    domain = (..=-6 | 4..) & self::is_even_i8(_),
)]
pub(crate) struct SplitEven(i8);

#[typekin::integral(
    without = core_bits,
)]
pub(crate) struct CoreDisabled(u8);

/// `circular` leaves the primitive no friendship.
#[typekin::integral(overlay = circular)]
pub(crate) struct SelfOperations(u8);

pub(crate) const RANGED_NUMBER: Ranged = match Ranged::try_make(3) {
    Ok(number) => number,
    Err(_) => panic!("valid ranged number rejected"),
};

#[typekin::integral(
    friend = Math + Rel for u16,
)]
pub(crate) struct CustomRaw(u16);

#[typekin::integral]
pub(crate) struct Wide(u128);

/// Deliberately not `const`: `without = konst` must leave every validating path
/// non-const, so this validator compiles.
pub(crate) fn is_odd_runtime(raw: u8) -> bool {
    return raw % 2 == 1;
}

#[typekin::integral(without = konst, domain = self::is_odd_runtime(_))]
pub(crate) struct OddAtRuntime(u8);

pub(crate) fn even_step(value: i32) -> bool {
    return value % 2 == 0;
}

#[typekin::sequential(
    without = konst,
    domain = -50..=50 & self::even_step(_),
    overlay = core_methods,
)]
pub(crate) struct EvenStep(i32);

// ==============================================================================

pub(crate) struct DefaultSource(pub(crate) u8);
pub(crate) struct CheckedSource(pub(crate) u8);
pub(crate) struct MathOnlySource(pub(crate) u8);
pub(crate) struct BitOnlySource(pub(crate) u8);

pub(crate) const fn default_raw(source: DefaultSource) -> u8 {
    return source.0;
}

pub(crate) const fn checked_raw(source: CheckedSource) -> u8 {
    return source.0;
}

pub(crate) const fn math_only_raw(source: MathOnlySource) -> u8 {
    return source.0;
}

pub(crate) const fn bit_only_raw(source: BitOnlySource) -> u8 {
    return source.0;
}

#[typekin::integral(
    friend = Rel for u8,
    mapped = [
        Make for default_raw(DefaultSource),
        Make for checked_raw(CheckedSource),
        math_only_raw(MathOnlySource),
        Bit for bit_only_raw(BitOnlySource),
    ],
    domain = 2..=10 & self::is_even(_),
)]
pub(crate) struct Number(u8);

// ==============================================================================

#[typekin::integral(overlay = display)]
pub(crate) struct NumWithDisplay(i32);

/// Lint attributes stay on the item and its field.
#[typekin::integral(domain = ..=9)]
#[allow(dead_code)]
pub(crate) struct LintedDigit(#[allow(unused)] u8);

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct OperatorOutput(pub(crate) u8);

pub(crate) static OPERATOR_OUTPUT_CALLS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);
pub(crate) static CHECKED_OUTPUT_CALLS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[typekin::integral(
    without = konst,
    produce = OutputSource::into_output(_) -> OperatorOutput,
    overlay = core_overflow,
)]
pub(crate) struct OutputSource(u8);

impl OutputSource {
    fn into_output(raw: u8) -> OperatorOutput {
        OPERATOR_OUTPUT_CALLS
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return OperatorOutput(raw);
    }
}

#[typekin::integral(
    produce = ConstOutputSource::into_output(_) -> OperatorOutput,
)]
pub(crate) struct ConstOutputSource(u8);

impl ConstOutputSource {
    const fn into_output(raw: u8) -> OperatorOutput {
        return OperatorOutput(raw);
    }
}

#[cfg(feature = "nightly")]
pub(crate) const CONST_OPERATOR_OUTPUT: OperatorOutput =
    ConstOutputSource::make(2) + ConstOutputSource::make(3);

#[typekin::integral(produce = u8)]
pub(crate) struct ConstRawOutput(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_RAW_OUTPUT: u8 =
    ConstRawOutput::make(2) + ConstRawOutput::make(3);

pub(crate) const fn is_at_most_ten(value: u8) -> bool {
    return value <= 10;
}

#[typekin::integral(
    without = konst,
    domain = self::is_at_most_ten(_),
    produce = CheckedOutputSource::into_output(_) -> OperatorOutput,
)]
pub(crate) struct CheckedOutputSource(u8);

impl CheckedOutputSource {
    fn into_output(raw: u8) -> OperatorOutput {
        CHECKED_OUTPUT_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return OperatorOutput(raw);
    }
}

pub(crate) static NON_ZERO_OUTPUT_CALLS: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[typekin::integral(
    without = konst,
    domain = 1..,
    produce = NonZeroOutputSource::into_output(_) -> OperatorOutput,
)]
pub(crate) struct NonZeroOutputSource(u8);

impl NonZeroOutputSource {
    fn into_output(raw: u8) -> OperatorOutput {
        NON_ZERO_OUTPUT_CALLS
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return OperatorOutput(raw);
    }
}

#[typekin::integral(without = konst, domain = 1.., produce = u8)]
pub(crate) struct NonZeroRawOutput(u8);

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct BoundedOutput(u8);

impl BoundedOutput {
    fn make(value: u8) -> Self {
        assert!(value <= 5);
        return Self(value);
    }
}

#[typekin::integral(
    without = konst,
    produce = TargetCheckedSource::into_output(_) -> BoundedOutput,
)]
pub(crate) struct TargetCheckedSource(u8);

impl TargetCheckedSource {
    fn into_output(raw: u8) -> BoundedOutput {
        return BoundedOutput::make(raw);
    }
}

#[typekin::integral(
    without = konst,
    produce = Self(_) -> Self,
)]
pub(crate) struct ExplicitSelfOutput(u8);

#[typekin::circular(without = konst)]
pub(crate) struct CircularSequence(u8);

#[typekin::circular(without = konst)]
pub(crate) struct CircularSigned(i8);

#[typekin::delta(without = konst)]
pub(crate) struct DeltaSequence(u8);

#[typekin::wrapping(without = konst)]
pub(crate) struct WrappingSequence(u8);

#[cfg(feature = "nightly")]
#[typekin::integral(
    without = konst,
    overlay = [wrapping, step],
)]
pub(crate) struct WrappingRangeValue(u8);

#[typekin::integral(
    without = konst,
    overlay = wrapping,
    domain = 1..,
)]
pub(crate) struct WrappingNonZero(u16);

/// `wrapping` leaves the storage to the other overlays: with `unsafe`, an enum
/// over `0..=9`.
#[typekin::wrapping(without = konst, domain = ..=9, overlay = unsafe)]
pub(crate) struct WrappingDigit(u8);

/// Niche storage beside `wrapping`.
#[typekin::integral(
    without = konst,
    domain = ..=100,
    overlay = [wrapping, niche_storage],
)]
pub(crate) struct WrappingNiche(u32);

/// `wrapping` keeps a visible value field: the storage is the primitive.
#[typekin::wrapping(without = konst)]
pub(crate) struct VisibleWrapping(pub u8);

#[typekin::integral(
    overlay = wrapping,
)]
pub(crate) struct ConstWrappingSequence(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_WRAPPING_RESULT: ConstWrappingSequence =
    ConstWrappingSequence::make(u8::MAX) + ConstWrappingSequence::make(1);

#[typekin::sequential(without = konst)]
pub(crate) struct SequentialCounter(u8);

#[typekin::integral(without = konst, overlay = [sequential, delta])]
pub(crate) struct LayeredOverlays(u8);

#[typekin::point(
    without = konst,
    produce = i16,
)]
pub(crate) struct LinearPoint(i16);

#[typekin::integral(
    without = konst,
    overlay = [sequential, point],
    produce = u8,
)]
pub(crate) struct CheckedPoint(u8);

#[typekin::integral(
    without = konst,
    overlay = [wrapping, point],
    produce = u8,
)]
pub(crate) struct WrappingPoint(u8);

/// A point with a narrow domain: its differences lie outside it.
#[typekin::point(
    without = konst,
    domain = 0..144,
    produce = Self::into_offset(_) -> RowOffset,
)]
pub(crate) struct Row(i32);

impl Row {
    fn into_offset(difference: i32) -> RowOffset {
        return RowOffset::make(difference);
    }
}

#[typekin::delta(without = konst)]
pub(crate) struct RowOffset(i32);

#[typekin::nominal]
pub(crate) struct NominalCode(u16);

pub(crate) const NOMINAL_CODE: NominalCode = NominalCode::make(443);

#[typekin::nominal(without = konst)]
pub(crate) struct NominalSigned(i16);

#[typekin::nominal(without = konst, overlay = display)]
pub(crate) struct NominalDisplayed(u16);

#[typekin::nominal(domain = 5..=15)]
pub(crate) struct NominalWords(u8);

/// Identifiers from one: `NonZero` storage, and `next` needs no check.
#[typekin::counter(domain = 1..)]
pub(crate) struct CounterId(u64);

pub(crate) const COUNTER_ID_SECOND: CounterId = CounterId::FIRST.next();

pub(crate) const COUNTER_ID_CHECKED_SECOND: Option<CounterId> =
    CounterId::FIRST.checked_next();

#[typekin::counter]
pub(crate) struct CounterGeneration(u8);

/// Bounded on both sides: `next` checks the top.
#[typekin::counter(domain = -3..=3)]
pub(crate) struct CounterSigned(i8);

/// `CounterSigned` without `const` functions.
#[typekin::counter(without = konst, domain = -3..=3)]
pub(crate) struct CounterRuntime(i8);

/// `next` fails before the hole.
#[typekin::counter(domain = 1..=9 & !{5})]
pub(crate) struct CounterGap(u8);

pub(crate) struct CounterTag;

#[typekin::counter(domain = 1..)]
pub(crate) struct TaggedCounter<T>(u32);

/// `counter` beside another overlay: `limit` compares with the primitive.
#[typekin::integral(overlay = [counter, limit])]
pub(crate) struct CountedLimit(u8);

/// A capacity: compared with `usize` (on either side) and converted
/// losslessly, never computed.
#[typekin::limit(domain = 1..=65535, overlay = primitive_left)]
pub(crate) struct PayloadLimit(usize);

#[typekin::limit(without = konst)]
pub(crate) struct SignedLimit(i32);

/// The feature `conversions` restores the fallible conversions.
#[typekin::limit(overlay = conversions)]
pub(crate) struct ConvertibleLimit(u32);

/// `sequential` drops primitive comparison; a declared `Rel` friend
/// restores it, and `primitive_left` puts the primitive on the left.
#[typekin::sequential(friend = Rel for u16, overlay = primitive_left)]
pub(crate) struct DeclaredRelSequence(u16);

/// Constants of a non-generic typekin type match as patterns: its `==` is a
/// derived `PartialEq`. `NonZero` storage. `u8 == HubStatus` too.
#[typekin::integral(domain = 1..=9, overlay = primitive_left)]
pub(crate) struct HubStatus(u8);

pub(crate) const HUB_STATUS_OK: HubStatus = typekin::lit!(1 as HubStatus);
pub(crate) const HUB_STATUS_TIMEOUT: HubStatus = typekin::lit!(4 as HubStatus);

pub(crate) const MY32_SEVEN: My32 = My32::make(7);

/// A declared `Rel for Self` says what the derive does.
#[typekin::integral(friend = Rel for Self)]
pub(crate) struct SelfRelated(u8);

pub(crate) const SELF_RELATED_ONE: SelfRelated = SelfRelated::make(1);

#[typekin::integral(without = konst, domain = self::is_even(_))]
pub(crate) struct ValidatedWithoutMake(u8);

/// Validated, with its own primitive declared a `Math` friend.
#[typekin::integral(domain = 1..=100, friend = Math for u8)]
pub(crate) struct ValidatedMathFriend(u8);

pub(crate) struct MakeSource(pub(crate) u8);

pub(crate) fn make_source_raw(source: MakeSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    without = konst,
    mapped = Make for make_source_raw(MakeSource),
)]
pub(crate) struct MakeFriendNumber(u8);

pub(crate) struct BitSource(pub(crate) u8);

pub(crate) fn bit_source_raw(source: BitSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    without = konst,
    mapped = Bit for bit_source_raw(BitSource),
)]
pub(crate) struct BitFriendNumber(u8);

#[typekin::integral(without = [konst, self_math])]
pub(crate) struct WithoutSelfMath(u8);

#[typekin::integral(without = [konst, self_bit])]
pub(crate) struct WithoutSelfBit(u8);

#[typekin::integral(without = [konst, ordering])]
pub(crate) struct WithoutOrdering(u8);

#[typekin::integral(without = [equality, ordering])]
pub(crate) struct WithoutComparisons(u8);

/// `Ord` needs `Eq`, so both are removed.
#[typekin::integral(without = [konst, eq, ord])]
pub(crate) struct WithoutEq(u8);

pub(crate) struct XorOutput;

#[typekin::integral(
    without = konst,
    produce = Self::into_output(_) -> XorOutput,
)]
pub(crate) struct OutputWithoutXorAssign(u8);

impl OutputWithoutXorAssign {
    fn into_output(_raw: u8) -> XorOutput {
        return XorOutput;
    }
}

#[typekin::integral(without = konst)]
pub(crate) struct XorAssigned(u8);

#[typekin::integral(without = [konst, assign_ops])]
pub(crate) struct WithoutAssign(u8);

#[typekin::integral(without = konst, overlay = point)]
pub(crate) struct PointOnly(u8);

#[typekin::integral(without = [konst, from_str])]
pub(crate) struct WithoutFromStr(u8);

#[typekin::integral(without = konst)]
pub(crate) struct DefaultCoreMethods(u8);

#[typekin::integral(
    domain = isize::MIN..0 | 1..=isize::MAX,
)]
pub(crate) struct PointerNonZeroSigned(isize);

// ==============================================================================

#[typekin::delta(without = konst, overlay = core_methods)]
pub(crate) struct DeltaExtended(u8);

#[typekin::integral(without = konst, overlay = int)]
pub(crate) struct IntOverlay(u8);

#[typekin::integral(without = konst, overlay = [])]
pub(crate) struct EmptyOverlayList(u8);

#[typekin::integral(
    without = konst,
    overlay = [circular, core_methods],
)]
pub(crate) struct BareCircularWithCoreBits(u8);

#[typekin::integral(
    without = konst,
    overlay = [circular, point, core_methods],
)]
pub(crate) struct BareMixedOverlays(u8);

#[typekin::integral(without = konst, overlay = [circular, point])]
pub(crate) struct CircularPoint(u8);

#[typekin::integral(overlay = [point, circular])]
pub(crate) struct PointCircular(i8);

#[typekin::integral(overlay = [counter, sequential])]
pub(crate) struct SequentialWithCounter(u8);

#[typekin::integral(overlay = [nominal, int])]
pub(crate) struct NumericId(u16);

#[typekin::integral(overlay = [counter, circular, ordering, wrapping])]
pub(crate) struct WrappingWithCounter(u8);

#[typekin::integral(without = konst, overlay = [delta, point])]
pub(crate) struct DeltaPoint(u8);

#[typekin::integral(
    without = konst,
    overlay = [int, core_methods, point],
)]
pub(crate) struct PointResetsCoreBits(u8);

#[typekin::integral(
    without = [konst, core_bits],
    overlay = [circular, core_methods],
)]
pub(crate) struct WithoutBeforeOverlay(u8);

#[typekin::integral(
    overlay = [circular, core_methods],
    without = [konst, core_bits],
)]
pub(crate) struct OverlayBeforeWithout(u8);

#[typekin::integral(
    without = konst,
    overlay = [sequential, bit_access, delta, core_methods],
)]
pub(crate) struct OrderedOverlays(u16);

// ==============================================================================

#[derive(Debug, Eq, PartialEq)]
pub struct RootOutput(pub(crate) u8);

pub struct RootRhs(pub(crate) u8);

pub(crate) fn root_rhs_raw(value: RootRhs) -> u8 {
    return value.0;
}

pub struct RootBits(pub(crate) u8);

pub(crate) fn root_bits_raw(value: RootBits) -> u8 {
    return value.0;
}

/// The root output and the overlay's policy apply to a `Math` friend.
#[typekin::integral(
    without = konst,
    overlay = sequential,
    mapped = Math for root_rhs_raw(RootRhs),
    produce = Self::into_root(_) -> RootOutput,
)]
pub struct RootProduced(u8);

impl RootProduced {
    fn into_root(raw: u8) -> RootOutput {
        return RootOutput(raw);
    }
}

/// The root output applies to a `Bit` friend, which `sequential` would
/// leave without operators.
#[typekin::integral(
    without = konst,
    mapped = Bit for root_bits_raw(RootBits),
    produce = Self::into_root(_) -> RootOutput,
)]
pub struct RootBitsProduced(u8);

impl RootBitsProduced {
    fn into_root(raw: u8) -> RootOutput {
        return RootOutput(raw);
    }
}

// ==============================================================================

#[derive(Debug, Eq, PartialEq)]
pub struct GenericOffset<T>(pub(crate) T);

#[typekin::integral(
    without = konst,
    produce = crate::fx_numeric::GenericProduce::into_offset(_)
        -> GenericOffset<u32>,
)]
pub struct GenericProduce(u8);

impl GenericProduce {
    fn into_offset(raw: u8) -> GenericOffset<u32> {
        return GenericOffset(raw.into());
    }
}

#[typekin::integral(without = [konst, serde])]
pub(crate) struct WithoutSerde(u8);

#[typekin::integral(without = [konst, display])]
pub(crate) struct WithoutDisplay(i32);

#[typekin::integral(without = konst, friend = [])]
pub(crate) struct EmptyFriendList(u8);

#[typekin::integral(
    without = konst,
    tree = [
        IntegralMode {
            IntegralActive,
        },
        IntegralFlow {
            IntegralForward,
            IntegralBackward,
        },
    ],
)]
pub(crate) struct BracketedTree(u8);

// ==============================================================================

#[typekin::integral(domain = 1..=100)]
pub(crate) struct DefaultKonst(u8);

pub(crate) const DEFAULT_KONST_ONES: u32 = match DefaultKonst::try_make(7) {
    Ok(value) => value.count_ones(),
    Err(_) => panic!("valid value rejected"),
};

/// `DefaultKonst` with the default written out.
#[typekin::integral(overlay = konst, domain = 1..=100)]
pub(crate) struct WrittenKonst(u8);

pub(crate) const WRITTEN_KONST_ONES: u32 = match WrittenKonst::try_make(7) {
    Ok(value) => value.count_ones(),
    Err(_) => panic!("valid value rejected"),
};

#[typekin::integral(without = konst)]
pub(crate) struct NoKonstMade(u16);

pub(crate) const NO_KONST_MADE: NoKonstMade = NoKonstMade::make(7);

// ==============================================================================

pub struct QualifiedSource(pub(crate) u8);

pub fn qualified_raw(source: QualifiedSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    without = konst,
    mapped = Make for crate::fx_numeric::qualified_raw(crate::fx_numeric::QualifiedSource),
    domain = self::is_even(_),
)]
pub(crate) struct QualifiedFriend(u8);

pub(crate) struct TrailingSource(pub(crate) u8);

pub(crate) fn trailing_raw(source: TrailingSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    without = konst,
    mapped = Make for trailing_raw(TrailingSource),
    domain = self::is_even(_),
)]
pub(crate) struct TrailingCommaCapabilities(u8);

#[derive(Copy, Clone)]
pub(crate) struct RelSource(pub(crate) u8);

pub(crate) fn rel_raw(source: RelSource) -> u8 {
    return source.0;
}

#[typekin::integral(
    without = konst,
    mapped = Make + Bit + Rel for rel_raw(RelSource),
    domain = self::is_even(_),
)]
pub(crate) struct BitRel(u8);

pub(crate) struct ImplicitSource(pub(crate) u8);

impl From<ImplicitSource> for u8 {
    fn from(source: ImplicitSource) -> Self {
        return source.0;
    }
}

#[typekin::integral(
    without = konst,
    mapped = Make for u8::from(ImplicitSource,),
    domain = self::is_even(_),
)]
pub(crate) struct ImplicitTrailingComma(u8);

#[typekin::integral(without = konst, mapped = u8::from(ImplicitSource))]
pub(crate) struct ImplicitDefault(u8);

#[typekin::integral(without = konst, mapped = Math for u8::from(ImplicitSource))]
pub(crate) struct ImplicitMath(u8);

#[typekin::integral(
    without = konst,
    mapped = Make for ::core::num::NonZeroU8::get(::core::num::NonZeroU8),
)]
pub(crate) struct AbsoluteFriendPaths(u8);

pub(crate) struct CapabilitySource(pub(crate) u8);

pub(crate) fn capability_raw(source: CapabilitySource) -> u8 {
    return source.0;
}

#[typekin::integral(
    without = konst,
    mapped = Make + Bit for capability_raw(CapabilitySource),
)]
pub(crate) struct MakeBitFriend(u8);

#[typekin::integral(
    without = konst,
    mapped = Math for capability_raw(CapabilitySource),
)]
pub(crate) struct ExplicitMathFriend(u8);

// ==============================================================================

pub(crate) const fn is_even_i32(value: i32) -> bool {
    return value % 2 == 0;
}

pub(crate) const fn is_not_minus_fifty(value: i32) -> bool {
    return value != -50;
}

#[typekin::integral(
    without = konst,
    domain = (1..=4 | 8..10 | ..=0) & self::is_even_i32(_) & self::is_not_minus_fifty(_),
)]
pub(crate) struct ValidationLists(i32);

#[typekin::integral(without = konst, domain = 1..=u32::MAX | u32::MAX..)]
pub(crate) struct ConstantBounds(u32);

#[typekin::integral(
    without = konst,
    domain = 10..=12 | 1..3 | 3..=5 | 6..10,
)]
pub(crate) struct UnorderedDomain(u32);

#[typekin::integral(without = konst, domain = ..0)]
pub(crate) struct BelowZero(i32);

#[typekin::integral(without = konst, domain = ..=0)]
pub(crate) struct AtMostZero(i32);

#[typekin::integral(without = konst, domain = -5..0)]
pub(crate) struct NegativeOpen(i32);

#[typekin::integral(without = konst, domain = -5..0 | 1..)]
pub(crate) struct SplitAroundZero(i32);

#[typekin::integral(without = konst, domain = -10..=-5 | -4..0)]
pub(crate) struct AdjacentNegative(i32);

#[typekin::integral(without = konst, domain = ..=-1 | 0..=5)]
pub(crate) struct UnionWithZero(i32);

#[typekin::integral(without = konst, domain = i32::MIN..0)]
pub(crate) struct FromSignedMinimum(i32);

#[typekin::integral(
    without = konst,
    domain = u32::MIN..=u32::MIN,
    overlay = plain_storage,
)]
pub(crate) struct UnsignedMinimumOnly(u32);

#[typekin::integral(without = konst, domain = -5..=5, overlay = plain_storage)]
pub(crate) struct PointerAroundZero(isize);

#[typekin::integral(
    without = konst,
    domain = usize::MIN..=usize::MIN,
    overlay = plain_storage,
)]
pub(crate) struct PointerMinimumOnly(usize);

pub(crate) const fn opaque(_: u32) -> bool {
    return true;
}

#[typekin::integral(without = konst, domain = self::opaque(_))]
pub(crate) struct CallbackOnly(u32);

#[typekin::integral(without = konst, domain = 2..10 | 100..123)]
pub(crate) struct GappedPositive(u32);

// ==============================================================================

#[typekin::integral(without = konst)]
pub(crate) struct r#Type(u8);

// ==============================================================================

pub(crate) fn has_niche<T>() -> bool {
    return size_of::<Option<T>>() == size_of::<T>();
}

// ==============================================================================

/// `#[derive(Default)]` below the attribute: typekin generates it.
#[typekin::integral]
#[derive(Default)]
pub(crate) struct DefaultCount(u32);

/// A domain that admits zero.
#[typekin::integral(domain = ..=9)]
#[derive(Default)]
pub(crate) struct DefaultDigit(i8);

/// A generic declaration: `Default` without a bound on `T`.
#[typekin::integral]
#[derive(::core::default::Default)]
pub(crate) struct DefaultTagged<T>(u16);

/// No `Default` of its own.
pub(crate) struct NoDefault;

pub(crate) const fn is_single_digit(raw: u8) -> bool {
    return raw < 10;
}

pub(crate) const fn is_odd(raw: u8) -> bool {
    return raw % 2 == 1;
}

/// A callback admitting zero: `Default` validates it at runtime.
#[typekin::integral(domain = self::is_single_digit(_), overlay = default_or_panic)]
pub(crate) struct DefaultOrPanicSmall(u8);

/// A callback rejecting zero: `Default` panics.
#[typekin::integral(domain = self::is_odd(_), overlay = default_or_panic)]
pub(crate) struct DefaultOrPanicOdd(u8);

#[typekin::integral(domain = self::is_single_digit(_))]
pub(crate) struct CallbackWithoutDefault(u8);

/// With the feature `nightly`, a `const impl Default`.
#[typekin::integral]
#[derive(Default)]
pub(crate) struct NightlyDefaultCount(u32);

#[cfg(feature = "nightly")]
pub(crate) const NIGHTLY_DEFAULT_COUNT: NightlyDefaultCount =
    NightlyDefaultCount::default();

/// With the feature `nightly`, the validation of `default_or_panic` runs in a
/// constant.
#[typekin::integral(
    domain = self::is_single_digit(_),
    overlay = default_or_panic,
)]
pub(crate) struct ConstDefaultOrPanicSmall(u8);

#[cfg(feature = "nightly")]
pub(crate) const CONST_DEFAULT_SMALL: ConstDefaultOrPanicSmall =
    ConstDefaultOrPanicSmall::default();

// ==============================================================================

/// A narrow domain in a wide type: every narrow type holding the domain is a
/// lossless target.
#[typekin::integral(without = konst, domain = 0..=9)]
pub(crate) struct WideDigit(u128);

/// A signed domain: signed targets hold it, unsigned ones do not.
#[typekin::integral(without = konst, domain = -100..=100)]
pub(crate) struct SignedPercent(i64);

/// The domain of `WideDigit` with a visible field, which can hold any raw
/// value.
#[typekin::integral(without = konst, domain = 0..=9)]
pub(crate) struct VisibleWideDigit(pub(crate) u128);

/// Neither conversion flag: no primitive converts from it.
#[typekin::integral(without = [into, try_into])]
pub(crate) struct Unconverted(u16);

/// A `sequential` sum of valid values fits `u8`, so a proof would drop its
/// overflow check; the visible field holds any raw value.
#[typekin::sequential(without = konst, domain = 0..=100)]
pub(crate) struct VisibleScore(pub(crate) u8);

/// `&` of valid values is valid by a closure proof; the visible field holds
/// any raw value.
#[typekin::integral(without = konst, domain = 0..=100)]
pub(crate) struct VisibleLevel(pub(crate) u8);

/// A `saturating` divisor of a domain without 0 is never 0; the visible
/// field holds any raw value. Under `checked`, `/` then reports 0.
#[typekin::integral(
    overlay = [saturating, checked],
    domain = 1..=100,
    without = [konst, non_zero],
)]
pub(crate) struct VisibleCeiling(pub(crate) u8);

#[typekin::integral(without = konst, overlay = core_ascii)]
pub(crate) struct AsciiByte(u8);

/// Lowercase ASCII letters only: uppercasing leaves the domain.
#[typekin::integral(without = konst, overlay = core_ascii, domain = 97..=122)]
pub(crate) struct LowerLetter(u8);

#[typekin::integral(without = konst)]
pub(crate) struct PlainByte(u8);
